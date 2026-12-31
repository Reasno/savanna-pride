use crate::continuity::animal_entry;
use crate::{
    campaign::*,
    content::*,
    food::{FoodIn, FoodLedger, FoodOut},
    math::*,
    pride::{self, Duty},
    world::*,
};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod camp_tests;

#[cfg(test)]
mod growth_tests {
    use super::*;
    use crate::save::SaveData;

    #[test]
    fn an_existing_save_keeps_growth_and_postgame_hunts_unlock_remaining_skills() {
        let mut g = Game::new(1);
        g.chapter = CHAPTERS.len();
        g.story.chapter = g.chapter;
        g.player.level = 7;
        g.player.xp = 200;
        g.player.skills = [2, 2, 1];
        g.player.points = 1;
        let original = (
            g.player.level,
            g.player.xp,
            g.player.skills,
            g.player.points,
        );
        g = SaveData::decode(
            &serde_json::to_vec(&SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap()
        .game
        .unwrap();
        assert_eq!(
            (
                g.player.level,
                g.player.xp,
                g.player.skills,
                g.player.points
            ),
            original
        );
        assert!(g.upgrade(2));
        let ending_level = g.player.level;
        let mut hunts = 0;
        while g.player.skills.iter().sum::<u32>() < 15 {
            assert!(hunts < 200, "remaining growth must be reachable");
            g.animals = vec![Animal::new(2, Species::Buffalo, g.player.pos, 0.)];
            g.hurt_animal(0, 1000.);
            hunts += 1;
            while g.player.points > 0 {
                let skill = g.player.skills.iter().position(|&rank| rank < 5).unwrap();
                assert!(g.upgrade(skill));
            }
        }
        assert_eq!(g.chapter, CHAPTERS.len());
        assert_eq!(g.player.level, 16);
        assert_eq!(g.player.skills, [5; 3]);
        assert_eq!(g.player.points, 0);
        assert!(!g.upgrade(0));
        println!(
            "Postgame growth: level {ending_level}->16, {hunts} buffalo hunts, all 15 ranks earned"
        );
    }
}

#[cfg(test)]
mod roar_tests {
    use super::*;

    fn setup(species: Species, distance: f32) -> Game {
        let mut g = Game::new(1);
        g.chapter = 24;
        g.territories = [true; 3];
        g.player.pos = V2::new(0., -40.);
        g.animals = vec![Animal::new(0, species, V2::new(0., -40. + distance), 0.)];
        g
    }

    #[test]
    fn roar_interrupts_only_wounded_animals_in_range_except_the_king() {
        for species in [
            Species::Gazelle,
            Species::Zebra,
            Species::Warthog,
            Species::Buffalo,
            Species::Giraffe,
            Species::Elephant,
            Species::Hyena,
            Species::Nomad,
            Species::Rival,
        ] {
            for (distance, fraction) in [(5., 0.25), (5., 0.4), (13., 0.25)] {
                let mut g = setup(species, distance);
                g.animals[0].health *= fraction;
                g.animals[0].windup = 1.;
                g.animals[0].charge = 1.;
                g.roar();
                let a = &g.animals[0];
                if distance < 12. && fraction == 0.25 && species != Species::Rival {
                    assert_eq!((a.windup, a.charge), (0., 0.), "{species:?}");
                    assert!(a.cooldown >= 2. || a.departure.is_some(), "{species:?}");
                } else {
                    assert_eq!((a.windup, a.charge), (1., 1.), "{species:?}");
                    assert_eq!(a.cooldown, 0.);
                }
            }
        }
    }

    #[test]
    fn low_health_predators_retreat_once_without_teleporting_or_becoming_food() {
        for species in [
            Species::Hyena,
            Species::Nomad,
            Species::Rival,
            Species::Buffalo,
        ] {
            for (fraction, distance) in [(0.30, 5.), (0.301, 5.), (0.30, 13.)] {
                let mut g = setup(species, distance);
                let health = g.animals[0].health * fraction;
                g.animals[0].health = health;
                let pos = g.animals[0].pos;
                let xp = g.player.xp;
                g.roar();
                let retreats = matches!(species, Species::Hyena | Species::Nomad)
                    && fraction <= 0.30
                    && distance <= 12.;
                assert_eq!(g.animals[0].departure.is_some(), retreats, "{species:?}");
                assert_eq!(g.animals[0].pos, pos);
                assert_eq!(g.animals[0].health, health);
                if retreats {
                    assert!(g.animals[0].final_departure);
                    assert_eq!((g.animals[0].food, g.animals[0].corpse), (0, 0.));
                    assert_eq!(g.stats.hunts, 1);
                    assert_eq!(g.stats.hyenas, u32::from(species == Species::Hyena));
                    assert_eq!(g.player.xp - xp, species.xp());
                    assert!(g.mainline_enemies_clear(&[0]));
                    let mut loaded: Game =
                        serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
                    loaded.player.roar = 0.;
                    loaded.roar();
                    assert_eq!(loaded.stats.hunts, 1);
                    assert_eq!(loaded.player.xp, g.player.xp);
                    assert!(loaded.mainline_enemies_clear(&[0]));
                } else {
                    assert_eq!(g.stats.hunts, 0);
                    assert_eq!(g.player.xp, xp);
                }
            }
        }
    }

    #[test]
    fn roaring_cub_pursuers_allows_rescue_and_reload_does_not_restore_them() {
        let mut g = Game::new(1);
        g.chapter = CUB_RESCUE_CHAPTER;
        g.player.pos = CUB;
        g.sync_story();
        for a in &mut g.animals {
            if CUB_PURSUERS.contains(&a.id) {
                a.pos = CUB + V2::new(2., 0.);
                a.arrival = None;
                a.health = 28.;
            }
        }
        g.roar();
        assert!(matches!(
            g.cub_rescue(),
            Some(crate::campaign::CubRescue::Ready)
        ));
        for a in &mut g.animals {
            if CUB_PURSUERS.contains(&a.id) {
                a.pos = V2::new(-65., -80.);
            }
        }
        g.update_animals(0.05, &World::new());
        let mut loaded: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        loaded.sync_story();
        assert!(loaded.mainline_enemies_clear(&CUB_PURSUERS));
        assert!(matches!(
            loaded.cub_rescue(),
            Some(crate::campaign::CubRescue::Ready)
        ));
        loaded.interact();
        assert!(loaded.pride.cub);
        assert_ne!(loaded.campaign.steps & 1, 0);
    }

    #[test]
    fn roaring_raid_wave_counts_as_defeat_and_finishes_the_story_raid() {
        let mut g = Game::new(1);
        g.chapter = 5;
        g.player.pos = CAMP;
        g.sync_story();
        g.track_mainline(0.);
        for a in &mut g.animals {
            if a.id == 152 {
                a.pos = CAMP + V2::new(3., 0.);
                a.arrival = None;
            }
        }
        g.roar();
        assert!(!g.raid_lesson_pending());
        assert_eq!(g.stats.hyenas, 1);
        for a in &mut g.animals {
            if matches!(a.id, 150 | 151) {
                a.health = 28.;
                a.pos = CAMP + V2::new(3., 0.);
                a.arrival = None;
            }
        }
        g.player.roar = 0.;
        g.roar();
        g.track_mainline(0.);
        assert!(g.campaign.raid_done);
        assert!(g.mainline_enemies_clear(&[150, 151, 152]));
        assert_eq!(g.stats.hyenas, 3);
        let mut loaded: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        loaded.sync_story();
        assert!(loaded.campaign.raid_done);
        assert!(loaded.mainline_enemies_clear(&[150, 151, 152]));
    }

    #[test]
    fn roaring_off_the_wounded_patrol_satisfies_the_first_guard_objective() {
        let world = World::with_solids(vec![]);
        let mut g = setup(Species::Hyena, 5.);
        g.chapter = 1;
        g.animals[0].id = 105;
        g.animals[0].health = 28.;
        g.roar_in(&world);
        g.track_mainline(0.);
        assert_eq!(g.campaign.steps & 7, 7);
        assert!(g.mainline_enemies_clear(&[105]));
        assert!(g.animals[0].alive() && g.animals[0].food == 0);
    }

    #[test]
    fn wounded_prey_turns_and_flees_without_gaining_a_damage_debuff() {
        let world = World::with_solids(vec![]);
        let mut g = setup(Species::Buffalo, 5.);
        g.animals[0].health = 45.;
        let mut plain = g.clone();
        let start = g.animals[0].pos;
        g.roar_in(&world);
        g.roar_in(&world);
        assert_eq!((g.player.stamina, g.stats.roars), (80., 1));
        assert_eq!(g.animals[0].fright, 2.);
        g.hurt_animal_from(0, 10., g.player.pos, true);
        plain.hurt_animal_from(0, 10., plain.player.pos, true);
        assert_eq!(g.animals[0].health, plain.animals[0].health);
        g.animals[0].stun = 0.;
        for _ in 0..70 {
            g.update_animals(0.025, &world);
            assert_eq!(g.animals[0].windup, 0.);
        }
        assert!(g.animals[0].active() && (g.animals[0].pos.x - start.x).abs() > 2.);
        g.player.roar = 0.;
        let before = g.animals[0].fright;
        g.roar_in(&world);
        assert_eq!(g.animals[0].fright, before);
    }

    #[test]
    fn stealth_uses_prey_facing_and_latches_one_critical_at_bite_start() {
        let world = World::with_solids(vec![]);
        let mut g = setup(Species::Zebra, 0.);
        let prey = g.animals[0].pos;
        let detection = |offset, skill| g.animals[0].stalk_detection(prey + offset, skill);
        assert_eq!(detection(V2::new(0., 4.), 0), 7.);
        assert_eq!(detection(V2::new(4., 0.), 0), 3.);
        assert!((detection(V2::new(0., -4.), 0) - 1.8).abs() < 0.001);
        assert!((detection(V2::new(0., 4.), 5) - 5.6).abs() < 0.001);

        g.player.stalking = true;
        g.player.pos = prey + V2::new(-4., 0.);
        g.player.yaw = std::f32::consts::FRAC_PI_2;
        let mut missed = g.clone();
        g.start_bite(&world);
        assert_eq!(g.player.ambush_target, Some(g.animals[0].id));
        g.player.pos.x += 1.5;
        g.animals[0].alert = 6.;
        g.player.stalking = false;
        g.player.speed = 7.;
        g.bite_contact(&world);
        assert!((g.animals[0].health - (64. - 26. * 1.8 * 1.35)).abs() < 0.001);
        assert_eq!(g.stats.ambushes, 1);

        missed.start_bite(&world);
        missed.player.pos.x -= 4.;
        missed.bite_contact(&world);
        missed.player.pos.x += 4.;
        missed.player.attack = 0.;
        missed.player.stalking = false;
        missed.update_animals(0.016, &world);
        missed.player.stalking = true;
        missed.animals[0].alert = 0.;
        missed.start_bite(&world);
        assert_eq!(missed.player.ambush_target, None);
        assert_eq!(missed.stats.ambushes, 0);
    }

    #[test]
    fn opening_gazelle_barely_notices_a_stalking_player() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.animals = vec![Animal::new(0, Species::Gazelle, V2::new(-10., -12.), 0.)];
        let prey = g.animals[0].pos;
        let detection =
            |offset, skill| g.animals[0].stalk_detection_for(prey + offset, skill, true);
        assert!((detection(V2::new(0., 4.), 0) - 0.7).abs() < 0.001);
        assert!((detection(V2::new(4., 0.), 0) - 0.3).abs() < 0.001);
        assert!((detection(V2::new(0., -4.), 0) - 0.18).abs() < 0.001);
        assert!((detection(V2::new(0., 4.), 5) - 0.56).abs() < 0.001);
        for distance in [1., 2.5, 4.9] {
            let mut g = Game::default();
            g.animals.retain(|a| a.id == 0);
            g.animals[0].pos = V2::new(-10., -12.);
            g.animals[0].home = g.animals[0].pos;
            g.animals[0].yaw = 0.;
            g.player.pos = g.animals[0].pos + V2::new(0., distance);
            g.player.yaw = std::f32::consts::PI;
            for _ in 0..12 {
                g.update(
                    1. / 60.,
                    Control {
                        stalk: true,
                        ..Default::default()
                    },
                    &world,
                );
            }
            assert_eq!(g.animals[0].alert, 0., "distance {distance}");
        }
        let mut regular = Game::default();
        regular.chapter = 1;
        regular.animals.retain(|a| a.id == 0);
        regular.animals[0].pos = V2::new(-10., -12.);
        regular.animals[0].home = regular.animals[0].pos;
        regular.animals[0].yaw = 0.;
        for distance in [1., 2.5, 4.9] {
            regular.animals[0].alert = 0.;
            regular.player.pos = regular.animals[0].pos + V2::new(0., distance);
            regular.player.yaw = std::f32::consts::PI;
            regular.update(
                1. / 60.,
                Control {
                    stalk: true,
                    ..Default::default()
                },
                &world,
            );
            assert_eq!(regular.animals[0].alert, 6., "distance {distance}");
        }
    }

    #[test]
    fn player_front_flank_and_rear_adjust_attack_damage_but_not_dodges() {
        for (source, expected) in [
            (V2::new(0., 1.), 66.),
            (V2::new(1., 0.), 54.1),
            (V2::new(0., -1.), 60.9),
        ] {
            let mut g = setup(Species::Rival, 5.);
            g.hurt_player_from(34., source);
            assert!((g.player.health - expected).abs() < 0.001);
            g.player.health = 100.;
            g.player.invulnerable = 0.;
            g.player.evade = 0.1;
            g.hurt_player_from(34., source);
            assert_eq!(g.player.health, 100.);
            assert_eq!(g.stats.dodges, 1);
        }
    }

    #[test]
    fn solid_cover_blocks_y_even_within_twelve_metres() {
        let mut g = setup(Species::Elephant, 8.);
        g.animals[0].health = 100.;
        g.animals[0].windup = 0.5;
        let world = World::with_solids(vec![crate::world::Solid {
            pos: g.player.pos + V2::new(0., 4.),
            radius: 1.5,
            top: 4.,
        }]);
        assert!(!g.can_frighten_animals(&world));
        g.roar_in(&world);
        assert_eq!(g.animals[0].windup, 0.5);
        assert_eq!(g.animals[0].fright, 0.);
    }

    #[test]
    fn teaching_hunt_reserves_final_bite_but_spring_allows_a_companion_kill() {
        for chapter in [4, 18] {
            let mut g = setup(Species::Zebra, 5.);
            g.chapter = chapter;
            g.animals[0].id = AMBUSH_ID;
            g.animals[0].health = 10.;
            g.hurt_animal_from(0, 10., g.player.pos, true);
            if chapter == 18 {
                assert_eq!(g.animals[0].health, 0.);
                assert!(g.animals[0].food > 0);
                assert_eq!(g.progress(), (0, 1));
                g.player.pos = g.animals[0].pos;
                g.interact();
                assert_eq!(g.progress(), (1, 1));
                continue;
            }
            assert_eq!(g.animals[0].health, 1.);
            g.hurt_animal_from(0, 11., g.player.pos, true);
            assert_eq!(g.animals[0].health, 1.);
            g.hurt_animal(0, 1.);
            assert_eq!(g.animals[0].health, 0.);
        }
    }

    #[test]
    fn fright_is_saved_defaults_for_existing_saves_and_rejects_invalid_values() {
        let mut g = setup(Species::Buffalo, 5.);
        g.animals[0].health = 45.;
        g.roar();
        let mut data = serde_json::to_value(&g).unwrap();
        let restored: Game = serde_json::from_value(data.clone()).unwrap();
        assert_eq!(restored.animals[0].fright, 2.);
        assert!(restored.animals[0].fright_spent);
        data["animals"][0].as_object_mut().unwrap().remove("fright");
        let restored: Game = serde_json::from_value(data).unwrap();
        assert_eq!(restored.animals[0].fright, 0.);
        assert!(g.validate());
        for invalid in [-1., 2.1, f32::NAN] {
            g.animals[0].fright = invalid;
            assert!(!g.validate());
        }
    }
}

/// Single tag shown in the status area, selected by priority:
/// combat > stalking > hungry > full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTag {
    Combat,
    Stalking,
    Hungry,
    Full,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Species {
    Gazelle,
    Zebra,
    Warthog,
    Buffalo,
    Giraffe,
    Elephant,
    Hyena,
    Rival,
    Nomad,
}
impl Species {
    pub fn model_name(self) -> &'static str {
        match self {
            Self::Gazelle => "gazelle",
            Self::Zebra => "zebra",
            Self::Warthog => "warthog",
            Self::Buffalo => "buffalo",
            Self::Giraffe => "giraffe",
            Self::Elephant => "elephant",
            Self::Hyena => "hyena",
            Self::Rival => "lion",
            Self::Nomad => "lioness",
        }
    }
    pub(crate) fn stride_phase(self, phase: &mut f32, speed: f32, dt: f32) {
        crate::gait::advance(
            phase,
            self.model_name(),
            speed,
            dt,
            if self == Self::Rival { 1.28 } else { 1. },
            false,
        );
    }
    pub fn large(self) -> bool {
        matches!(self, Self::Giraffe | Self::Elephant)
    }
    pub fn body(self) -> Body {
        if self.large() {
            return Body {
                back: 1.65,
                front: 1.9,
                radius: if self == Self::Elephant { 1.05 } else { 0.72 },
            };
        }
        if matches!(self, Self::Rival | Self::Nomad) {
            Body::LION.scaled(if self == Self::Rival { 1.28 } else { 1. })
        } else {
            Body {
                back: 0.85,
                front: 1.0,
                radius: if self == Self::Buffalo { 0.8 } else { 0.52 },
            }
        }
    }
    pub fn name(self) -> Text {
        match self {
            Self::Gazelle => Text("Gazelle", "瞪羚"),
            Self::Zebra => Text("Zebra", "斑马"),
            Self::Warthog => Text("Warthog", "疣猪"),
            Self::Buffalo => Text("Buffalo", "水牛"),
            Self::Giraffe => Text("Giraffe", "长颈鹿"),
            Self::Elephant => Text("Elephant", "大象"),
            Self::Hyena => Text("Hyena", "鬣狗"),
            Self::Rival => Text("Ridge king", "赤岩之王"),
            Self::Nomad => Text("Rival pride", "敌对狮群"),
        }
    }
    pub fn health(self) -> f32 {
        match self {
            Self::Gazelle => 34.,
            Self::Zebra => 64.,
            Self::Warthog => 86.,
            Self::Buffalo => 180.,
            Self::Giraffe => 450.,
            Self::Elephant => 650.,
            Self::Hyena => 96.,
            Self::Rival => 360.,
            Self::Nomad => 155.,
        }
    }
    pub fn food(self) -> u32 {
        match self {
            Self::Gazelle => 1,
            Self::Zebra => 2,
            Self::Warthog => 2,
            Self::Buffalo => 4,
            Self::Giraffe => 6,
            Self::Elephant => 8,
            Self::Hyena | Self::Rival | Self::Nomad => 0,
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            Self::Gazelle => 6.9,
            Self::Zebra => 6.3,
            Self::Warthog => 3.8,
            Self::Buffalo => 3.6,
            Self::Giraffe => 5.2,
            Self::Elephant => 4.1,
            Self::Hyena => 4.9,
            Self::Rival => 5.,
            Self::Nomad => 5.7,
        }
    }
    pub fn predator(self) -> bool {
        matches!(self, Self::Hyena | Self::Rival | Self::Nomad)
    }
    pub fn herbivore(self) -> bool {
        !self.predator()
    }
    pub fn dangerous(self) -> bool {
        matches!(
            self,
            Self::Warthog
                | Self::Buffalo
                | Self::Giraffe
                | Self::Elephant
                | Self::Hyena
                | Self::Rival
                | Self::Nomad
        )
    }
    pub fn damage(self) -> f32 {
        match self {
            Self::Warthog => 14.,
            Self::Buffalo => 25.,
            Self::Giraffe => 42.,
            Self::Elephant => 48.,
            Self::Hyena => 17.,
            Self::Rival => 34.,
            Self::Nomad => 24.,
            _ => 0.,
        }
    }
    pub fn xp(self) -> u32 {
        match self {
            Self::Gazelle => 9,
            Self::Zebra => 13,
            Self::Warthog => 16,
            Self::Buffalo => 29,
            Self::Giraffe => 48,
            Self::Elephant => 68,
            Self::Hyena => 15,
            Self::Rival => 75,
            Self::Nomad => 23,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Animal {
    pub id: u32,
    pub species: Species,
    pub pos: V2,
    pub home: V2,
    pub yaw: f32,
    pub health: f32,
    pub alert: f32,
    #[serde(default)]
    pub(crate) fright: f32,
    #[serde(default)]
    fright_heading: f32,
    #[serde(default)]
    fright_spent: bool,
    #[serde(default)]
    ambush_spent: bool,
    pub windup: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) strike_path: Option<(V2, V2)>,
    #[serde(default)]
    pub charge: f32,
    #[serde(default)]
    pub charge_hit: bool,
    #[serde(default)]
    pub rush: bool,
    #[serde(default)]
    pub stun: f32,
    #[serde(default)]
    pub stagger_resist: f32,
    #[serde(default)]
    pub knock: V2,
    pub cooldown: f32,
    pub corpse: f32,
    pub food: u32,
    pub respawn: f32,
    /// Health ceiling for scaled encounters; ordinary prey use the species base.
    #[serde(default)]
    pub max_health: f32,
    /// The final rival shortens its openings as the fight turns.
    #[serde(default)]
    pub rage: u8,
    /// A desperate rival chains one more bite out of its shortened recovery.
    #[serde(default)]
    pub combo: u8,
    pub phase: f32,
    pub speed: f32,
    #[serde(skip)]
    pub(crate) navigation: Navigation,
    #[serde(default)]
    pub sena_hit: bool,
    /// The mission prey returns to its hunting ground before fleeing again.
    #[serde(default)]
    pub(crate) ambush_returning: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub departure: Option<V2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrival: Option<V2>,
    #[serde(default)]
    pub story_fleeing: bool,
    #[serde(default)]
    pub story_returning: bool,
    #[serde(default)]
    pub final_departure: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_origin: Option<V2>,
    #[serde(default)]
    pub drinking: crate::drinking::Drinking,
}
impl Animal {
    pub(crate) fn valid(&self) -> bool {
        self.id < 1000
            && self.pos.finite()
            && self.home.finite()
            && self.pos.x.abs() < 150.
            && self.pos.z.abs() < 150.
            && self.home.x.abs() < 150.
            && self.home.z.abs() < 150.
            && self.drinking.valid()
            && [self.departure, self.arrival, self.story_origin]
                .into_iter()
                .flatten()
                .all(|p| p.finite() && p.x.abs() < 150. && p.z.abs() < 150.)
            && self
                .strike_path
                .is_none_or(|(s, e)| s.finite() && e.finite() && s.dist(e) < 3.)
            && [
                self.yaw,
                self.health,
                self.alert,
                self.fright,
                self.fright_heading,
                self.windup,
                self.charge,
                self.stun,
                self.cooldown,
                self.corpse,
                self.respawn,
                self.phase,
                self.speed,
                self.knock.x,
                self.knock.z,
                self.stagger_resist,
                self.max_health,
            ]
            .into_iter()
            .all(f32::is_finite)
            && self.max_health >= 0.
            && self.health >= 0.
            && self.health <= self.health_cap() + 0.001
            && (0. ..=2.).contains(&self.fright)
            && self.food <= 8
    }
    pub(crate) fn new(id: u32, species: Species, pos: V2, phase: f32) -> Self {
        let pos = constrain_to_perimeter(pos, phase, species.body());
        Self {
            id,
            species,
            pos,
            home: pos,
            yaw: phase,
            health: species.health(),
            alert: 0.,
            fright: 0.,
            fright_heading: 0.,
            fright_spent: false,
            ambush_spent: false,
            windup: 0.,
            strike_path: None,
            charge: 0.,
            charge_hit: false,
            rush: false,
            stun: 0.,
            stagger_resist: 0.,
            knock: V2::default(),
            cooldown: 0.,
            corpse: 0.,
            food: 0,
            respawn: 0.,
            max_health: 0.,
            rage: 0,
            combo: 0,
            phase,
            speed: 0.,
            navigation: Navigation::default(),
            sena_hit: false,
            ambush_returning: false,
            departure: None,
            arrival: None,
            story_fleeing: false,
            story_returning: false,
            final_departure: false,
            story_origin: None,
            drinking: crate::drinking::Drinking::new(id),
        }
    }
    pub fn alive(&self) -> bool {
        self.health > 0.
    }
    pub(crate) fn active(&self) -> bool {
        self.alive() && self.departure.is_none()
    }
    pub fn picked_clean(&self) -> bool {
        !self.alive()
            && self.species.food() > 0
            && self.food == 0
            && self.id != crate::west_threat::INTRUDER_KILL_ID
    }
    /// Scaled prey and the final rival carry their own health ceiling.
    pub fn health_cap(&self) -> f32 {
        if self.max_health > 0. {
            self.max_health
        } else {
            self.species.health()
        }
    }
    pub fn health_fraction(&self) -> f32 {
        (self.health / self.health_cap().max(1.)).clamp(0., 1.)
    }
    pub(crate) fn roar_vulnerable(&self, player: V2, world: &World) -> bool {
        self.active()
            && self.species != Species::Rival
            && !self.fright_spent
            && self.health_fraction()
                <= if self.species.large() || self.species == Species::Buffalo {
                    0.25
                } else {
                    0.30
                }
            && self.pos.dist(player) <= 12.
            && world.melee_clear(player, self.pos)
    }

    fn stalk_detection(&self, player: V2, skill: u32) -> f32 {
        let angle = heading_angle(self.yaw, player - self.pos);
        let smooth = |low: f32, high: f32| {
            let t = ((angle - low) / (high - low)).clamp(0., 1.);
            t * t * (3. - 2. * t)
        };
        (7. - 4. * smooth(35., 65.) - 1.2 * smooth(115., 145.)) * (1. - 0.04 * skill.min(5) as f32)
    }
    fn stalk_detection_for(&self, player: V2, skill: u32, opening_gazelle: bool) -> f32 {
        self.stalk_detection(player, skill)
            * if opening_gazelle {
                OPENING_GAZELLE_STALK_SCALE
            } else {
                1.
            }
    }

    pub(crate) fn reset_opportunities(&mut self) {
        self.fright = 0.;
        self.fright_spent = false;
        self.ambush_spent = false;
    }
    fn recovery(&self) -> f32 {
        if self.species.large() {
            1.65
        } else if self.species == Species::Rival {
            RIVAL_RECOVERY
                * match self.rage {
                    2 => RIVAL_DESPERATE_RECOVERY,
                    1 => RIVAL_ENRAGED_RECOVERY,
                    _ => 1.,
                }
        } else {
            1.35
        }
    }
    pub fn strike_timer(&self) -> f32 {
        if self.strike_path.is_none() {
            return 0.;
        }
        let elapsed = if self.windup > 0. {
            BITE_CONTACT - self.windup
        } else {
            BITE_CONTACT + self.recovery() - self.cooldown
        };
        (BITE_CYCLE - elapsed).clamp(0., BITE_CYCLE)
    }
    pub fn strike_lift(&self) -> f32 {
        if self.species.predator() {
            bite_arc(self.strike_timer()).1 * 0.85
        } else {
            0.
        }
    }
    fn melee_travel(&self) -> f32 {
        if self.species.predator() { 1.55 } else { 1.15 }
    }
    fn melee_at(&self, from: V2) -> MeleeStrike {
        let forward = V2::from_angle(self.yaw);
        let nose = from
            + forward
                * match self.species {
                    Species::Rival => 2.75,
                    Species::Nomad => 2.2,
                    Species::Giraffe | Species::Elephant => 2.9,
                    _ => 1.72,
                };
        MeleeStrike {
            from,
            nose,
            forward,
            radius: if self.species.large() { 1.05 } else { 0.66 },
            limit: if self.species.large() {
                5.8
            } else if self.species == Species::Rival {
                5.1
            } else {
                4.1
            },
        }
    }
    pub fn melee_telegraph(&self, world: &World, access: Access) -> Option<MeleeStrike> {
        if !self.alive()
            || !self.species.dangerous()
            || self.windup <= 0.
            || self.species == Species::Rival && self.rush
        {
            return None;
        }
        let origin = self.strike_path.map_or(self.pos, |(start, _)| start);
        let end = origin + V2::from_angle(self.yaw) * self.melee_travel();
        let from = if access.contains(end)
            && world.body_clear(end, self.yaw, self.species.body())
            && world.melee_clear(self.pos, end)
        {
            end
        } else {
            self.pos
        };
        Some(self.melee_at(from))
    }
    pub fn charge_lane(&self) -> Option<ChargeLane> {
        if self.species != Species::Rival
            || !self.alive()
            || !(self.rush && self.windup > 0. || self.charge > 0.)
        {
            return None;
        }
        let seconds = if self.windup > 0. {
            CHARGE_TIME
        } else {
            self.charge
        };
        let forward = V2::from_angle(self.yaw);
        let offset = self.pos - self.home;
        let along = offset.dot(forward);
        let to_edge = ((RIVAL_CHASE_LIMIT * RIVAL_CHASE_LIMIT - offset.dot(offset)
            + along * along)
            .max(0.)
            .sqrt()
            - along)
            .max(0.);
        Some(ChargeLane {
            start: self.pos,
            forward,
            length: (seconds * CHARGE_SPEED).min(to_edge) + CHARGE_NOSE + CHARGE_RADIUS,
            half_width: Body::LION.radius + CHARGE_RADIUS,
        })
    }
}

const CHARGE_TIME: f32 = 0.68;
const CHARGE_SPEED: f32 = 17.;
const CHARGE_NOSE: f32 = 2.15;
const CHARGE_RADIUS: f32 = 1.05;
const RIVAL_COUNTER_UNTIL: f32 = 0.85;
const RIVAL_CHASE_LIMIT: f32 = 18.;
const RIVAL_ESCAPE_LIMIT: f32 = 24.;
const COMBAT_RANGE: f32 = 12.;
pub(crate) const MEAL_HEALTH: f32 = 12.;
/// Hunger below this value counts as hungry and permits eating even at full
/// health. The same threshold drives the HUD tag.
pub const HUNGRY_THRESHOLD: f32 = 25.;
const WALK_SPEED: f32 = 4.9;
const EXHAUSTED_WALK_SPEED: f32 = 3.8;
const SPRINT_SPEED: f32 = 8.2;
const MIN_SPRINT_STAMINA: f32 = 3.;
const FULL_PACE_STAMINA_FRACTION: f32 = 0.25;
const DODGE_STAMINA: f32 = 9.;
pub const DODGE_MOVE_TIME: f32 = 0.32;
pub const DODGE_SPEED: f32 = 2.4 / DODGE_MOVE_TIME;
pub const DODGE_DURATION: f32 = 0.24;
pub const JUMP_PREP_TIME: f32 = 0.12;
pub const JUMP_FLIGHT: f32 = 0.64;
pub const JUMP_GRAVITY: f32 = 17.;
pub const JUMP_LAUNCH_SPEED: f32 = JUMP_GRAVITY * JUMP_FLIGHT * 0.5;
pub const JUMP_SPEED: f32 = 2.4 / JUMP_FLIGHT;
const LEDGE_GRAVITY: f32 = 17.;
const LEDGE_LAUNCH_SPEED: f32 = JUMP_LAUNCH_SPEED;
const LEDGE_FLIGHT: f32 = 2. * LEDGE_LAUNCH_SPEED / LEDGE_GRAVITY;
pub const JUMP_LAND_TIME: f32 = 0.18;
pub(crate) const SENA_STRIKE_INTERVAL: f32 = 1.2;
const PACK_SETTLE_SECONDS: f32 = 0.93;
const HYENA_PATROL_RADIUS: f32 = 17.;
const HYENA_PATROL_ESCAPE: f32 = 24.;
const RIVAL_RECOVERY: f32 = 2.05;
const RIVAL_ENRAGED_RECOVERY: f32 = 0.72;
const RIVAL_DESPERATE_RECOVERY: f32 = 0.58;
const RIVAL_DESPERATE_WINDUP: f32 = 0.42;
pub(crate) const RIVAL_SKILL_GROWTH: f32 = 0.055;

/// A tougher setting brings the rival's second and third wind earlier.
fn rival_rage(fraction: f32, difficulty: u32) -> u8 {
    let (enraged, desperate) = match difficulty {
        0 => (0.4, 0.2),
        2 => (0.6, 0.3),
        _ => (0.5, 0.25),
    };
    if fraction <= desperate {
        2
    } else if fraction <= enraged {
        1
    } else {
        0
    }
}

/// A charge sweeps every body in its lane, not only the lion it aimed at.
fn charge_touches(from: V2, nose: V2, forward: V2, pose: V2, yaw: f32, world: &World) -> bool {
    (pose - from).dot(forward) > 0.
        && Body::LION.closest(pose, yaw, nose).dist(nose) <= Body::LION.radius + CHARGE_RADIUS
        && world.melee_clear(from, pose)
}

#[derive(Clone, Copy, Debug)]
pub struct MeleeStrike {
    pub from: V2,
    pub nose: V2,
    pub forward: V2,
    pub radius: f32,
    limit: f32,
}
impl MeleeStrike {
    fn threatens(self, player: &Player, world: &World) -> bool {
        let delta = player.pos - self.from;
        delta.len() < self.limit
            && delta.unit().dot(self.forward) > 0.25
            && Body::LION
                .closest(player.pos, player.yaw, self.nose)
                .dist(self.nose)
                <= Body::LION.radius + self.radius
            && world.melee_clear(self.from, player.pos)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ChargeLane {
    pub start: V2,
    pub forward: V2,
    pub length: f32,
    pub half_width: f32,
}
impl ChargeLane {
    fn threatens(self, player: &Player) -> bool {
        if (player.pos - self.start).dot(self.forward) < -0.3 {
            return false;
        }
        let travel = Body {
            back: 0.,
            front: self.length - CHARGE_RADIUS,
            radius: CHARGE_RADIUS + 0.25,
        };
        body_contact(
            (self.start, self.forward.angle(), travel),
            (player.pos, player.yaw, Body::LION),
        )
        .1 > 0.
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatCue {
    Dodge,
    Sidestep,
    WaitClear,
    Counter,
}

#[derive(Clone, Copy, Debug)]
pub struct CombatHint {
    pub cue: CombatCue,
    pub source: V2,
}
impl CombatHint {
    pub fn bearing(self, from: V2, view_yaw: f32) -> Text {
        let dir = (self.source - from).unit();
        let ahead = V2::from_angle(view_yaw);
        if dir.dot(ahead) <= -0.7 {
            Text("Behind you", "身后来袭")
        } else if dir.dot(ahead) >= 0.7 {
            Text("Ahead", "前方来袭")
        } else if dir.dot(V2::new(-ahead.z, ahead.x)) > 0. {
            Text("On your right", "右侧来袭")
        } else {
            Text("On your left", "左侧来袭")
        }
    }
}
impl CombatCue {
    pub fn hud_prompt(self, stamina: f32) -> Text {
        match self {
            Self::Dodge | Self::Sidestep if stamina >= DODGE_STAMINA => {
                Text("@b@  Dodge", "@b@  闪避")
            }
            Self::Counter if stamina >= 6. => Text("@a@  Counter", "@a@  反击"),
            _ => self.prompt(stamina),
        }
    }

    pub fn prompt(self, stamina: f32) -> Text {
        match self {
            Self::Sidestep if stamina < DODGE_STAMINA => {
                Text("Move sideways · low stamina", "横向避开 · 体力不足")
            }
            Self::Sidestep => Text("Left/right + @b@ · Sidestep", "左右 + @b@ · 侧闪冲锋"),
            Self::Dodge if stamina < DODGE_STAMINA => {
                Text("Back away · low stamina", "后撤避开 · 体力不足")
            }
            Self::Dodge => Text("Side/back + @b@ · Dodge", "左右/后 + @b@ · 闪避"),
            Self::WaitClear => Text("Stay clear until the charge ends", "避开冲锋路线，等他停下"),
            Self::Counter if stamina < 6. => Text("Recover stamina", "恢复体力"),
            Self::Counter => Text("@a@ · Counter while open", "@a@ · 趁收招反击"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Companion {
    pub pos: V2,
    pub yaw: f32,
    pub health: f32,
    pub cooldown: f32,
    #[serde(skip)]
    pub speed: f32,
    #[serde(skip)]
    pub stride_phase: f32,
    #[serde(skip)]
    pub(crate) navigation: Navigation,
}
impl Companion {
    pub fn scale(i: usize) -> f32 {
        if i == 3 { 0.99 } else { 0.8 }
    }
    pub fn strike_timer(&self) -> f32 {
        (self.cooldown - SENA_STRIKE_INTERVAL + BITE_CYCLE - BITE_CONTACT).max(0.)
    }
}
fn home_companions() -> [Companion; 3] {
    std::array::from_fn(|i| Companion {
        pos: [
            CUB,
            PAINTED_STONES + V2::new(-2., 1.),
            PAINTED_STONES + V2::new(2., 1.),
        ][i],
        yaw: 0.,
        health: 120.,
        cooldown: 0.,
        speed: 0.,
        stride_phase: 0.,
        navigation: Navigation::default(),
    })
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pride {
    pub recruited: bool,
    pub pos: V2,
    pub yaw: f32,
    pub health: f32,
    pub cooldown: f32,
    #[serde(skip)]
    pub speed: f32,
    #[serde(skip)]
    pub stride_phase: f32,
    #[serde(skip)]
    pub(crate) navigation: Navigation,
    pub command: Duty,
    #[serde(default = "pride::home_duties")]
    pub home_duties: [Duty; 3],
    #[serde(default = "home_companions")]
    pub companions: [Companion; 3],
    pub cub: bool,
    pub cub_fed: u32,
    pub stores: u32,
}
impl Default for Pride {
    fn default() -> Self {
        Self {
            recruited: false,
            pos: LOOKOUT,
            yaw: 0.,
            health: 120.,
            cooldown: 0.,
            speed: 0.,
            stride_phase: 0.,
            navigation: Navigation::default(),
            command: Duty::Hunt,
            home_duties: pride::home_duties(),
            companions: home_companions(),
            cub: false,
            cub_fed: 0,
            stores: 0,
        }
    }
}
impl Pride {
    pub fn strike_timer(&self) -> f32 {
        (self.cooldown - SENA_STRIKE_INTERVAL + BITE_CYCLE - BITE_CONTACT).max(0.)
    }

    pub fn cub_stage(&self) -> u32 {
        if self.cub_fed >= 18 {
            2
        } else if self.cub_fed >= 6 {
            1
        } else {
            0
        }
    }
}

pub const BITE_CYCLE: f32 = 0.52;
pub const BITE_CONTACT: f32 = 0.18;
const BITE_LANDED: f32 = 0.46;
pub const BITE_DISTANCE: f32 = 1.65;
const OPENING_GAZELLE_STALK_SCALE: f32 = 0.1;

/// Forward travel and height above the ground for the attack's two bounds.
pub fn bite_arc(remaining: f32) -> (f32, f32) {
    let t = BITE_CYCLE - remaining;
    if t < 0.025 || t >= BITE_LANDED {
        return (0., 0.);
    }
    let (u, returning) = if t < BITE_CONTACT {
        ((t - 0.025) / (BITE_CONTACT - 0.025), false)
    } else if t < 0.23 {
        return (1., 0.);
    } else {
        ((t - 0.23) / (BITE_LANDED - 0.23), true)
    };
    let s = u * u * (3. - 2. * u);
    (
        if returning { 1. - s } else { s },
        4. * u * (1. - u) * if returning { 0.40 } else { 0.78 },
    )
}

fn heading_angle(yaw: f32, toward: V2) -> f32 {
    if toward.len() < 0.001 {
        return 0.;
    }
    V2::from_angle(yaw)
        .dot(toward.unit())
        .clamp(-1., 1.)
        .acos()
        .to_degrees()
}

fn directional_damage(yaw: f32, toward_attacker: V2, species: Option<Species>) -> f32 {
    match heading_angle(yaw, toward_attacker) {
        angle if angle <= 50. => match species {
            Some(Species::Buffalo) => 0.20,
            Some(Species::Elephant) => 0.30,
            Some(Species::Warthog) => 0.65,
            _ => 1.,
        },
        angle if angle <= 130. => 1.35,
        _ => 1.15,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub pos: V2,
    pub yaw: f32,
    pub health: f32,
    pub stamina: f32,
    pub hunger: f32,
    pub xp: u32,
    pub level: u32,
    pub points: u32,
    pub skills: [u32; 3],
    pub coat: u32,
    pub jump: f32,
    pub jump_v: f32,
    #[serde(default)]
    pub ledge_jump: bool,
    #[serde(default)]
    pub jump_elapsed: f32,
    #[serde(default)]
    pub jump_prepare: f32,
    #[serde(default)]
    jump_speed: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    jump_direction: Option<V2>,
    #[serde(default)]
    pub landing: f32,
    pub attack: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bite_origin: Option<V2>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    ambush_target: Option<u32>,
    #[serde(skip)]
    bite_held: bool,
    pub roar: f32,
    pub invulnerable: f32,
    #[serde(default)]
    pub evade: f32,
    #[serde(default)]
    pub dodge_remaining: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dodge_direction: Option<V2>,
    pub speed: f32,
    pub phase: f32,
    pub stalking: bool,
}
impl Default for Player {
    fn default() -> Self {
        Self {
            pos: CAMP + V2::new(0., -6.),
            yaw: 0.,
            health: 100.,
            stamina: 100.,
            hunger: 36.,
            xp: 0,
            level: 1,
            points: 0,
            skills: [0; 3],
            coat: 0,
            jump: 0.,
            jump_v: 0.,
            ledge_jump: false,
            jump_elapsed: 0.,
            jump_prepare: 0.,
            jump_speed: 0.,
            jump_direction: None,
            landing: 0.,
            attack: 0.,
            bite_origin: None,
            ambush_target: None,
            bite_held: false,
            roar: 0.,
            invulnerable: 0.,
            evade: 0.,
            dodge_remaining: 0.,
            dodge_direction: None,
            speed: 0.,
            phase: 0.,
            stalking: false,
        }
    }
}
impl Player {
    pub fn jump_progress(&self) -> Option<f32> {
        (self.jump_prepare == 0. && (self.jump > 0. || self.jump_v > 0. || self.ledge_jump)).then(
            || {
                if self.ledge_jump {
                    (self.jump_elapsed / LEDGE_FLIGHT).clamp(0., 0.95)
                } else {
                    (0.5 - self.jump_v / (2. * JUMP_LAUNCH_SPEED)).clamp(0., 1.)
                }
            },
        )
    }

    /// Direction in the lion's local frame; the facing stays fixed during a dodge.
    pub fn dodge_pose(&self) -> Option<(f32, V2)> {
        (self.dodge_remaining > 0.).then(|| {
            let forward = V2::from_angle(self.yaw);
            let right = V2::new(forward.z, -forward.x);
            let direction = self.dodge_direction.unwrap_or(forward * -1.);
            (
                1. - self.dodge_remaining / DODGE_MOVE_TIME,
                V2::new(direction.dot(right), direction.dot(forward)),
            )
        })
    }

    pub(crate) fn movement_action_idle(&self) -> bool {
        self.jump == 0.
            && self.jump_v == 0.
            && !self.ledge_jump
            && self.jump_prepare == 0.
            && self.dodge_remaining == 0.
    }

    pub(crate) fn clear_movement_action(&mut self) {
        self.jump = 0.;
        self.jump_v = 0.;
        self.jump_elapsed = 0.;
        self.jump_prepare = 0.;
        self.jump_speed = 0.;
        self.jump_direction = None;
        self.ledge_jump = false;
        self.landing = 0.;
        self.evade = 0.;
        self.dodge_remaining = 0.;
        self.dodge_direction = None;
    }

    pub fn max_health(&self) -> f32 {
        100. + self.skills[2] as f32 * 22.
    }
    pub fn max_stamina(&self) -> f32 {
        100. + self.skills[1] as f32 * 18.
    }
    pub fn damage(&self) -> f32 {
        26. + self.skills[0] as f32 * 5.
    }
    pub fn next_xp(&self) -> u32 {
        70 + (self.level - 1) * 35
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub hunts: u32,
    pub hyenas: u32,
    pub food: u32,
    pub drinks: u32,
    pub roars: u32,
    pub steps: f32,
    pub defeats: u32,
    pub ambushes: u32,
    pub cooperative_hunts: u32,
    pub dodges: u32,
    #[serde(default)]
    pub jumps: u32,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct StoryState {
    pub chapter: usize,
    pub start: Stats,
    pub visited: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Attack,
    Threat,
    Hit,
    Hurt,
    Roar,
    Jump,
    Collect,
    Discover,
    Quest,
    Level,
    Defeat,
    Claim,
    Feed,
}
#[derive(Debug, Clone)]
pub struct Notice {
    pub text: Text,
    pub ttl: f32,
}
#[derive(Debug, Clone)]
pub struct Spark {
    pub pos: V2,
    pub height: f32,
    pub life: f32,
    pub kind: Event,
}
#[derive(Debug, Default, Clone, Copy)]
pub struct Control {
    pub movement: V2,
    pub attack: bool,
    pub jump: bool,
    pub dodge: bool,
    pub interact: bool,
    pub roar: bool,
    pub sprint: bool,
    pub stalk: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DefeatCause {
    Combat,
    Hunger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Retreat {
    pub cause: DefeatCause,
    pub meals_lost: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    #[serde(default)]
    pub(crate) solo_hunters: [crate::solo_hunting::SoloHunter; 4],
    pub player: Player,
    pub pride: Pride,
    pub animals: Vec<Animal>,
    pub stats: Stats,
    #[serde(default)]
    pub story: StoryState,
    #[serde(default)]
    pub wild: crate::wild::Wild,
    #[serde(default)]
    pub narrative: crate::narrative::Narrative,
    #[serde(default)]
    pub campaign: Campaign,
    #[serde(default)]
    pub(crate) food_ledger: FoodLedger,
    pub chapter: usize,
    pub territories: [bool; 3],
    pub discoveries: [bool; 6],
    pub boss_dead: bool,
    /// Transient movement phase; never a world clock or saved calendar.
    #[serde(skip)]
    pub motion_phase: f32,
    pub rng: u64,
    #[serde(default)]
    pub rare_wildlife_timer: f32,
    pub difficulty: u32,
    pub achievements: [bool; 10],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retreat: Option<Retreat>,
    #[serde(skip)]
    pub notices: Vec<Notice>,
    #[serde(skip)]
    pub events: Vec<Event>,
    #[serde(skip)]
    pub sparks: Vec<Spark>,
    #[serde(skip)]
    pub target: Option<u32>,
    #[serde(skip)]
    pub chapter_flash: f32,
    #[serde(skip)]
    pub save_due: bool,
    #[serde(skip)]
    dodge_buffer: Option<(f32, V2)>,
    #[serde(skip)]
    player_recovery: MovementRecovery,
    #[serde(skip)]
    pub(crate) hunt_plan: Option<crate::hunting::HuntPlan>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new(1)
    }
}
impl Game {
    pub fn set_difficulty(&mut self, difficulty: u32) {
        let difficulty = difficulty.min(2);
        if self.difficulty != difficulty {
            self.difficulty = difficulty;
            self.save_due = true;
        }
        self.scale_saved_rival();
        for animal in &mut self.animals {
            if animal.id == 40 && animal.species == Species::Rival && animal.alive() {
                let rage = rival_rage(animal.health_fraction(), difficulty);
                if rage == 2 && animal.rage < 2 {
                    animal.combo = 1;
                }
                animal.rage = rage;
            }
        }
    }
    pub(crate) fn opening_prey_health(&mut self) {
        if self.chapter == 0 {
            for animal in &mut self.animals {
                if animal.id == 0 && animal.species == Species::Gazelle && animal.alive() {
                    animal.health = animal.health.min(26.);
                }
            }
        }
    }
    pub fn new(difficulty: u32) -> Self {
        let mut rng = Rng(88171234);
        let mut animals = Vec::new();
        // Guaranteed prey close to home makes the first objective discoverable.
        for (species, pos) in [
            (Species::Gazelle, V2::new(-10., -12.)),
            (Species::Gazelle, V2::new(9., 26.)),
            (Species::Gazelle, V2::new(-17., 18.)),
            (Species::Warthog, V2::new(16., 37.)),
        ] {
            animals.push(Animal::new(
                animals.len() as u32,
                species,
                pos,
                rng.range(0., 6.28),
            ));
        }
        animals[0].health = 26.;
        // Keep the ordinary wildlife layout stable while story guards enter later.
        for _ in 0..2 {
            rng.range(0., 6.28);
        }
        for i in 0..34 {
            let species = match i % 7 {
                0 | 1 => Species::Gazelle,
                2 => Species::Zebra,
                3 => Species::Warthog,
                4 => Species::Buffalo,
                _ => Species::Hyena,
            };
            let mut pos = V2::new(rng.range(-76., 76.), rng.range(-72., 64.));
            if pos.dist(CAMP) < 20. || pos.dist(WATER) < 14. {
                pos.x += 28.;
            }
            animals.push(Animal::new(i + 6, species, pos, rng.range(0., 6.28)));
        }
        let mut game = Self {
            player: Player::default(),
            pride: Pride::default(),
            animals,
            stats: Stats::default(),
            story: StoryState::default(),
            wild: crate::wild::Wild::default(),
            narrative: crate::narrative::Narrative {
                actors: crate::narrative::initial_field_actors(),
                ..Default::default()
            },
            campaign: Campaign {
                active: true,
                screenplay: 2,
                geography: 3,
                hunt_target: HuntTarget::Undecided,
                ..Campaign::default()
            },
            food_ledger: FoodLedger::default(),
            solo_hunters: Default::default(),
            chapter: 0,
            territories: [false; 3],
            discoveries: [false; 6],
            boss_dead: false,
            motion_phase: 0.,
            rng: rng.0,
            rare_wildlife_timer: 0.,
            difficulty: difficulty.min(2),
            achievements: [false; 10],
            retreat: None,
            notices: vec![],
            events: vec![],
            sparks: vec![],
            target: None,
            chapter_flash: 0.,
            save_due: true,
            dodge_buffer: None,
            player_recovery: MovementRecovery::default(),
            hunt_plan: None,
        };
        game.place_patrols();
        game.fit_boundaries();
        for a in &mut game.animals {
            if a.alive() && !a.species.predator() {
                a.pos = a.species.camp_target(a.pos);
                a.home = a.species.camp_target(a.home);
            }
        }
        let mut meal = Animal::new(
            crate::mainline::SENA_MEAL_ID,
            Species::Gazelle,
            crate::mainline::SENA_MEAL_SITE,
            0.,
        );
        meal.health = 0.;
        meal.food = 1;
        meal.corpse = 180.;
        game.animals.push(meal);
        game.notice(Text("A new journey. A new pride.", "新的旅程，新的狮群。"));
        game
    }
    pub(crate) fn place_patrols(&mut self) {
        // The ravine has its own pair of guards. Roaming hyenas hunt the
        // meadow instead of overlapping the cub's approach and exit.
        for a in self
            .animals
            .iter_mut()
            .filter(|a| a.species == Species::Hyena && (6..40).contains(&a.id))
        {
            let home = match a.id {
                // Hunt the slopes below the ridge trail. The crossing and
                // the king's approach stay separate from these patrols.
                12 => V2::new(-75., -62.),
                18 => V2::new(-74., 11.),
                39 => V2::new(55., -67.),
                _ if a.home.dist(CUB) < 14. => V2::new(34., 56.),
                _ => continue,
            };
            if a.home == home {
                continue;
            }
            a.home = home;
            a.alert = 0.;
            a.windup = 0.;
            a.strike_path = None;
            a.stun = 0.;
            a.knock = V2::default();
            a.speed = 0.;
        }
    }
    pub(crate) fn fit_boundaries(&mut self) {
        let access = self.access();
        self.player.pos = access.constrain_body(
            constrain_to_perimeter(self.player.pos, self.player.yaw, Body::LION),
            self.player.yaw,
            Body::LION,
        );
        for animal in &mut self.animals {
            let body = animal.species.body();
            animal.home = constrain_to_perimeter(animal.home, animal.yaw, body);
        }
    }
    pub fn validate(&self) -> bool {
        let p = &self.player;
        let finite = [
            p.yaw,
            p.health,
            p.stamina,
            p.hunger,
            p.jump,
            p.jump_v,
            p.jump_elapsed,
            p.jump_prepare,
            p.jump_speed,
            p.dodge_remaining,
            p.landing,
            p.attack,
            p.roar,
            p.invulnerable,
            p.evade,
            p.speed,
            p.phase,
            self.motion_phase,
            self.rare_wildlife_timer,
            self.stats.steps,
            self.pride.health,
            self.pride.yaw,
            self.pride.cooldown,
        ]
        .iter()
        .all(|v| v.is_finite());
        finite
            && self.food_mission().is_none_or(|m| m.chapter == self.chapter)
            && (0.0..120.).contains(&self.rare_wildlife_timer)
            && p.bite_origin.is_none_or(|o| o.finite() && o.dist(p.pos) < 4.)
            && p.dodge_direction.is_none_or(|d| d.finite() && (0.99..=1.01).contains(&d.len()))
            && p.jump_direction.is_none_or(|d| d.finite() && (0.99..=1.01).contains(&d.len()))
            && (0.0..=DODGE_DURATION).contains(&p.evade)
            && (0.0..=DODGE_MOVE_TIME).contains(&p.dodge_remaining)
            && (0.0..=JUMP_PREP_TIME).contains(&p.jump_prepare)
            && (0.0..=SPRINT_SPEED).contains(&p.jump_speed)
            && (p.jump_prepare == 0. || p.jump_direction.is_some())
            && p.pos.finite()
            && p.pos.x.abs() <= PLAY_X + 1.
            && (PLAY_Z_NEG - 1. ..=PLAY_Z_POS + 1.).contains(&p.pos.z)
            && self.pride.pos.finite()
            && self.pride.pos.x.abs() < 150.
            && self.pride.pos.z.abs() < 150.
            && self.pride.companions.iter().all(|c| {
                c.pos.finite()
                    && c.pos.x.abs() < 150.
                    && c.pos.z.abs() < 150.
                    && c.yaw.is_finite()
                    && c.health.is_finite()
                    && (0.0..=180.0).contains(&c.health)
                    && c.cooldown.is_finite()
                    && (0.0..=SENA_STRIKE_INTERVAL).contains(&c.cooldown)
            })
            && (1..=30).contains(&p.level)
            && p.points <= 100
            && p.skills.iter().all(|v| *v <= 5)
            && p.coat <= 2
            && self.pride.stores <= 1021 // Includes food imported from an older save.
            && match self.retreat {
                Some(r) => p.health == 0. && r.meals_lost <= 2,
                None => p.health > 0.,
            }
            && p.health <= p.max_health()
            && p.stamina >= 0.
            && p.stamina <= p.max_stamina()
            && (0.0..=100.0).contains(&p.hunger)
            && self.chapter <= CHAPTERS.len()
            && self.difficulty <= 2
            && self.motion_phase >= 0.
            && self.motion_phase < 720.
            && self.animals.len() <= 64
            && self.wild.valid()
            && self.solo_state_valid()
            && self.narrative.actors.len() <= 4
            && self.narrative.actors.iter().all(|a| a.pos.finite()
                && a.pos.x.abs() < 150. && a.pos.z.abs() < 150.
                && a.yaw.is_finite() && a.speed.is_finite() && a.phase.is_finite())
            && self.campaign.valid()
            && self.animals.iter().all(|a| {
                a.id < 1000
                    && a.pos.finite()
                    && a.home.finite()
                    && a.drinking.valid()
                    && a.departure.is_none_or(|to| to.finite() && to.x.abs() < 150. && to.z.abs() < 150.)
                    && a.arrival.is_none_or(|to| to.finite() && to.x.abs() < 150. && to.z.abs() < 150.)
                    && a.story_origin.is_none_or(|p| p.finite() && p.x.abs() < 150. && p.z.abs() < 150.)
                    && a.strike_path.is_none_or(|(s,e)| s.finite() && e.finite() && s.dist(e) < 3.)
                    && a.pos.x.abs() < 150.
                    && a.pos.z.abs() < 150.
                    && [
                        a.yaw,
                        a.health,
                        a.alert,
                        a.fright,
                        a.fright_heading,
                        a.windup,
                        a.charge,
                        a.stun,
                        a.cooldown,
                        a.corpse,
                        a.respawn,
                        a.phase,
                        a.speed,
                        a.knock.x,
                        a.knock.z,
                        a.stagger_resist,
                    ]
                    .iter()
                    .all(|v| v.is_finite())
                    && a.max_health.is_finite()
                    && a.max_health >= 0.
                    && a.health >= 0.
                    && (0. ..=2.).contains(&a.fright)
                    && a.health <= a.health_cap() + 0.001
                    && a.food <= 8
            })
    }
    pub fn notice(&mut self, text: Text) {
        if self.notices.last().is_some_and(|n| n.text.0 == text.0) {
            return;
        }
        if self.notices.len() >= 4 {
            self.notices.remove(0);
        }
        self.notices.push(Notice { text, ttl: 4.5 });
    }
    pub(crate) fn emit(&mut self, event: Event, pos: V2) {
        if !matches!(event, Event::Hit | Event::Hurt) || pos.dist(self.player.pos) <= 18. {
            self.events.push(event);
        }
        if self.sparks.len() < 40 {
            self.sparks.push(Spark {
                pos,
                height: 1.4,
                life: 0.7,
                kind: event,
            });
        }
    }
    pub fn gain_xp(&mut self, amount: u32) {
        self.player.xp = self.player.xp.saturating_add(amount);
        while self.player.level < 30 && self.player.xp >= self.player.next_xp() {
            self.player.xp -= self.player.next_xp();
            self.player.level += 1;
            self.player.points += 1;
            self.campaign.growth_hint = true;
            self.emit(Event::Level, self.player.pos);
            self.notice(Text(
                "Level up! Spend a point in Growth.",
                "等级提升！可在成长页分配技能点。",
            ));
        }
        if self.player.level == 30 {
            self.player.xp = self.player.xp.min(self.player.next_xp());
        }
        self.save_due = true;
    }
    pub fn upgrade(&mut self, index: usize) -> bool {
        if index >= 3 || self.player.points == 0 || self.player.skills[index] >= 5 {
            return false;
        }
        self.player.points -= 1;
        self.player.skills[index] += 1;
        if index == 2 {
            self.player.health += 22.;
        } else if index == 1 {
            self.player.stamina += 18.;
        }
        self.emit(Event::Level, self.player.pos);
        self.save_due = true;
        true
    }
    pub fn food_space(&self) -> u32 {
        self.food_capacity().saturating_sub(self.pride.stores)
    }
    pub(crate) fn collect_food(&mut self, available: u32) -> u32 {
        let gained = self.add_food(FoodIn::Hunt, available);
        self.stats.food = self.stats.food.saturating_add(gained);
        gained
    }
    pub fn at_den(&self) -> bool {
        self.player.pos.dist(CAMP) < 6.
    }
    /// Health is capped. A capped lion can still eat while hungry; the meal
    /// lock additionally requires hunger at or above HUNGRY_THRESHOLD.
    pub fn is_full(&self) -> bool {
        self.player.health >= self.player.max_health()
    }

    /// The status area shows Full once health is capped and hunger is not
    /// low; a hungry lion keeps eating even at full health.
    pub fn full_label(&self) -> bool {
        self.is_full() && self.player.hunger >= HUNGRY_THRESHOLD
    }

    /// Single status tag chosen by priority:
    /// combat > stalking > hungry > full.
    pub fn status_tag(&self) -> Option<StatusTag> {
        if self.in_combat() {
            Some(StatusTag::Combat)
        } else if self.player.stalking {
            Some(StatusTag::Stalking)
        } else if self.player.hunger < HUNGRY_THRESHOLD {
            Some(StatusTag::Hungry)
        } else if self.is_full() {
            Some(StatusTag::Full)
        } else {
            None
        }
    }

    /// A dangerous, alerted animal close enough to engage means the current
    /// context is combat. The range matches the combat music state, and the
    /// predicate drives both the status tag and the manual eating lock.
    pub fn in_combat(&self) -> bool {
        if self.retreat.is_some() {
            return false;
        }
        let access = self.access();
        self.animals.iter().any(|a| {
            a.alive()
                && a.active()
                && a.species.dangerous()
                && a.alert > 0.
                && access.contains(a.pos)
                && a.pos.dist(self.player.pos) < COMBAT_RANGE
                && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER && !self.boss_dead)
        })
    }

    pub(crate) fn meal_block_reason(&self) -> Option<Text> {
        if self.in_combat() {
            return Some(Text("You cannot eat while fighting.", "战斗中无法进食。"));
        }
        if self.pride.stores == 0 {
            return Some(Text(
                "No food left. Hunt for a meal.",
                "食物已用完，先去狩猎。",
            ));
        }
        if self.is_full() && self.player.hunger >= HUNGRY_THRESHOLD {
            return Some(Text(
                "You are already healthy and full.",
                "生命已满，无需进食。",
            ));
        }
        None
    }
    pub fn eat(&mut self) -> bool {
        if let Some(reason) = self.meal_block_reason() {
            self.notice(reason);
            return false;
        }
        self.consume_meal();
        true
    }
    pub(crate) fn consume_meal(&mut self) {
        self.spend_food(FoodOut::Player, 1);
        self.player.hunger = (self.player.hunger + 36.).min(100.);
        self.player.health = (self.player.health + MEAL_HEALTH).min(self.player.max_health());
        self.campaign.meals = self.campaign.meals.saturating_add(1);
        if self.chapter == 19 && self.food_mission().is_none() {
            self.mark_mainline(2);
        }
        self.emit(Event::Feed, self.player.pos);
        self.save_due = true;
    }

    /// Saves created before continuous healing meals existed could finish the
    /// opening meal step at full health, where the new rule refuses to eat.
    /// Make the tutorial meal heal a real gap so the step cannot soft-lock.
    pub fn repair_opening_meal(&mut self) {
        let pending_first_meal = self.chapter == 0 && self.campaign.steps & 2 == 0;
        if pending_first_meal
            && self.pride.stores > 0
            && self.player.health >= self.player.max_health()
        {
            self.player.health = self.player.max_health() - MEAL_HEALTH;
        }
    }
    fn resolve_empty_stomach(&mut self) -> bool {
        if self.player.hunger > 0. {
            return false;
        }
        if self.pride.stores == 0 {
            self.begin_retreat(DefeatCause::Hunger);
            return true;
        }
        self.consume_meal();
        self.notice(Text(
            "Ate one meal from the shared food.",
            "饱腹耗尽，你先吃下一份食物。",
        ));
        false
    }
    pub fn combat_hint(&self, world: &World) -> Option<CombatHint> {
        let player = self.player.pos;
        if self.retreat.is_some() || player.dist(CAMP) < 9. {
            return None;
        }
        let access = self.access();
        let mut imminent: Option<(f32, CombatHint)> = None;
        let mut open: Option<(f32, CombatHint)> = None;
        let mut lane_near = None;
        for a in &self.animals {
            if !a.active()
                || !a.species.dangerous()
                || !access.contains(a.pos)
                || a.species == Species::Rival && (self.boss_dead || self.chapter < BOSS_CHAPTER)
            {
                continue;
            }
            let distance = a.pos.dist(player);
            if distance >= 19. {
                continue;
            }
            let hint = |cue| CombatHint { cue, source: a.pos };
            let mut predict = |time, cue| {
                if imminent.is_none_or(|(soon, _)| time < soon) {
                    imminent = Some((time, hint(cue)));
                }
            };
            if let Some(lane) = a.charge_lane() {
                if world.melee_clear(a.pos, player) {
                    if (a.windup > 0. || !a.charge_hit) && lane.threatens(&self.player) {
                        let ahead = (player - lane.start).dot(lane.forward);
                        predict(
                            a.windup + ((ahead - CHARGE_NOSE) / CHARGE_SPEED).max(0.),
                            CombatCue::Sidestep,
                        );
                    } else if distance < 14. {
                        lane_near = Some(hint(CombatCue::WaitClear));
                    }
                }
                continue;
            }
            if a.windup > 0. {
                if a.melee_telegraph(world, access)
                    .is_some_and(|strike| strike.threatens(&self.player, world))
                {
                    predict(a.windup, CombatCue::Dodge);
                }
            } else if distance < 5.
                && world.melee_clear(player, a.pos)
                && (a.pos - player).unit().dot(V2::from_angle(self.player.yaw)) > 0.1
                && if a.species == Species::Rival {
                    a.alert > 0. && a.cooldown >= RIVAL_COUNTER_UNTIL + BITE_CONTACT
                } else {
                    a.strike_path.is_some()
                }
                && open.is_none_or(|(nearest, _)| distance < nearest)
            {
                open = Some((distance, hint(CombatCue::Counter)));
            }
        }
        imminent.or(open).map(|(_, hint)| hint).or(lane_near)
    }
    #[cfg(test)]
    fn roar(&mut self) {
        self.roar_in(&World::new());
    }

    fn roar_in(&mut self, world: &World) {
        if self.player.roar > 0. || self.player.stamina < 20. {
            return;
        }
        self.player.roar = 7.;
        if self.chapter == 23 && self.at_camp_summit() {
            self.player.attack = 0.;
            self.player.bite_origin = None;
            self.player.dodge_direction = None;
        }
        self.player.stamina -= 20.;
        self.stats.roars += 1;
        self.mainline_roar_in(world);
        self.scatter_wounded_predators_in(world);
        self.emit(Event::Roar, self.player.pos);
        let p = self.player.pos;
        let access = self.access();
        for a in &mut self.animals {
            if !a.species.predator() && a.roar_vulnerable(p, world) {
                let away = (a.pos - p).angle();
                // Turn across the hunter's line so the escape opens a flank.
                a.fright_heading = [1.45, -1.45, 0.]
                    .map(|turn| away + turn)
                    .into_iter()
                    .max_by(|&a_yaw, &b_yaw| {
                        let clearance = |yaw| {
                            let to = a.pos + V2::from_angle(yaw) * 3.;
                            if !a.species.camp_step(a.pos, to) {
                                return -1.;
                            }
                            let next = access
                                .move_body(world, a.pos, a.yaw, to, yaw, a.species.body())
                                .0;
                            next.dist(a.pos) + if yaw == away { -0.3 } else { 0. }
                        };
                        clearance(a_yaw).total_cmp(&clearance(b_yaw))
                    })
                    .unwrap_or(away);
                a.fright = 2.;
                a.fright_spent = true;
                a.arrival = None;
                a.stop_drinking();
                a.navigation = Navigation::default();
                a.alert = 5.;
                a.cooldown = a.cooldown.max(2.);
                a.strike_path = None;
                a.windup = 0.;
                a.charge = 0.;
                a.stun = 0.;
                a.knock = V2::default();
            }
        }
        if self.call_ambush() {
            self.notice(Text("The pride closes in.", "狮群正从两侧合围。"));
        }
        if self.chapter == 11 && !self.territories[1] && p.dist(STONES[1]) <= 6. {
            if self.campaign.steps & 1 == 0
                && !self.animals.iter().any(|a| a.id == HERD_ID && !a.alive())
            {
                let prey = if self.hunt_species() == Species::Giraffe {
                    Text("Defeat the giraffe first.", "先战胜长颈鹿，再宣示领地。")
                } else {
                    Text("Defeat the elephant first.", "先战胜大象，再宣示领地。")
                };
                self.notice(prey);
            } else if self.animals.iter().any(|a| self.blocks_claim(a, 1)) {
                self.notice(Text(
                    "Predators still contest this territory.",
                    "附近仍有敌人，先清除威胁。",
                ));
            } else {
                self.territories[1] = true;
                self.gain_xp(28);
                self.emit(Event::Claim, STONES[1]);
                self.notice(Text(
                    "This territory belongs to your pride.",
                    "这片土地属于你的狮群。",
                ));
            }
        }
        self.secure_local_den();
    }
    pub(crate) fn hurt_animal(&mut self, index: usize, damage: f32) {
        self.hurt_animal_from(index, damage, self.player.pos, false);
    }

    pub(crate) fn hurt_animal_from(
        &mut self,
        index: usize,
        damage: f32,
        attacker: V2,
        hunter: bool,
    ) {
        if !self.animals[index].active()
            || self.final_actor_protected(self.animals[index].id)
            || self.animals[index].species == Species::Rival && self.chapter < BOSS_CHAPTER
        {
            return;
        }
        let animal = &self.animals[index];
        let damage =
            damage * directional_damage(animal.yaw, attacker - animal.pos, Some(animal.species));
        if self.chapter == 10
            && crate::campaign::REUNION_SISTERS.contains(&self.animals[index].id)
            && self.animals[index].health - damage <= crate::campaign::REUNION_RETREAT_HEALTH
        {
            self.finish_reunion(self.animals[index].id);
            return;
        }
        let thorn_retreat = self
            .thorn_guard_defeat_bit(self.animals[index].id)
            .is_some();
        let a = &mut self.animals[index];
        a.stop_drinking();
        let mut damage = if a.species == Species::Rival && a.cooldown < RIVAL_COUNTER_UNTIL {
            damage * 0.55
        } else {
            damage
        };
        if hunter && self.chapter == 4 && a.id == AMBUSH_ID {
            damage = damage.min((a.health - 1.).max(0.));
        }
        a.health = (a.health - damage).max(0.);
        a.alert = 8.;
        let pos = a.pos;
        let species = a.species;
        if thorn_retreat && !a.alive() {
            let id = a.id;
            self.retreat_thorn_guard(id);
            self.emit(Event::Hit, pos);
            return;
        }
        let killed = !a.alive();
        let assisted = a.sena_hit;
        let mission_hit = self.chapter == 1 && a.id == 105 && damage > 0.;
        if killed {
            a.reset_opportunities();
            a.food = species.food();
            a.strike_path = None;
            a.corpse = if a.id == AMBUSH_ID && !assisted {
                12.
            } else {
                60.
            };
            a.respawn = if species.predator() {
                300.
            } else if a.id == AMBUSH_ID {
                12.
            } else if a.id <= 2 {
                42.
            } else {
                180.
            };
            a.windup = 0.;
            a.charge = 0.;
            a.stun = 0.;
            a.knock = V2::default();
            a.speed = 0.;
        } else if a.fright == 0.
            && a.stagger_resist == 0.
            && !species.large()
            && !(species == Species::Nomad && a.windup > 0.)
            && !(species == Species::Rival && (a.windup > 0. || a.charge > 0.))
        {
            let away = pos - attacker;
            let dir = if away.len() > 0.001 {
                away.unit()
            } else {
                V2::from_angle(self.player.yaw)
            };
            let force = match species {
                Species::Rival => 2.2,
                Species::Buffalo => 2.8,
                _ => 4.3,
            };
            a.knock = dir * force;
            a.strike_path = None;
            a.stun = if species == Species::Rival {
                0.22
            } else {
                0.32
            };
            a.stagger_resist = if matches!(species, Species::Rival | Species::Nomad) {
                2.6
            } else {
                1.8
            };
            a.windup = 0.;
            a.charge = 0.;
        }
        if mission_hit {
            self.mark_mainline(4);
        }
        self.emit(Event::Hit, pos);
        if killed {
            if assisted && !species.predator() {
                self.stats.cooperative_hunts += 1;
            }
            self.stats.hunts += 1;
            if species == Species::Hyena {
                self.stats.hyenas += 1;
            }
            if species == Species::Rival {
                self.boss_dead = true;
                self.campaign.mainline_hold = crate::mainline::VICTORY_HOLD;
                if self.chapter == BOSS_CHAPTER {
                    self.player.stamina = 0.;
                }
                self.target = None;
                self.save_due = true;
            }
            self.gain_xp(species.xp());
        }
    }
    fn start_bite(&mut self, world: &World) {
        if self.player.attack > 0. || self.player.stamina < 6. {
            return;
        }
        self.player.ambush_target = None;
        if self.player.stalking {
            let p = self.player.pos;
            let access = self.access();
            let facing = V2::from_angle(self.player.yaw);
            if let Some(a) = self
                .animals
                .iter_mut()
                .filter(|a| {
                    a.active()
                        && access.contains(a.pos)
                        && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                        && a.pos.dist(p) < 6. + if a.species.large() { 1.2 } else { 0. }
                        && (a.pos - p).unit().dot(facing) > 0.1
                        && world.melee_clear(p, a.pos)
                })
                .min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)))
            {
                if !a.ambush_spent
                    && a.alert == 0.
                    && a.pos.dist(p)
                        >= a.stalk_detection_for(
                            p,
                            self.player.skills[1],
                            self.chapter == 0 && a.id == 0 && a.species == Species::Gazelle,
                        )
                {
                    a.ambush_spent = true;
                    self.player.ambush_target = Some(a.id);
                }
            }
        }
        self.player.attack = BITE_CYCLE;
        self.player.bite_origin = Some(self.player.pos);
        self.player.stamina -= 6.;
        self.emit(Event::Attack, self.player.pos);
    }
    fn bite_contact(&mut self, world: &World) {
        let ambush = self.player.ambush_target.take();
        let p = self.player.pos;
        let reach = if self.player.jump > 0.15 || self.player.speed > 5. {
            4.8
        } else {
            4.5
        };
        let target = self
            .animals
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.active()
                    && self.access().contains(a.pos)
                    && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                    && a.pos.dist(p) < reach + if a.species.large() { 1.2 } else { 0. }
                    && (self.player.bite_origin.is_none() || {
                        let muzzle = p + V2::from_angle(self.player.yaw) * 2.1;
                        let body = a.species.body();
                        body.closest(a.pos, a.yaw, muzzle).dist(muzzle) < body.radius + 0.88
                    })
                    && (a.pos - p).unit().dot(V2::from_angle(self.player.yaw)) > 0.1
                    && world.melee_clear(p, a.pos)
            })
            .min_by(|(_, a), (_, b)| a.pos.dist(p).total_cmp(&b.pos.dist(p)))
            .map(|(i, _)| i);
        if let Some(i) = target {
            let ambushed = ambush == Some(self.animals[i].id);
            let multiplier = if ambushed {
                1.8
            } else if self.player.jump > 0.15 || self.player.speed > 5. {
                1.3
            } else {
                1.
            };
            self.target = Some(self.animals[i].id);
            if ambushed {
                self.stats.ambushes += 1;
            }
            self.hurt_animal(i, self.player.damage() * multiplier);
        }
    }

    fn hurt_player_from(&mut self, damage: f32, toward_attacker: V2) {
        self.hurt_player(damage * directional_damage(self.player.yaw, toward_attacker, None));
    }
    fn hurt_player(&mut self, damage: f32) {
        if self.retreat.is_some() {
            return;
        }
        if self.player.evade > 0. {
            if damage >= 1. {
                self.stats.dodges += 1;
                self.save_due = true;
            }
            return;
        }
        if self.player.invulnerable > 0. {
            return;
        }
        let scale = match self.difficulty {
            0 => 0.55,
            2 => 1.35,
            _ => 1.,
        };
        self.player.health = (self.player.health - damage * scale).max(0.);
        self.player.invulnerable = 0.55;
        if self.player.health <= 0. {
            self.begin_retreat(DefeatCause::Combat);
        } else {
            self.emit(Event::Hurt, self.player.pos);
        }
    }
    fn begin_retreat(&mut self, cause: DefeatCause) {
        if self.retreat.is_some() {
            return;
        }
        let protected = if self.waters() == 2 {
            self.food_plan().1
        } else {
            0
        };
        let meals_lost = self.pride.stores.saturating_sub(protected).min(2);
        self.spend_food(FoodOut::Loss, meals_lost);
        self.retreat = Some(Retreat { cause, meals_lost });
        self.stats.defeats = self.stats.defeats.saturating_add(1);
        self.wild.next_event = self.wild.next_event.max(90.);
        self.player.health = 0.;
        self.player.speed = 0.;
        self.player.jump = 0.;
        self.player.jump_v = 0.;
        self.player.ledge_jump = false;
        self.player.jump_elapsed = 0.;
        self.player.jump_prepare = 0.;
        self.player.jump_speed = 0.;
        self.player.jump_direction = None;
        self.player.landing = 0.;
        self.player.bite_origin = None;
        self.player.bite_held = false;
        self.player.attack = 0.;
        self.player.evade = 0.;
        self.player.dodge_remaining = 0.;
        self.player.dodge_direction = None;
        if self.chapter == 23 && self.player.roar > 5.8 {
            self.campaign.steps &= !1;
        }
        self.player.roar = 0.;
        self.target = None;
        self.dodge_buffer = None;
        self.emit(Event::Defeat, self.player.pos);
        self.save_due = true;
    }
    pub fn complete_retreat(&mut self, world: &World) {
        if self.retreat.take().is_none() {
            return;
        }
        self.player.yaw = std::f32::consts::PI;
        self.player.pos = world.resolve_body(CAMP_APPROACH, self.player.yaw, Body::LION);
        self.player.health = self.player.max_health() * 0.5;
        self.player.stamina = self.player.max_stamina();
        self.player.hunger = self.player.hunger.max(35.);
        self.player.invulnerable = 5.;
        self.player.stalking = false;
        self.pride.speed = 0.;
        for companion in &mut self.pride.companions {
            companion.speed = 0.;
        }
        self.sparks.clear();
        self.notices.clear();
        self.save_due = true;
    }
    pub fn update(&mut self, dt: f32, input: Control, world: &World) {
        if !dt.is_finite() || dt <= 0. || self.retreat.is_some() {
            return;
        }
        let dt = dt.min(0.05);
        let mut player_recovery = std::mem::take(&mut self.player_recovery);
        self.sync_story();
        self.normalize_final_hunt();
        let return_staging = self.return_staging();
        if return_staging {
            self.player.stamina = 0.;
        }
        let input = if self.chapter == 23
            && (self.campaign.steps & 1 != 0 && self.player.roar > 5.8
                || input.roar
                    && self.player.roar == 0.
                    && self.player.stamina >= 20.
                    && self.at_camp_summit())
        {
            Control {
                roar: input.roar,
                ..Default::default()
            }
        } else {
            input
        };
        self.events.clear();
        if self.final_kill_scene() {
            self.move_final_actors(dt, world);
            self.advance_story();
            return;
        }
        if self.campaign.mainline_hold > 0. && self.chapter != 10 {
            self.tick_mainline_hold(dt, world);
            return;
        }
        self.tick_narrative(dt, world);
        if self.chapter == 22 && self.campaign.return_speaker.is_some() {
            self.player.dodge_direction = None;
            self.player.jump_elapsed = 0.;
            self.player.jump_prepare = 0.;
            self.player.jump_speed = 0.;
            self.player.jump_direction = None;
            self.player.ledge_jump = false;
            self.player.evade = 0.;
            self.player.dodge_remaining = 0.;
            self.update_animals(dt, world);
            self.perform_return_greeting(dt, world);
            self.advance_story();
            return;
        }
        if self.campaign.instinct_performance > 0. {
            self.campaign.instinct_performance = (self.campaign.instinct_performance - dt).max(0.);
            let stroke = ((self.campaign.instinct_performance - 2.6) / 0.6).clamp(0., 1.);
            self.player.attack = stroke * 0.4;
            self.player.jump = if stroke > 0. {
                (stroke * std::f32::consts::PI).sin() * 0.35
            } else {
                0.
            };
            if self.campaign.instinct_performance == 0. {
                self.advance_story();
            }
            return;
        }
        if self.resolve_empty_stomach() {
            return;
        }
        self.notices.iter_mut().for_each(|n| n.ttl -= dt);
        self.notices.retain(|n| n.ttl > 0.);
        self.sparks.iter_mut().for_each(|p| {
            p.life -= dt;
            p.height += dt * 1.3;
        });
        self.sparks.retain(|p| p.life > 0.);
        self.chapter_flash = (self.chapter_flash - dt).max(0.);
        self.update_rare_wildlife(dt, world);
        self.update_wild(dt, world);
        self.update_supplies(dt);
        self.dodge_buffer = if input.dodge
            && self.player.jump_prepare == 0.
            && self.player.jump == 0.
            && !self.player.ledge_jump
        {
            let direction = if input.movement.len() > 0.05 {
                input.movement.unit()
            } else {
                V2::from_angle(self.player.yaw) * -1.
            };
            Some((0.14, direction))
        } else {
            self.dodge_buffer
                .and_then(|(time, direction)| (time > dt).then_some((time - dt, direction)))
        };
        let aim = self
            .animals
            .iter()
            .filter(|a| {
                a.active()
                    && self.access().contains(a.pos)
                    && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                    && a.pos.dist(self.player.pos) < if a.species.large() { 6.2 } else { 5. }
                    && (a.pos - self.player.pos)
                        .unit()
                        .dot(V2::from_angle(self.player.yaw))
                        > 0.1
                    && world.melee_clear(self.player.pos, a.pos)
            })
            .min_by(|a, b| {
                a.pos
                    .dist(self.player.pos)
                    .total_cmp(&b.pos.dist(self.player.pos))
            })
            .map(|a| (a.id, (a.pos - self.player.pos).angle()));
        self.target = aim.map(|a| a.0);
        let threatened = self.animals.iter().any(|a| {
            a.alive() && a.species.dangerous() && a.alert > 0. && a.pos.dist(self.player.pos) < 18.
        });
        let drinking_at_spring =
            self.chapter == 15 && self.campaign.steps & 6 == 2 && self.at_spring_drink_site();
        let access = self.access();
        let p = &mut self.player;
        p.landing = (p.landing - dt).max(0.);
        let previous_attack = p.attack;
        p.attack = (p.attack - dt).max(0.);
        let contact =
            previous_attack > BITE_CYCLE - BITE_CONTACT && p.attack <= BITE_CYCLE - BITE_CONTACT;
        p.roar = (p.roar - dt).max(0.);
        p.invulnerable = (p.invulnerable - dt).max(0.);
        let grounded = p.movement_action_idle();
        if grounded && p.stamina >= DODGE_STAMINA {
            if let Some((_, direction)) = self.dodge_buffer.take() {
                p.bite_origin = None;
                p.attack = 0.;
                p.landing = 0.;
                p.stamina -= DODGE_STAMINA;
                p.evade = DODGE_DURATION;
                p.dodge_remaining = DODGE_MOVE_TIME;
                p.dodge_direction = Some(direction);
                self.stats.dodges += 1;
            } else if input.jump && p.landing == 0. {
                p.bite_origin = None;
                p.attack = 0.;
                p.ledge_jump = camp_rock_height(p.pos).is_some();
                let minimum_speed = if p.ledge_jump {
                    DODGE_SPEED
                } else {
                    JUMP_SPEED
                };
                p.jump_speed = if input.movement.len() > 0.05 {
                    p.speed.clamp(minimum_speed, SPRINT_SPEED)
                } else {
                    minimum_speed
                };
                p.jump_prepare = JUMP_PREP_TIME;
                p.jump_elapsed = 0.;
                p.jump_direction = Some(if input.movement.len() > 0.05 {
                    input.movement.unit()
                } else {
                    V2::from_angle(p.yaw)
                });
                p.stamina -= DODGE_STAMINA;
                p.evade = 0.;
                self.stats.jumps += 1;
            }
        }
        let preparing = p.jump_prepare > 0.;
        let preparation_time = p.jump_prepare.min(dt);
        p.jump_prepare = (p.jump_prepare - dt).max(0.);
        if preparing {
            p.yaw = angle_lerp(
                p.yaw,
                p.jump_direction
                    .unwrap_or_else(|| V2::from_angle(p.yaw))
                    .angle(),
                (dt * 25.).min(1.),
            );
            if p.jump_prepare == 0. {
                p.jump_v = if p.ledge_jump {
                    LEDGE_LAUNCH_SPEED
                } else {
                    JUMP_LAUNCH_SPEED
                };
                self.events.push(Event::Jump);
            }
        }
        let motion_dt = dt - preparation_time;
        let dodge_time = p.dodge_remaining.clamp(0., dt);
        let evading = dodge_time > 0.;
        let dodge_direction = p
            .dodge_direction
            .unwrap_or_else(|| V2::from_angle(p.yaw) * -1.);
        p.evade = (p.evade - dt).max(0.);
        p.dodge_remaining = (p.dodge_remaining - dt).max(0.);
        let airborne = p.jump_prepare == 0. && (p.jump > 0. || p.jump_v > 0. || p.ledge_jump);
        // A saved airborne action can carry its direction in the shared field.
        if airborne && p.jump_direction.is_none() {
            p.jump_direction = p.dodge_direction.take();
            p.evade = 0.;
        }
        let gravity = if p.ledge_jump {
            LEDGE_GRAVITY
        } else {
            JUMP_GRAVITY
        };
        let feet_y = height(p.pos) + p.jump;
        let flight_time = if p.ledge_jump {
            motion_dt
        } else if airborne {
            ((p.jump_v + (p.jump_v * p.jump_v + 2. * JUMP_GRAVITY * p.jump).sqrt()) / JUMP_GRAVITY)
                .clamp(0., motion_dt)
        } else {
            0.
        };
        p.stalking = input.stalk && !input.sprint && !evading && !airborne && !preparing;
        let strength = input.movement.len().min(1.);
        let moving = strength > 0.05;
        let sprint = input.sprint
            && !input.stalk
            && !evading
            && !airborne
            && !preparing
            && p.stamina > MIN_SPRINT_STAMINA
            && p.hunger > 0.
            && moving;
        let full_pace_stamina = p.max_stamina() * FULL_PACE_STAMINA_FRACTION;
        let walk_fraction = (p.stamina / full_pace_stamina).clamp(0., 1.);
        let walk_speed = EXHAUSTED_WALK_SPEED + (WALK_SPEED - EXHAUSTED_WALK_SPEED) * walk_fraction;
        let speed = if p.stalking {
            2.1
        } else if sprint {
            // Fade out the sprint boost at the recovery threshold so holding
            // R2 on empty cannot alternate between a walk and a full sprint.
            let boost = ((p.stamina - MIN_SPRINT_STAMINA)
                / (full_pace_stamina - MIN_SPRINT_STAMINA))
                .clamp(0., 1.);
            walk_speed + (SPRINT_SPEED - walk_speed) * boost
        } else {
            walk_speed
        };
        let footing = 1. - water_depth(p.pos) * 0.55;
        let travel = if evading {
            dodge_direction * (DODGE_SPEED * dodge_time)
        } else if airborne {
            p.jump_direction.unwrap_or_else(|| V2::from_angle(p.yaw))
                * (p.jump_speed.max(if p.ledge_jump {
                    DODGE_SPEED
                } else {
                    JUMP_SPEED
                }) * flight_time)
        } else if preparing {
            V2::default()
        } else if moving {
            input.movement.unit() * (speed * strength * dt * footing)
        } else {
            V2::default()
        };
        let facing = if airborne || evading || preparing {
            p.yaw
        } else if moving {
            angle_lerp(p.yaw, travel.angle(), dt * 13.)
        } else if input.attack {
            aim.map(|a| angle_lerp(p.yaw, a.1, dt * 10.))
                .unwrap_or(p.yaw)
        } else if drinking_at_spring {
            angle_lerp(p.yaw, (SPRING - p.pos).angle(), (dt * 8.).min(1.))
        } else {
            p.yaw
        };
        let (destination, facing) = if let Some(origin) = p.bite_origin {
            let (forward, _) = bite_arc(p.attack);
            let end = origin + V2::from_angle(p.yaw) * (BITE_DISTANCE * forward);
            // Stop on the prey's body instead of using the leap to push it
            // away before the jaws close. The retreat stays on the same path.
            let end = if BITE_CYCLE - p.attack <= 0.23 {
                let delta = end - p.pos;
                let steps = (delta.len() / 0.10).ceil().max(1.) as u32;
                let mut clear = p.pos;
                for i in 1..=steps {
                    let q = p.pos + delta * (i as f32 / steps as f32);
                    if self.animals.iter().any(|a| {
                        a.alive()
                            && a.pos.dist(q) < 6.
                            && body_contact(
                                (q, p.yaw, Body::LION),
                                (a.pos, a.yaw, a.species.body()),
                            )
                            .1 > 0.
                    }) {
                        break;
                    }
                    clear = q;
                }
                clear
            } else {
                // The outward stroke may have been shortened by a body or wall.
                // Never step farther forward while the animation is recoiling.
                let previous_forward = bite_arc(previous_attack).0.max(0.0001);
                origin + (p.pos - origin) * (forward / previous_forward).clamp(0., 1.)
            };
            (end, p.yaw)
        } else {
            (p.pos + travel, facing)
        };
        let ledge_floor = p.ledge_jump
            && airborne
            && p.jump_v < 0.
            && (player_recovery.active()
                || (!camp_support_clear(p.pos, p.yaw, Body::LION)
                    && feet_y <= body_floor(p.pos, p.yaw, Body::LION) + 0.025));
        let mut ledge_recovering = false;
        let recovery = if ledge_floor {
            let next = world.recover_ledge_landing(
                access,
                &mut player_recovery,
                p.pos,
                p.yaw,
                feet_y,
                travel.len(),
                dt,
            );
            ledge_recovering = next.is_some();
            self.player_recovery = player_recovery;
            next
        } else if moving
            && !preparing
            && !airborne
            && !evading
            && !input.attack
            && !input.interact
            && !input.roar
            && !drinking_at_spring
            && p.attack == 0.
            && p.bite_origin.is_none()
        {
            player_recovery.steer(travel.unit());
            let allowed = |q: V2| {
                self.animals
                    .iter()
                    .filter(|a| a.active() && a.pos.dist(p.pos) < 9.)
                    .all(|a| {
                        let other = (a.pos, a.yaw, a.species.body());
                        let start_overlap = body_contact((p.pos, p.yaw, Body::LION), other).1;
                        let overlap = body_contact((q, p.yaw, Body::LION), other).1;
                        overlap <= start_overlap.max(0.) + 0.005
                    })
            };
            let next = world.recover_movement(
                access,
                &mut player_recovery,
                p.pos,
                p.yaw,
                Body::LION,
                travel,
                travel.len(),
                dt,
                &allowed,
            );
            self.player_recovery = player_recovery;
            next
        } else {
            None
        };
        let (next, yaw) = if let Some(next) = recovery {
            (next, p.yaw)
        } else if p.ledge_jump && airborne {
            (
                world.move_body_air(p.pos, p.yaw, destination, feet_y, access),
                p.yaw,
            )
        } else {
            access.move_body(world, p.pos, p.yaw, destination, facing, Body::LION)
        };
        if p.bite_origin.is_none() {
            p.speed = p.pos.dist(next) / dt;
        } else if p.attack <= BITE_CYCLE - BITE_LANDED {
            p.bite_origin = None;
            p.speed = 0.;
        }
        p.pos = next;
        p.yaw = yaw;
        crate::gait::advance(&mut p.phase, "lion", p.speed, dt, 1., p.stalking);
        self.stats.steps += p.speed * dt;
        // A hungry lion cannot catch its breath: low food saps stamina
        // recovery, so the hunt-and-eat loop matters before damage begins.
        let recovery = if p.attack > 0. {
            3.
        } else if p.hunger < 25. {
            8.
        } else {
            16.
        };
        p.stamina = if return_staging {
            0.
        } else {
            (p.stamina + if sprint { -10. * dt } else { recovery * dt }).clamp(0., p.max_stamina())
        };
        p.hunger = (p.hunger - dt * (if sprint { 0.25 } else { 0.15 })).max(0.);
        if p.hunger > 65. && p.attack == 0. && !threatened && p.health < p.max_health() {
            p.health = (p.health + dt * 0.18).min(p.max_health());
            p.hunger = (p.hunger - dt * 0.18).max(0.);
        }
        if airborne {
            if ledge_recovering {
                // Time spent resting against the cliff does not build falling speed.
                p.jump_v = p.jump_v.max(-3.);
            }
            let supported = camp_support_clear(p.pos, p.yaw, Body::LION);
            let floor = if p.ledge_jump && !supported {
                body_floor(p.pos, p.yaw, Body::LION)
            } else {
                height(p.pos)
            };
            let next_y = if ledge_recovering && !supported {
                // Keep the clearance of the selected path until the footprint
                // clears the overhang, even if the terrain dips along the way.
                feet_y
            } else if p.ledge_jump {
                feet_y + p.jump_v * motion_dt - 0.5 * gravity * motion_dt * motion_dt
            } else {
                height(p.pos) + p.jump + p.jump_v * motion_dt
                    - 0.5 * gravity * motion_dt * motion_dt
            };
            p.jump = (next_y.max(floor) - height(p.pos)).max(0.);
            p.jump_v -= motion_dt * gravity;
            p.jump_elapsed += motion_dt;
            if p.jump == 0. && supported && p.jump_v <= 0. {
                p.jump_v = 0.;
                p.ledge_jump = false;
                p.jump_elapsed = 0.;
                p.landing = JUMP_LAND_TIME;
                p.jump_direction = None;
                p.jump_speed = 0.;
                self.player_recovery = MovementRecovery::default();
            }
        }
        if p.dodge_remaining == 0. {
            p.dodge_direction = None;
        }
        if self.resolve_empty_stomach() {
            return;
        }
        if contact && self.player.attack > 0. {
            self.bite_contact(world);
        }
        // A fresh press always leaps. Holding attack while pursuing an
        // out-of-range target keeps the stick free to close the distance.
        if input.attack
            && !evading
            && !airborne
            && !preparing
            && !input.jump
            && !input.dodge
            && (!self.player.bite_held || !moving || aim.is_some())
        {
            self.start_bite(world);
        }
        self.player.bite_held = input.attack;
        if input.attack
            && aim.is_none()
            && self.player.attack > BITE_CYCLE - 0.06
            && self.animals.iter().any(|a| {
                a.alive()
                    && !a.species.predator()
                    && a.alert > 0.
                    && a.pos.dist(self.player.pos) < 22.
            })
        {
            self.missed_hunt_line();
        }
        if self.campaign.mainline_hold > 0. && self.chapter != 10 {
            return;
        }
        if self.chapter == 10 && !self.campaign.sisters_joined {
            if let Some(sister) = self.animals.iter().find(|a| {
                crate::campaign::REUNION_SISTERS.contains(&a.id) && a.pos.dist(self.player.pos) < 9.
            }) {
                let sister = sister.id;
                if input.roar || self.player.dodge_direction.is_some() {
                    self.mark_mainline(1);
                }
                if self.campaign.steps & 1 != 0
                    && self.player.jump == 0.
                    && self.player.jump_v == 0.
                {
                    self.finish_reunion(sister);
                    return;
                }
            }
        }
        if input.roar && !self.handle_spring_roar() {
            self.roar_in(world);
        }
        if input.interact {
            self.interact_in(Some(world));
        }
        if self.sena_meal_elapsed().is_some() {
            return;
        }
        if self.resolve_empty_stomach() {
            return;
        }
        self.update_animals(dt, world);
        if self.retreat.is_some() {
            return;
        }
        if self.chapter == 10 && self.campaign.mainline_hold > 0. {
            self.stage_reunion(dt, world);
            self.campaign.mainline_hold = (self.campaign.mainline_hold - dt).max(0.);
        } else {
            self.update_pride(dt, world);
        }
        if self.campaign.mainline_hold > 0. && self.chapter != 10 {
            return;
        }
        self.separate_bodies(world);
        self.move_field_actors(dt, world);
        for (i, (pos, name)) in DISCOVERIES.iter().enumerate() {
            let near = if i == 1 {
                crate::world::distance_to_segment(self.player.pos, WATER, NACRE_FORD) < 10.
            } else {
                self.player.pos.dist(*pos) < 10.
            };
            if !self.discoveries[i] && access.contains(*pos) && near {
                self.discoveries[i] = true;
                self.notice(*name);
                self.gain_xp(13);
                self.emit(Event::Discover, *pos);
            }
        }
        self.track_story(dt, world);
        self.track_final_hunt(dt, world);
        self.advance_story();
        self.update_achievements();
        if return_staging {
            self.player.stamina = 0.;
        }
    }
    fn update_rare_wildlife(&mut self, dt: f32, world: &World) {
        if self.final_hunt_active() || self.chapter == 11 {
            return;
        }
        self.rare_wildlife_timer += dt;
        if self.rare_wildlife_timer < 120. {
            return;
        }
        self.rare_wildlife_timer = 0.;
        let mut rng = Rng(self.rng);
        let roll = rng.float();
        let species = if roll < 0.08 {
            Some(Species::Elephant)
        } else if roll < 0.20 {
            Some(Species::Giraffe)
        } else {
            None
        };
        if let Some(species) = species {
            let id = if species == Species::Giraffe { 80 } else { 81 };
            // One saved slot per species; a kill stays scarce and is not
            // regenerated by the ordinary prey respawn loop.
            let slot = self.animals.iter().position(|a| a.id == id);
            if slot.is_none_or(|i| !self.animals[i].alive() && self.animals[i].respawn == 0.) {
                let access = self.access();
                for _ in 0..32 {
                    let pos = V2::new(
                        rng.range(-PLAY_X * 0.9, PLAY_X * 0.9),
                        rng.range(PLAY_Z_NEG * 0.85, PLAY_Z_POS * 0.9),
                    );
                    let yaw = rng.range(0., 6.28);
                    if pos.dist(self.player.pos) < 66.
                        || pos.dist(CAMP) < species.camp_clearance()
                        || self.chapter == 11 && region(pos) == 0
                        || [CAMP, WATER, CUB, BOSS, SPRING, HERD_BEND, NARA]
                            .into_iter()
                            .chain(STONES)
                            .any(|p| pos.dist(p) < 20.)
                        || !access.contains(pos)
                        || access.constrain_body(pos, yaw, species.body()).dist(pos) > 0.01
                        || !world.body_clear(pos, yaw, species.body())
                    {
                        continue;
                    }
                    let animal = Animal::new(id, species, pos, yaw);
                    if let Some(i) = slot {
                        self.animals[i] = animal;
                    } else {
                        self.animals.push(animal);
                    }
                    self.save_due = true;
                    break;
                }
            }
        }
        self.rng = rng.0;
    }

    /// The ended dry season leaves a little more prey on the plains.
    fn settle_wet_season(&mut self, world: &World) {
        if !self.wet_season() {
            return;
        }
        // Stable slots: each one enters once per save, then respawns like
        // ordinary prey.
        const RETURNING_PREY: [(u32, Species, V2, f32); 6] = [
            (90, Species::Gazelle, V2::new(-40., 18.), 0.4),
            (91, Species::Gazelle, V2::new(26., 52.), 2.1),
            (92, Species::Gazelle, V2::new(66., 42.), 4.2),
            (93, Species::Zebra, V2::new(-56., 44.), 1.3),
            (94, Species::Zebra, V2::new(40., -44.), 5.1),
            (95, Species::Buffalo, V2::new(2., -66.), 3.4),
        ];
        let access = self.access();
        for (id, species, pos, yaw) in RETURNING_PREY {
            if self.animals.len() >= 60 || self.animals.iter().any(|a| a.id == id) {
                continue;
            }
            let home = world.resolve_body(pos, yaw, species.body());
            let start = animal_entry(world, self.player.pos, home, yaw, species);
            if start.dist(self.player.pos) <= crate::continuity::VISIBLE_WILDLIFE_RADIUS
                || !access.body_clear(start, yaw, species.body())
            {
                continue;
            }
            let mut animal = Animal::new(id, species, start, yaw);
            animal.home = home;
            animal.arrival = (start.dist(home) > 0.1).then_some(home);
            self.animals.push(animal);
            self.save_due = true;
        }
    }

    pub(crate) fn update_animals(&mut self, dt: f32, world: &World) {
        self.ensure_spring_herd();
        self.release_spring_herd(world);
        self.stage_standoff_herd(world);
        let spring_herd_released = self.narrative.spring_herd_released;
        let king_facing_pride = self.chapter == 19 && self.campaign.steps & 1 == 0;
        let water_levels = self.water_levels();
        let spring_open = self.chapter >= 18 && self.player.pos.dist(SPRING) > 12.;
        world.begin_navigation_frame();
        self.sync_seasonal_prey(world);
        self.sync_final_prey(world);
        self.move_final_actors(dt, world);
        self.settle_wet_season(world);
        self.update_hunt_plan();
        let quiet_hunt = self.quiet_hunt_members();
        let player = self.player.pos;
        let protected = player.dist(CAMP) < 9.;
        let access = self.access();
        let final_hunt = self.final_hunt_active();
        let rescue_exit = self.pride.cub
            && (self.chapter == CUB_RESCUE_CHAPTER
                || self.chapter == CUB_RESCUE_CHAPTER + 1 && !self.campaign.flagged);
        let at_ravine =
            rescue_exit || (CUB_RESCUE_CHAPTER - 1..=CUB_RESCUE_CHAPTER).contains(&self.chapter);
        let left_ravine = at_ravine && player.dist(CUB) > CUB_CHASE_LIMIT;
        let story_crossing = self.on_story_crossing();
        let encounter_site = self.wild.encounter.as_ref().map(|e| e.pos);
        let raid_defender = self.raid_defender();
        // Every hostile animal can turn on the lionesses that fight beside you.
        let allies: Vec<(usize, V2, f32, f32)> = if self.pride.recruited
            && !self.solo_final_battle()
        {
            std::iter::once((0usize, self.pride.pos, self.pride.yaw, self.pride.health))
                .chain(
                    self.pride
                        .companions
                        .iter()
                        .enumerate()
                        .filter(|(i, _)| self.hunter_available(i + 1))
                        .map(|(i, c)| (i + 1, c.pos, c.yaw, c.health)),
                )
                .filter(|(member, _, _, health)| *health > 10. && !self.hunter_recovering(*member))
                .collect()
        } else {
            Vec::new()
        };
        let difficulty = self.difficulty;
        self.sync_thorn_reinforcements();
        let mut pack_turn = [false; 7];
        // 动物走到远处后离场，倒下的动物留到倒计时结束。
        self.animals.retain(|a| {
            (a.id == crate::final_hunt::FINAL_GAZELLE
                || CUB_PURSUERS.contains(&a.id) && a.final_departure
                || !a.departure_finished(player))
                && (!(100..200).contains(&a.id)
                    || a.alive()
                    || a.corpse > 0.
                    || a.id == AMBUSH_ID && matches!(self.chapter, 4 | 18)
                    || crate::campaign::FORD_GUARDS.contains(&a.id) && self.chapter == 14
                    || a.id == HERD_ID && self.chapter == 11)
        });
        for a in &self.animals {
            // A packmate waits through the full pounce, including the landing,
            // so the player can finish an evasive jump before the next bite.
            let pack = match a.id {
                200..=229 => Some(((a.id - 200) / 10) as usize),
                150 | 151 | 154 | 155 => Some(3),
                300..=309 => Some(4),
                120..=122 | 160..=162 => Some(5),
                170..=172 => Some(6),
                _ => None,
            };
            if pack.is_some()
                && a.alive()
                && (a.windup > 0. || a.charge > 0. || a.strike_path.is_some())
            {
                pack_turn[pack.unwrap()] = true;
            }
        }
        let mut attacks = Vec::new();
        let mut warning = false;
        for a in &mut self.animals {
            let opening_gazelle = self.chapter == 0 && a.id == 0 && a.species == Species::Gazelle;
            if self.chapter == 20
                && final_hunt
                && (a.id == crate::final_hunt::FINAL_GAZELLE || a.id == 40)
            {
                continue;
            }
            if a.pos.dist(player) > 18. && a.alert == 0. {
                a.reset_opportunities();
            }
            if (200..210).contains(&a.id) && self.campaign.pact == WaterPact::Shared {
                a.alert = 0.;
                a.windup = 0.;
                a.charge = 0.;
                a.strike_path = None;
                if a.arrival.is_none() && a.departure.is_none() {
                    a.speed = 0.;
                    continue;
                }
            }
            let human = player;
            let ally_target = ((a.species.dangerous() && a.alert > 0.
                || a.id < 100 && a.species.food() > 0)
                && !((king_facing_pride || self.chapter == 16)
                    && crate::drinking::SPRING_GAZELLES.contains(&a.id))
                && !(300..310).contains(&a.id))
            .then(|| {
                allies
                    .iter()
                    .copied()
                    .filter(|(member, _, _, _)| {
                        !quiet_hunt
                            .is_some_and(|(target, members)| target == a.id && members[*member])
                    })
                    .min_by(|x, y| x.1.dist(a.pos).total_cmp(&y.1.dist(a.pos)))
                    .filter(|(_, pos, _, _)| {
                        pos.dist(a.pos) < 16. && pos.dist(a.pos) + 1. < human.dist(a.pos)
                    })
            })
            .flatten();
            let defender = ally_target
                .map(|(member, pos, yaw, _)| (member, pos, yaw))
                .or_else(|| {
                    raid_defender.filter(|_| a.species.predator() && a.pos.dist(CAMP) < 22.)
                });
            let (player, target_yaw, protected) = defender
                .map(|(_, pos, yaw)| (pos, yaw, false))
                .unwrap_or((player, self.player.yaw, protected));
            let target_player = defender.map(|_| Player {
                pos: player,
                yaw: target_yaw,
                hunger: 100.,
                ..Player::default()
            });
            let target_player = target_player.as_ref().unwrap_or(&self.player);
            if !access.contains(a.home) {
                continue;
            }
            if a.leave_camp(dt, world, access) {
                continue;
            }
            if a.alive() && (a.departure.is_some() || a.arrival.is_some()) {
                a.stop_drinking();
                let destination = a.arrival.or(a.departure).unwrap_or(HERD_BEND);
                let spring_flight = self.chapter == 19
                    && self.campaign.spring_standoff_clock > 0.
                    && crate::drinking::SPRING_GAZELLES.contains(&a.id)
                    && a.alert > 0.;
                let staged_walk = a.id == 40 && (18..=BOSS_CHAPTER).contains(&self.chapter)
                    || final_hunt && !a.species.predator()
                    || a.final_departure
                    || self.chapter == 19 && matches!(a.id, 150 | 151)
                    || spring_flight;
                if !staged_walk
                    && let Some(pos) = crate::continuity::unseen_relocation(
                        world,
                        human,
                        a.pos,
                        destination,
                        a.yaw,
                        a.species.body(),
                    )
                {
                    a.pos = pos;
                    if a.arrival.is_some() {
                        a.arrival = None;
                    }
                    a.speed = 0.;
                    continue;
                }
                let walking = true;
                if a.pos.dist(destination) > if a.story_returning { 0.05 } else { 0.6 }
                    && walking
                    && (a.arrival.is_some()
                        || a.story_fleeing
                        || a.story_returning
                        || a.pos.dist(player) < 66.)
                {
                    let before = a.pos;
                    let facing = a.yaw;
                    let travel = dt
                        * if a.id == 40 && staged_walk && self.chapter < BOSS_CHAPTER {
                            3.2
                        } else if a.final_departure
                            || a.story_fleeing
                            || a.story_returning
                            || spring_flight
                        {
                            a.species.speed()
                        } else if a.species == Species::Zebra {
                            3.
                        } else {
                            5.4
                        };
                    let species = a.species;
                    (a.pos, a.yaw) = world.navigate(
                        access,
                        &mut a.navigation,
                        a.pos,
                        a.yaw,
                        destination,
                        travel,
                        a.species.body(),
                        dt,
                        |p| species.camp_step(before, p),
                    );
                    if (a.story_returning || staged_walk) && a.pos.dist(before) > travel + 0.01 {
                        let to = before + (a.pos - before).unit() * travel;
                        (a.pos, a.yaw) =
                            access.move_body(world, before, facing, to, facing, a.species.body());
                        if a.pos.dist(before) > travel + 0.01 {
                            (a.pos, a.yaw) = (before, facing);
                        }
                    }
                    a.speed = a.pos.dist(before) / dt;
                    a.species.stride_phase(&mut a.phase, a.speed, dt);
                } else {
                    a.speed = 0.;
                }
                if a.arrival.is_some_and(|to| a.pos.dist(to) < 0.6) {
                    a.arrival = None;
                    if spring_flight {
                        a.alert = 0.;
                    }
                    a.navigation = Navigation::default();
                }
                continue;
            }
            a.stagger_resist = (a.stagger_resist - dt).max(0.);
            if a.species == Species::Rival {
                let next = rival_rage(a.health_fraction(), difficulty);
                if next == 2 && a.rage < 2 {
                    // The last stand starts with one chained bite.
                    a.combo = 1;
                }
                a.rage = next;
            }
            if !a.alive() {
                a.stop_drinking();
                if a.id == crate::mainline::SENA_MEAL_ID
                    && (self.chapter < 3 || self.chapter == 3 && self.campaign.steps & 4 == 0)
                {
                    continue;
                }
                let pending_hunt = (matches!(self.chapter, 4 | 18) && a.id == AMBUSH_ID
                    || self.chapter == 16 && crate::drinking::SPRING_GAZELLES.contains(&a.id))
                    && self.campaign.steps & 8 == 0
                    && a.food > 0;
                if a.id == crate::west_threat::INTRUDER_KILL_ID && matches!(self.chapter, 12 | 13) {
                    a.corpse = a.corpse.max(180.);
                } else if pending_hunt {
                    a.corpse = a.corpse.max(1.);
                } else {
                    a.corpse = (a.corpse - dt).max(0.);
                }
                a.respawn = (a.respawn - dt).max(0.);
                if a.respawn == 0.
                    && a.corpse == 0.
                    && (a.id < 100
                        || a.id == AMBUSH_ID && matches!(self.chapter, 4 | 18)
                        || a.id == HERD_ID && self.chapter == 11)
                    && a.species != Species::Rival
                    && !(matches!(a.id, 4 | 5) && self.chapter == 7)
                    && !a.species.large()
                    && !(final_hunt && !a.species.predator())
                    && !(a.final_departure && !a.species.predator())
                    && !(self.chapter == 11 && !a.species.predator() && region(a.home) == 0)
                {
                    // A visible empty slot receives a newcomer from beyond
                    // the draw distance, never a live replacement at home.
                    let start = animal_entry(world, player, a.home, a.phase, a.species);
                    if start.dist(player) <= crate::continuity::VISIBLE_WILDLIFE_RADIUS {
                        continue;
                    }
                    let home = a.home;
                    *a = Animal::new(a.id, a.species, start, a.phase);
                    a.home = home;
                    a.arrival = (start.dist(home) > 0.1).then_some(home);
                    if opening_gazelle {
                        a.health = 26.;
                    }
                }
                continue;
            }
            if a.species == Species::Rival && (self.chapter < BOSS_CHAPTER || self.boss_dead) {
                a.speed = 0.;
                if self.chapter == 19 && (self.campaign.steps & 1 == 0) {
                    a.yaw = angle_lerp(a.yaw, (SPRING_BANK - a.pos).angle(), (dt * 4.).min(1.));
                }
                continue;
            }
            let distance = a.pos.dist(player);
            let ambush = a.id == AMBUSH_ID && matches!(self.chapter, 4 | 18);
            if ambush {
                if a.pos.dist(a.home) > AMBUSH_ESCAPE_RADIUS
                    || human.dist(a.home) > AMBUSH_LEAVE_RADIUS
                {
                    a.ambush_returning = true;
                } else if a.pos.dist(a.home) < 2. {
                    a.ambush_returning = false;
                }
            }
            // Chapter two holds the hyena back until the player has practised
            // one dodge; the lesson comes before the real fight.
            let dodge_lesson = self.chapter == 1 && a.id == 105 && self.campaign.steps & 2 == 0;
            // Chapter six's wounded scout holds still for the roar lesson.
            let roar_lesson = self.chapter == 5 && a.id == 152;
            let roaming_hyena = a.species == Species::Hyena
                && ((6..40).contains(&a.id) || self.chapter == 1 && a.id == 105);
            let blocking_crossing = story_crossing
                && (roaming_hyena
                    || defender.is_none() && (300..310).contains(&a.id)
                    || (200..210).contains(&a.id));
            if blocking_crossing {
                a.alert = 0.;
                a.windup = 0.;
                a.charge = 0.;
                a.strike_path = None;
            }
            if distance > 45.
                && !ambush
                && !allies.iter().any(|(_, pos, _, _)| pos.dist(a.pos) < 45.)
            {
                a.speed = 0.;
                continue;
            }
            if a.stun > 0. {
                a.stop_drinking();
                a.stun = (a.stun - dt).max(0.);
                a.cooldown = (a.cooldown - dt).max(0.);
                let before = a.pos;
                let next = access
                    .move_body(
                        world,
                        a.pos,
                        a.yaw,
                        a.pos + a.knock * dt,
                        a.yaw,
                        a.species.body(),
                    )
                    .0;
                a.pos = a.species.camp_position(before, next);
                a.knock = a.knock * (1. - dt * 5.5);
                a.speed = 0.;
                a.phase += dt * 5.;
                continue;
            }
            a.knock = V2::default();
            a.cooldown = (a.cooldown - dt).max(0.);
            a.alert = (a.alert - dt).max(0.);
            let detection = if defender.is_some() {
                38.
            } else if self.player.stalking && !a.species.predator() {
                a.stalk_detection_for(human, self.player.skills[1], opening_gazelle)
            } else if self.player.stalking {
                3.1 - self.player.skills[1] as f32 * 0.25
            } else if self.player.speed > 6. {
                18.
            } else if king_facing_pride
                && crate::drinking::SPRING_GAZELLES.contains(&a.id)
                && self.player.speed < 0.3
                && self.player.pos.dist(SPRING_BANK) < 6.
            {
                6.
            } else {
                11.
            };
            let cub_guard = at_ravine && CUB_PURSUERS.contains(&a.id);
            let leaving_cub = rescue_exit && a.health == Species::Hyena.health() && distance > 3.4;
            let back_to_cub = cub_guard
                && (self.chapter == CUB_RESCUE_CHAPTER && self.pride.cub
                    || left_ravine
                    || leaving_cub
                    || a.pos.dist(CUB) > CUB_CHASE_LIMIT);
            let back_to_patrol = roaming_hyena
                && (a.pos.dist(a.home) > HYENA_PATROL_RADIUS
                    || player.dist(a.home) > HYENA_PATROL_ESCAPE);
            let back_to_site = crate::wild::encounter_guard_returning(a, player, encounter_site);
            let back_to_ridge =
                a.species == Species::Rival && player.dist(a.home) > RIVAL_ESCAPE_LIMIT;
            let back_to_large =
                a.species.large() && (a.pos.dist(a.home) > 16. || player.dist(a.home) > 23.);
            if back_to_cub
                || back_to_patrol
                || back_to_site
                || back_to_ridge
                || back_to_large
                || ambush && a.ambush_returning
                || dodge_lesson
                || roar_lesson
            {
                a.alert = 0.;
            }
            let returning = blocking_crossing
                || a.species == Species::Nomad
                    && (a.pos.dist(a.home) > 23. || player.dist(a.home) > 30.)
                || back_to_cub
                || back_to_patrol
                || back_to_site
                || back_to_ridge
                || back_to_large
                || ambush && a.ambush_returning
                || dodge_lesson
                || roar_lesson;
            let stalking_prey = defender.is_none() && self.player.stalking && !a.species.predator();
            if distance < detection
                && !protected
                && !returning
                && (!a.species.large() || stalking_prey)
                && (!stalking_prey || world.melee_clear(human, a.pos))
            {
                a.alert = 6.;
            }
            if a.species.large() && a.health < a.species.health() && !returning {
                a.alert = 6.;
            }
            let ordinary_drinker = a.id < 100
                && !opening_gazelle
                && matches!(
                    a.species,
                    Species::Gazelle | Species::Zebra | Species::Warthog | Species::Buffalo
                )
                && !a.story_fleeing
                && !a.story_returning;
            if ordinary_drinker && a.alert == 0. && !returning {
                a.respect_spring_bank(
                    spring_open
                        || spring_herd_released && crate::drinking::SPRING_GAZELLES.contains(&a.id),
                );
                if a.update_drinking(dt, world, access, water_levels) {
                    if king_facing_pride
                        && self.campaign.spring_standoff_clock == 0.
                        && crate::drinking::SPRING_GAZELLES.contains(&a.id)
                        && a.drinking.phase == crate::drinking::DrinkPhase::Drinking
                    {
                        a.drinking.elapsed = a.drinking.elapsed.min(2.5);
                    }
                    continue;
                }
            } else {
                a.stop_drinking();
            }
            if a.charge > 0. {
                let start = a.pos;
                a.charge = (a.charge - dt).max(0.);
                a.speed = CHARGE_SPEED;
                let next = access
                    .move_body(
                        world,
                        a.pos,
                        a.yaw,
                        a.pos + V2::from_angle(a.yaw) * a.speed * dt,
                        a.yaw,
                        a.species.body(),
                    )
                    .0;
                if next.dist(CAMP) > 9.
                    && a.species.camp_step(start, next)
                    && next.dist(a.home) <= RIVAL_CHASE_LIMIT
                {
                    a.pos = next;
                } else {
                    a.charge = 0.;
                }
                a.speed = start.dist(a.pos) / dt;
                a.species.stride_phase(&mut a.phase, a.speed, dt);
                let forward = V2::from_angle(a.yaw);
                let nose = a.pos + forward * CHARGE_NOSE;
                let ally_hit = allies.iter().copied().find(|(_, pose, yaw, _)| {
                    charge_touches(a.pos, nose, forward, *pose, *yaw, world)
                });
                if !protected
                    && !a.charge_hit
                    && charge_touches(a.pos, nose, forward, human, self.player.yaw, world)
                {
                    attacks.push((None, a.species.damage(), forward * -1.));
                    a.charge_hit = true;
                } else if !protected && !a.charge_hit && ally_hit.is_some() {
                    attacks.push((Some(ally_hit.unwrap().0), a.species.damage(), forward * -1.));
                    a.charge_hit = true;
                }
                if a.charge == 0. {
                    a.cooldown = 1.75;
                }
                continue;
            }
            if a.windup > 0. {
                a.windup = (a.windup - dt).max(0.);
                a.speed = 0.;
                if a.windup <= BITE_CONTACT && !(a.species == Species::Rival && a.rush) {
                    let t = BITE_CYCLE - BITE_CONTACT + a.windup;
                    let (origin, _) = *a.strike_path.get_or_insert((a.pos, a.pos));
                    let reach = a.melee_travel();
                    let to = origin + V2::from_angle(a.yaw) * (bite_arc(t).0 * reach);
                    let body = a.species.body();
                    let delta = to - a.pos;
                    let from = a.pos;
                    let steps = (delta.len() / 0.12).ceil().max(1.) as u32;
                    for i in 1..=steps {
                        let next = access
                            .move_body(
                                world,
                                a.pos,
                                a.yaw,
                                from + delta * (i as f32 / steps as f32),
                                a.yaw,
                                body,
                            )
                            .0;
                        if next.dist(CAMP) <= 9.
                            || !a.species.camp_step(a.pos, next)
                            || body_contact((next, a.yaw, body), (player, target_yaw, Body::LION)).1
                                > 0.
                        {
                            break;
                        }
                        a.pos = next;
                    }
                    a.strike_path = Some((origin, a.pos));
                }
                if a.windup == 0. {
                    if a.species == Species::Rival && a.rush && !protected {
                        a.charge = CHARGE_TIME;
                        a.charge_hit = false;
                    } else if !protected && a.melee_at(a.pos).threatens(target_player, world) {
                        let origin = a.strike_path.map_or(a.pos, |(origin, _)| origin);
                        attacks.push((
                            defender.map(|(member, _, _)| member),
                            a.species.damage(),
                            origin - player,
                        ));
                    }
                    a.cooldown = a.recovery();
                    if a.species == Species::Rival && a.rage >= 2 && a.combo > 0 && !a.rush {
                        // A desperate king bites again before the opening closes.
                        a.combo -= 1;
                        a.windup = RIVAL_DESPERATE_WINDUP;
                        a.strike_path = None;
                        a.cooldown = 0.;
                    }
                }
                continue;
            }
            if let Some((origin, impact)) = a.strike_path {
                let elapsed = a.recovery() - a.cooldown;
                let fraction = bite_arc(a.strike_timer()).0;
                let to = origin + (impact - origin) * fraction;
                let next = access
                    .move_body(world, a.pos, a.yaw, to, a.yaw, a.species.body())
                    .0;
                a.pos = a.species.camp_position(a.pos, next);
                a.speed = 0.;
                let settled = if (200..230).contains(&a.id)
                    || crate::campaign::FORD_GUARDS.contains(&a.id)
                    || THORN_GUARDS.contains(&a.id)
                {
                    PACK_SETTLE_SECONDS
                } else {
                    BITE_LANDED - BITE_CONTACT
                };
                if elapsed >= settled {
                    a.strike_path = None;
                }
                continue;
            }
            let aggressive =
                a.species.dangerous() && (a.species.predator() || a.health < a.species.health());
            let direction;
            let speed;
            if a.fright > 0. {
                a.fright = (a.fright - dt).max(0.);
                a.cooldown = a.cooldown.max(a.fright + 0.1);
                direction = V2::from_angle(a.fright_heading) * 9.;
                speed = a.species.speed();
            } else if a.alert > 0. && !protected && !returning {
                if aggressive {
                    let attack_range = if a.species == Species::Rival {
                        11.
                    } else if a.species.large() {
                        5.5
                    } else if a.species == Species::Nomad {
                        4.9
                    } else {
                        4.5
                    };
                    let pack = match a.id {
                        200..=229 => Some(((a.id - 200) / 10) as usize),
                        150 | 151 | 154 | 155 => Some(3),
                        300..=309 => Some(4),
                        120..=122 | 160..=162 => Some(5),
                        170..=172 => Some(6),
                        _ => None,
                    };
                    if distance < attack_range
                        && a.cooldown == 0.
                        && pack.is_none_or(|i| !pack_turn[i])
                        && world.melee_clear(a.pos, player)
                    {
                        if let Some(i) = pack {
                            pack_turn[i] = true;
                        }
                        a.windup = if a.species == Species::Rival {
                            let rage = a.rage as f32;
                            a.rush = distance >= 5.1 - rage * 0.9;
                            if a.rush {
                                0.95 - rage * 0.06
                            } else {
                                0.58 - rage * 0.04
                            }
                        } else if a.species.large() {
                            0.9
                        } else if a.species == Species::Nomad {
                            0.56
                        } else {
                            0.7
                        };
                        warning |= defender.is_none();
                        let before = a.pos;
                        (a.pos, a.yaw) = access.move_body(
                            world,
                            a.pos,
                            a.yaw,
                            a.pos,
                            (player - a.pos).angle(),
                            a.species.body(),
                        );
                        a.pos = a.species.camp_position(before, a.pos);
                        a.speed = 0.;
                        continue;
                    }
                    let delta = player - a.pos;
                    direction = if a.species == Species::Nomad && distance > 4. && a.id % 3 != 0 {
                        delta
                            + V2::from_angle(
                                delta.angle() + if a.id % 2 == 0 { 1.57 } else { -1.57 },
                            ) * distance.min(6.)
                    } else {
                        delta
                    };
                    speed = if a.cooldown > 0.6 {
                        0.9
                    } else {
                        a.species.speed()
                    };
                } else {
                    direction = a.pos - player;
                    speed = a.species.speed()
                        * if opening_gazelle || a.id == AMBUSH_ID && a.sena_hit {
                            0.50
                        } else {
                            1.
                        };
                }
            } else {
                let wander = V2::new(
                    (self.motion_phase * 0.085 + a.id as f32 * 1.7).sin() * 6.,
                    (self.motion_phase * 0.07 + a.id as f32).cos() * 6.,
                );
                direction = a.home
                    + if blocking_crossing
                        || back_to_patrol
                        || back_to_site
                        || back_to_large
                        || dodge_lesson
                        || roar_lesson
                        || a.species == Species::Rival
                    {
                        V2::default()
                    } else if cub_guard {
                        wander * 0.27
                    } else if a.id == AMBUSH_ID {
                        V2::default()
                    } else if opening_gazelle {
                        wander * 0.24
                    } else {
                        wander
                    }
                    - a.pos;
                speed = if returning && direction.len() > 1. {
                    4.
                } else {
                    // A moving grazing target needs continuous arrival speed;
                    // a binary stop makes animals restart their stride every few frames.
                    ((direction.len() - 0.8) * 2.).clamp(0., 0.85)
                };
            }
            let body = a.species.body();
            let before = a.pos;
            let species = a.species;
            let home = a.home;
            let legal_step = |p: V2| {
                p.dist(CAMP) > 7.
                    && species.camp_step(before, p)
                    && (species != Species::Rival
                        || p.dist(home) <= RIVAL_CHASE_LIMIT
                        || p.dist(home) < before.dist(home))
                    && (!ambush
                        || p.dist(home) <= AMBUSH_HUNT_RADIUS
                        || p.dist(home) < before.dist(home))
            };
            let (next, yaw) = world.navigate(
                access,
                &mut a.navigation,
                a.pos,
                a.yaw,
                species.camp_target(a.pos + direction),
                speed * dt,
                body,
                dt,
                legal_step,
            );
            a.pos = next;
            a.yaw = yaw;
            a.speed = a.pos.dist(before) / dt;
            a.species.stride_phase(&mut a.phase, a.speed, dt);
        }
        if warning {
            self.events.push(Event::Threat);
        }
        for (defender, damage, toward_attacker) in attacks {
            if let Some(member) = defender {
                let health = if member == 0 {
                    &mut self.pride.health
                } else {
                    &mut self.pride.companions[member - 1].health
                };
                *health = (*health - damage).max(0.);
                self.save_due = true;
            } else {
                self.hurt_player_from(damage, toward_attacker);
            }
        }
    }
    pub(crate) fn update_pride(&mut self, dt: f32, world: &World) {
        self.heal_waiting_hunters(dt, world);
        if matches!(self.chapter, 22 | 23) || self.chapter == 21 && self.boss_dead {
            self.stage_return_hunters(dt, world);
            return;
        }
        if self.chapter == 17 || self.solo_final_battle() {
            self.stage_pride_at_camp(dt, world);
            return;
        }
        if matches!(self.chapter, 20 | 21 | 22) {
            self.pride.health = self.pride.health.max(10.5);
            for c in &mut self.pride.companions {
                c.health = c.health.max(10.5);
            }
        }
        if self.gathering_at_ridge() {
            self.stage_ridge_party(dt, world);
            return;
        }
        self.update_hunt_plan();
        self.update_companions(dt, world);
        if self.update_worker(0, dt, world) {
            return;
        }
        if let Some(site) = self.water_actor_site(crate::narrative::FieldRole::Sena) {
            let before = self.pride.pos;
            let body = Body::LION.scaled(0.86);
            let center = if self.chapter == 2 { WATER } else { SPRING };
            let access = self.access();
            (self.pride.pos, self.pride.yaw) = world.navigate(
                access,
                &mut self.pride.navigation,
                before,
                self.pride.yaw,
                site,
                (dt * 4.2).min(before.dist(site)),
                body,
                dt,
                |_| true,
            );
            if self.pride.pos.dist(site) < 0.2 {
                let pos = self.pride.pos;
                let yaw = self.pride.yaw;
                self.pride.yaw = access
                    .move_body(
                        world,
                        pos,
                        yaw,
                        pos,
                        angle_lerp(yaw, (center - pos).angle(), (dt * 8.).min(1.)),
                        body,
                    )
                    .1;
            }
            self.pride.speed = self.pride.pos.dist(before) / dt;
            self.pride.stride_phase += self.pride.speed * dt * 2.;
            return;
        }
        self.pride.cooldown = (self.pride.cooldown - dt).max(0.);
        let duty = self.active_duty(0);
        let access = self.access();
        let cover_cub = self.sneaking_to_cub();
        let first_hunt = matches!(self.chapter, 4 | 18);
        if first_hunt {
            // Wounds must not strand the story hunt short of the ambush point.
            self.pride.health = self.pride.health.max(10.5);
        }
        let clearing_water = self.water_scene_active();
        let ambush = self.ambush_zebra().filter(|(_, a)| a.alive());
        let with_player = self.final_hunt_active()
            || self.chapter == 20
            || clearing_water
            || self.pride.health > 10. && (self.mission_hunt(0) || duty == Duty::Hunt);
        let coordinated = self.hunt_route(0, self.pride.pos);
        let target = if matches!(self.chapter, 22 | 23)
            || self.chapter == 10 && !self.campaign.sisters_joined
            || cover_cub
            || clearing_water
            || self.spring_escort()
        {
            None
        } else if let Some((i, _, strike)) = coordinated {
            strike.then_some(i)
        } else if first_hunt && with_player {
            ambush
                .filter(|(_, a)| {
                    (a.alert > 0. || self.chapter == 4 && self.campaign.steps & 4 != 0)
                        && a.pos.dist(self.player.pos) < 20.
                })
                .map(|(i, _)| i)
        } else if duty == Duty::Guard && !self.mission_hunt(0) {
            self.raid_target(self.pride.pos)
        } else if !with_player {
            None
        } else {
            self.animals
                .iter()
                .enumerate()
                .filter(|(_, a)| {
                    a.active()
                        && a.alert > 0.
                        && access.contains(a.home)
                        && access.contains(a.pos)
                        && a.pos.dist(self.player.pos) < 13.
                        && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                })
                .min_by(|(_, a), (_, b)| {
                    a.pos
                        .dist(self.pride.pos)
                        .total_cmp(&b.pos.dist(self.pride.pos))
                })
                .map(|(i, _)| i)
        };
        // A fight outranks a story gathering: a lioness beside her prey cannot
        // walk off to stand at a scene site mid-hunt.
        let follow = match target {
            _ if self.chapter == 3 && !self.pride.recruited => LOOKOUT,
            _ if clearing_water => crate::narrative::WATER_OUTLET + V2::new(-1.8, 1.3),
            _ if coordinated.is_some() => coordinated.unwrap().1,
            Some(i) => self.animals[i].pos,
            None if ambush.is_some_and(|(_, a)| a.alert == 0.)
                && self.pride.health > 10.
                && ambush.is_some_and(|(_, a)| self.player.pos.dist(a.home) < 27.) =>
            {
                let home = ambush.unwrap().1.home;
                let sweep = home + (AMBUSH_SWEEP - AMBUSH_ZEBRA);
                let flank = home + (AMBUSH_FLANK - AMBUSH_ZEBRA);
                if self.pride.pos.z < home.z + 1. && self.pride.pos.x > sweep.x + 1.8 {
                    sweep
                } else {
                    flank
                }
            }
            None if with_player => {
                let space = if self
                    .animals
                    .iter()
                    .any(|a| !a.alive() && a.food > 0 && a.pos.dist(self.player.pos) < 6.)
                {
                    5.
                } else {
                    3.
                };
                self.player.pos + V2::from_angle(self.player.yaw + 2.3) * space
            }
            None => self
                .field_destination(crate::narrative::FieldRole::Sena)
                .or_else(|| self.duty_destination(0))
                .unwrap_or(match duty {
                    Duty::Guard => CAMP + V2::new(-3., -8.),
                    _ => CAMP + V2::new(-3., 2.),
                }),
        };
        let delta = follow - self.pride.pos;
        let pursuit = first_hunt && target.is_some();
        // Keep the bodies apart while Sena pins the zebra instead of
        // letting her sprint push it out of reach of the player.
        let stop = if coordinated.is_some() {
            0.5
        } else if pursuit {
            3.2
        } else {
            1.4
        };
        let before = self.pride.pos;
        if delta.len() > stop {
            let speed = if coordinated.is_some_and(|(_, _, strike)| !strike) {
                2.8
            } else if coordinated.is_some() && self.hunt_called(0) {
                8.1
            } else if cover_cub {
                if delta.len() > 8. { 4.2 } else { 2.1 }
            } else if pursuit {
                8.1
            } else if delta.len() > 8. {
                7.5
            } else {
                4.2
            };
            (self.pride.pos, self.pride.yaw) = world.navigate(
                access,
                &mut self.pride.navigation,
                self.pride.pos,
                self.pride.yaw,
                follow,
                (dt * speed).min(delta.len() - stop),
                Body::LION.scaled(0.86),
                dt,
                |_| true,
            );
        }
        self.pride.speed = self.pride.pos.dist(before) / dt;
        crate::gait::advance(
            &mut self.pride.stride_phase,
            "lioness",
            self.pride.speed,
            dt,
            0.86,
            cover_cub || coordinated.is_some_and(|(_, _, strike)| !strike),
        );
        if self.pride.pos.dist(CAMP) < 8.
            || duty == Duty::Guard
                && self.wild.encounter.is_none()
                && self.pride.pos.dist(CAMP + V2::new(0., -8.)) < 8.
        {
            self.pride.health =
                (self.pride.health + dt * 8.).min(120. + self.player.skills[2] as f32 * 12.);
        }
        if let Some(i) = target {
            let prey = &self.animals[i];
            if self.pride.pos.dist(prey.pos) < if first_hunt { 3.4 } else { 4.2 }
                && self.pride.cooldown == 0.
                && world.melee_clear(self.pride.pos, prey.pos)
            {
                let enemy = prey.species.dangerous();
                let intercept = first_hunt && !prey.sena_hit;
                let damage = if self.chapter == 4 {
                    // Sena can hold the zebra for the player but cannot finish it alone.
                    (prey.health - 1.).clamp(0., 17.)
                } else {
                    11. + self.player.skills[2] as f32 * 2.
                };
                if damage == 0. {
                    return;
                }
                self.pride.cooldown = SENA_STRIKE_INTERVAL;
                self.animals[i].sena_hit = true;
                self.hurt_animal_from(i, damage, self.pride.pos, true);
                if intercept {
                    self.animals[i].stun = 1.25;
                }
                if enemy && duty != Duty::Guard {
                    self.pride.health = (self.pride.health - 4.).max(0.);
                }
            }
        }
    }
    fn update_companions(&mut self, dt: f32, world: &World) {
        let access = self.access();
        for member in 1..4 {
            if self.update_worker(member, dt, world) {
                continue;
            }
            if self.chapter == 10 && !self.hunter_available(member) {
                continue;
            }
            let role = [
                crate::narrative::FieldRole::Nara,
                crate::narrative::FieldRole::Imani,
                crate::narrative::FieldRole::Kora,
            ][member - 1];
            if let Some(site) = self.water_actor_site(role) {
                let before = self.pride.companions[member - 1].pos;
                let c = &mut self.pride.companions[member - 1];
                let body = Body::LION.scaled(Companion::scale(member));
                (c.pos, c.yaw) = world.navigate(
                    access,
                    &mut c.navigation,
                    before,
                    c.yaw,
                    site,
                    (dt * 4.2).min(before.dist(site)),
                    body,
                    dt,
                    |_| true,
                );
                if c.pos.dist(site) < 0.2 {
                    let yaw = angle_lerp(c.yaw, (SPRING - c.pos).angle(), (dt * 8.).min(1.));
                    c.yaw = access.move_body(world, c.pos, c.yaw, c.pos, yaw, body).1;
                }
                c.speed = c.pos.dist(before) / dt;
                c.stride_phase += c.speed * dt * 2.;
                continue;
            }
            if member == 1 && self.story_guide().is_some() {
                continue;
            }
            let staging = self.field_destination(role);
            let duty = self.active_duty(member);
            let mut companion = self.pride.companions[member - 1].clone();
            companion.cooldown = (companion.cooldown - dt).max(0.);
            let hunting =
                (duty == Duty::Hunt || self.mission_hunt(member)) && companion.health > 10.;
            let coordinated = self.hunt_route(member, companion.pos);
            let target = if matches!(self.chapter, 22 | 23)
                || self.chapter == 10 && !self.campaign.sisters_joined
                || self.spring_escort()
            {
                None
            } else if duty == Duty::Guard && !self.mission_hunt(member) {
                self.raid_target(companion.pos)
            } else if let Some((i, _, strike)) = coordinated {
                strike.then_some(i)
            } else {
                hunting
                    .then(|| {
                        self.animals
                            .iter()
                            .enumerate()
                            .filter(|(_, a)| {
                                a.active()
                                    && a.alert > 0.
                                    && access.contains(a.home)
                                    && access.contains(a.pos)
                                    && a.pos.dist(self.player.pos) < 13.
                                    && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                            })
                            .min_by(|(_, a), (_, b)| {
                                a.pos
                                    .dist(companion.pos)
                                    .total_cmp(&b.pos.dist(companion.pos))
                            })
                            .map(|(i, _)| i)
                    })
                    .flatten()
                    .filter(|_| !self.sneaking_to_cub())
            };
            let home = CAMP + V2::new(-8. + (member - 1) as f32 * 7., -4.);
            // Duty first: a hunter chases prey or escorts the player, and only
            // an unassigned lioness walks to a story gathering.
            let follow = if self.final_hunt_active() || self.chapter == 20 {
                self.player.pos + V2::from_angle(self.player.yaw + 1.3 + member as f32) * 4.5
            } else if let Some((_, destination, _)) = coordinated {
                destination
            } else if let Some(i) = target {
                self.animals[i].pos
            } else if hunting {
                self.player.pos + V2::from_angle(self.player.yaw + 1.3 + member as f32) * 4.5
            } else if let Some(site) = staging {
                site
            } else if let Some(site) = self.duty_destination(member) {
                site
            } else {
                home
            };
            let delta = follow - companion.pos;
            let before = companion.pos;
            let body = Body::LION.scaled(Companion::scale(member));
            let stop = if coordinated.is_some() { 0.5 } else { 1.4 };
            if delta.len() > stop {
                let speed = if coordinated.is_some_and(|(_, _, strike)| !strike) {
                    2.8
                } else if coordinated.is_some() && self.hunt_called(member) {
                    8.1
                } else if self.sneaking_to_cub() {
                    2.1
                } else if delta.len() > 8. {
                    7.5
                } else {
                    4.2
                };
                (companion.pos, companion.yaw) = world.navigate(
                    access,
                    &mut companion.navigation,
                    companion.pos,
                    companion.yaw,
                    follow,
                    (dt * speed).min(delta.len() - stop),
                    body,
                    dt,
                    |_| true,
                );
            }
            companion.speed = companion.pos.dist(before) / dt;
            crate::gait::advance(
                &mut companion.stride_phase,
                "lioness",
                companion.speed,
                dt,
                Companion::scale(member),
                self.sneaking_to_cub() || coordinated.is_some_and(|(_, _, strike)| !strike),
            );
            if companion.pos.dist(home) < 2.
                || companion.pos.dist(CAMP) < 8.
                || duty == Duty::Guard
                    && self.wild.encounter.is_none()
                    && companion.pos.dist(CAMP + V2::new(0., -8.)) < 8.
            {
                companion.health =
                    (companion.health + dt * 8.).min(120. + self.player.skills[2] as f32 * 12.);
            }
            if let Some(i) = target {
                if companion.pos.dist(self.animals[i].pos) < 4.2
                    && companion.cooldown == 0.
                    && world.melee_clear(companion.pos, self.animals[i].pos)
                {
                    let enemy = self.animals[i].species.dangerous();
                    companion.cooldown = SENA_STRIKE_INTERVAL;
                    self.animals[i].sena_hit = true;
                    let damage = if self.chapter == 4 {
                        (self.animals[i].health - 1.).clamp(0., 17.)
                    } else {
                        11. + self.player.skills[2] as f32 * 2.
                    };
                    self.hurt_animal_from(i, damage, companion.pos, true);
                    if enemy && duty != Duty::Guard {
                        companion.health = (companion.health - 4.).max(0.);
                    }
                }
            }
            self.pride.companions[member - 1] = companion;
        }
    }
    fn separate_bodies(&mut self, world: &World) {
        let access = self.access();
        let player_origin = self.player.pos;
        let origins: Vec<_> = self.animals.iter().map(|a| a.pos).collect();
        let sena_origin = self.pride.pos;
        let companion_origins = self.pride.companions.clone().map(|c| c.pos);
        let companions_present: [bool; 3] = std::array::from_fn(|i| {
            self.hunter_available(i + 1)
                && (!self.hunter_on_mission(i + 1) || self.mission_hunt(i + 1))
                && (self.mission_hunt(i + 1)
                    || matches!(self.duty(i + 1), Duty::Hunt | Duty::Guard | Duty::Forage))
        });
        let boss_active = self.chapter >= BOSS_CHAPTER && !self.boss_dead;
        let present = |a: &Animal| {
            a.alive() && access.contains(a.home) && (boss_active || a.species != Species::Rival)
        };
        let push =
            |from, yaw, delta, body| access.separate_body(world, from, yaw, from + delta, body);
        let p = &mut self.player;
        for _ in 0..3 {
            for i in 0..self.animals.len() {
                if !present(&self.animals[i]) || self.animals[i].pos.dist(p.pos) > 38. {
                    continue;
                }
                let a = &mut self.animals[i];
                let (direction, overlap) =
                    body_contact((a.pos, a.yaw, a.species.body()), (p.pos, p.yaw, Body::LION));
                if overlap > 0. && !p.ledge_jump {
                    a.pos = push(a.pos, a.yaw, direction * (overlap + 0.01), a.species.body());
                    let (direction, remaining) =
                        body_contact((p.pos, p.yaw, Body::LION), (a.pos, a.yaw, a.species.body()));
                    if remaining > 0. {
                        p.pos = push(p.pos, p.yaw, direction * (remaining + 0.01), Body::LION);
                    }
                }
                let (left, right) = self.animals.split_at_mut(i + 1);
                let a = &mut left[i];
                for b in right.iter_mut() {
                    if !present(b) || b.pos.dist(a.pos) >= 7. {
                        continue;
                    }
                    let (dir, overlap) = body_contact(
                        (a.pos, a.yaw, a.species.body()),
                        (b.pos, b.yaw, b.species.body()),
                    );
                    if overlap > 0. {
                        let shift = dir * (overlap * 0.5 + 0.005);
                        let start = a.pos;
                        a.pos = push(start, a.yaw, shift, a.species.body());
                        let resolved = (a.pos - start).dot(dir).max(0.);
                        b.pos = push(
                            b.pos,
                            b.yaw,
                            dir * -(overlap + 0.01 - resolved).max(0.),
                            b.species.body(),
                        );
                    }
                }
            }
            let pride = &mut self.pride;
            let companion = Body::LION.scaled(0.86);
            let (dir, overlap) = body_contact(
                (pride.pos, pride.yaw, companion),
                (p.pos, p.yaw, Body::LION),
            );
            if overlap > 0. && !p.ledge_jump {
                pride.pos = push(pride.pos, pride.yaw, dir * (overlap + 0.02), companion);
                let (dir, remaining) = body_contact(
                    (p.pos, p.yaw, Body::LION),
                    (pride.pos, pride.yaw, companion),
                );
                if remaining > 0. {
                    p.pos = push(p.pos, p.yaw, dir * (remaining + 0.01), Body::LION);
                }
            }
            for animal in self
                .animals
                .iter_mut()
                .filter(|a| present(a) && a.pos.dist(pride.pos) < 7.)
            {
                let (dir, overlap) = body_contact(
                    (animal.pos, animal.yaw, animal.species.body()),
                    (pride.pos, pride.yaw, companion),
                );
                if overlap > 0. {
                    animal.pos = push(
                        animal.pos,
                        animal.yaw,
                        dir * (overlap + 0.01),
                        animal.species.body(),
                    );
                }
            }
            for i in 0..3 {
                if !companions_present[i] {
                    continue;
                }
                let c = &mut pride.companions[i];
                let body = Body::LION.scaled(Companion::scale(i + 1));
                let (dir, overlap) = body_contact((c.pos, c.yaw, body), (p.pos, p.yaw, Body::LION));
                if overlap > 0. && !p.ledge_jump {
                    c.pos = push(c.pos, c.yaw, dir * (overlap + 0.02), body);
                }
                let (dir, overlap) =
                    body_contact((c.pos, c.yaw, body), (pride.pos, pride.yaw, companion));
                if overlap > 0. {
                    c.pos = push(c.pos, c.yaw, dir * (overlap + 0.02), body);
                }
                for animal in self
                    .animals
                    .iter_mut()
                    .filter(|a| present(a) && a.pos.dist(c.pos) < 7.)
                {
                    let (dir, overlap) = body_contact(
                        (animal.pos, animal.yaw, animal.species.body()),
                        (c.pos, c.yaw, body),
                    );
                    if overlap > 0. {
                        animal.pos = push(
                            animal.pos,
                            animal.yaw,
                            dir * (overlap + 0.01),
                            animal.species.body(),
                        );
                    }
                }
            }
            for i in 0..3 {
                for j in i + 1..3 {
                    if !companions_present[i] || !companions_present[j] {
                        continue;
                    }
                    let (left, right) = pride.companions.split_at_mut(j);
                    let a = &mut left[i];
                    let b = &mut right[0];
                    let body = Body::LION.scaled(Companion::scale(i + 1));
                    let (dir, overlap) = body_contact(
                        (a.pos, a.yaw, body),
                        (b.pos, b.yaw, Body::LION.scaled(Companion::scale(j + 1))),
                    );
                    if overlap > 0. {
                        a.pos = push(a.pos, a.yaw, dir * (overlap + 0.02), body);
                    }
                }
            }
        }
        // Crowds may produce many contacts in one frame. Resolve their
        // aggregate displacement gradually, keeping the entire body safe.
        let settle = |from: V2, to: V2, yaw, body| {
            let to = from + (to - from).unit() * from.dist(to).min(0.12);
            access.move_body(world, from, yaw, to, yaw, body).0
        };
        if !self.player.ledge_jump {
            self.player.pos = settle(player_origin, self.player.pos, self.player.yaw, Body::LION);
        }
        for (a, from) in self.animals.iter_mut().zip(origins) {
            let next = settle(from, a.pos, a.yaw, a.species.body());
            a.pos = a.species.camp_position(from, next);
        }
        self.pride.pos = settle(
            sena_origin,
            self.pride.pos,
            self.pride.yaw,
            Body::LION.scaled(0.86),
        );
        for (i, c) in self.pride.companions.iter_mut().enumerate() {
            c.pos = settle(
                companion_origins[i],
                c.pos,
                c.yaw,
                Body::LION.scaled(Companion::scale(i + 1)),
            );
        }
    }
    fn tick_mainline_hold(&mut self, dt: f32, world: &World) {
        let return_staging = self.chapter == 21 && self.boss_dead;
        let sena_meal = self.sena_meal_elapsed().is_some();
        if self.chapter == 10 {
            self.stage_reunion(dt, world);
        } else if sena_meal {
            self.stage_sena_meal(dt, world);
        } else if return_staging {
            self.stage_return_hunters(dt, world);
            self.update_animals(dt, world);
        }
        if !sena_meal {
            self.player.speed = 0.;
            if self.chapter != 10 && !return_staging {
                self.pride.speed = 0.;
            }
        }
        self.pride.cooldown = 0.;
        for c in &mut self.pride.companions {
            c.cooldown = 0.;
            if self.chapter != 10 && !return_staging {
                c.speed = 0.;
            }
        }
        self.player.attack = (self.player.attack - dt).max(0.);
        self.player.bite_origin = None;
        self.campaign.mainline_hold = (self.campaign.mainline_hold - dt).max(0.);
        if self.campaign.mainline_hold == 0. {
            self.save_due |= sena_meal;
            self.advance_story();
        }
    }
    fn advance_story(&mut self) {
        if self.campaign.instinct_performance > 0. || self.campaign.mainline_hold > 0. {
            return;
        }
        if self.food_mission().is_some() {
            self.sync_story();
            return;
        }
        if self.chapter >= CHAPTERS.len() {
            return;
        }
        let (done, total) = self.progress();
        if done < total {
            return;
        }
        let xp = CHAPTERS[self.chapter].xp;
        self.chapter += 1;
        self.chapter_flash = 5.;
        self.gain_xp(xp);
        self.emit(Event::Quest, self.player.pos);
        if self.chapter == CHAPTERS.len() {
            self.restore_final_food();
            self.notice(Text(
                "Your pride has found its home. The wild is still yours.",
                "狮群终于拥有了家园。旷野仍等你探索。",
            ));
        }
        self.story_reward(self.chapter - 1);
        self.begin_food_mission();
        self.sync_story();
        if self.chapter < CHAPTERS.len() {
            self.notice(
                self.food_mission()
                    .map_or(CHAPTERS[self.chapter].title, |mission| mission.title),
            );
        }
        self.narrative_chapter(true);
    }
    fn update_achievements(&mut self) {
        let flags = [
            self.stats.hunts > 0,
            self.stats.food >= 20,
            self.pride.recruited,
            self.pride.cub,
            self.discoveries.iter().all(|b| *b),
            self.territories.iter().all(|b| *b),
            self.boss_dead,
            self.stats.hunts >= 25,
            self.campaign.sisters_joined,
            self.chapter == CHAPTERS.len(),
        ];
        for (i, flag) in flags.into_iter().enumerate() {
            if flag && !self.achievements[i] {
                self.achievements[i] = true;
                self.save_due = true;
            }
        }
    }
    pub fn screenplay_tableau(index: usize) -> Self {
        let scene = &STORY_SCENES[index.min(STORY_SCENES.len() - 1)];
        let centers = [
            CAMP,
            WATER,
            LOOKOUT,
            CUB,
            PAINTED_STONES,
            WEST_BOUNDARY,
            crate::west_threat::WEST_THREAT,
            PAINTED_STONES,
            SPRING,
            SPRING,
            SPRING_ZEBRA,
            WATER,
            BOSS,
            SPRING_BANK,
            CAMP,
        ];
        let center = centers[usize::from(scene.id).min(14)];
        let mut g = Self::new(1);
        g.chapter = scene.chapter;
        g.pride.recruited = g.chapter >= 3;
        g.campaign.nara_joined = g.chapter >= 7;
        g.campaign.sisters_joined = g.chapter >= 14;
        g.pride.cub = g.chapter >= 6;
        g.campaign.pact = WaterPact::Shared;
        g.territories = [g.chapter >= 2, g.chapter >= 10, g.chapter >= 18];
        g.sync_story();
        g.animals.clear();
        g.player.pos = center + V2::new(-4., 4.);
        g.player.yaw = 2.7;
        g.player.hunger = 70.;
        g.pride.pos = center + V2::new(1., 2.);
        g.pride.yaw = -1.8;
        g.pride.command = Duty::Hunt;
        g.pride.home_duties = [Duty::Hunt; 3];
        for (i, companion) in g.pride.companions.iter_mut().enumerate() {
            companion.pos = center + V2::new(3. + i as f32 * 2., 3. - i as f32 * 2.);
            companion.yaw = -1.8;
        }
        g.campaign.guide = center;
        g.campaign.flagged = false;
        g.campaign.steps = if g.chapter == 6 { 1 } else { 0 };
        if matches!(index, 2 | 10) {
            let mut prey = Animal::new(104, Species::Gazelle, center, 0.);
            prey.health = 0.;
            prey.corpse = 180.;
            g.animals.push(prey);
        }
        if index == 12 {
            let king = Animal::new(40, Species::Rival, center + V2::new(0., -3.), 0.);
            g.animals.push(king);
        }
        g
    }
    pub fn showcase(scene: &str) -> Self {
        if let Some(index) = scene.strip_prefix("tableau-").and_then(|i| i.parse().ok()) {
            return Self::screenplay_tableau(index);
        }
        let mut g = Self::new(1);
        if let Some((animal, frame)) = scene
            .strip_prefix("melee-")
            .and_then(|s| s.rsplit_once('-'))
        {
            let species = match animal {
                "hyena" => Species::Hyena,
                "buffalo" => Species::Buffalo,
                "warthog" => Species::Warthog,
                "nomad" => Species::Nomad,
                _ => Species::Rival,
            };
            let origin = V2::new(0., -20.);
            g.chapter = BOSS_CHAPTER;
            g.player.pos = origin
                + V2::new(
                    0.,
                    if species.predator() && species != Species::Hyena {
                        4.85
                    } else {
                        4.35
                    },
                );
            g.player.yaw = std::f32::consts::PI;
            let mut a = Animal::new(40, species, origin, 0.);
            a.windup = 0.32;
            g.animals = vec![a];
            let world = World::new();
            for _ in 0..frame.parse::<usize>().unwrap_or(0).min(24) {
                g.update_animals(1. / 30., &world);
            }
            g.motion_phase = 90.;
            g.notices.clear();
            return g;
        }
        match scene {
            "wildlife-giraffe" | "wildlife-elephant" => {
                let species = if scene == "wildlife-giraffe" {
                    Species::Giraffe
                } else {
                    Species::Elephant
                };
                g.chapter = OPEN_NORTH;
                g.story.chapter = OPEN_NORTH;
                g.territories = [true; 3];
                g.pride.stores = 24;
                g.pride.recruited = true;
                g.player.hunger = 100.;
                g.player.pos = V2::new(0., -40.);
                g.pride.pos = V2::new(-2., -37.);
                g.assign_duty(0, Duty::Idle);
                g.animals = vec![Animal::new(80, species, V2::new(0., -35.), 0.)];
                g.notice(Text(
                    "Large prey: bring hunters. Dodge the heavy strike.",
                    "大型猎物：带猎手同行，闪开重击。",
                ));
            }
            "den-food-book" => {
                g.chapter = OPEN_NORTH;
                g.story.chapter = OPEN_NORTH;
                g.territories = [true; 3];
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.stores = 12;
                g.add_food(FoodIn::Forage, 16);
                g.spend_food(FoodOut::Pride, 9);
                g.spend_food(FoodOut::Player, 3);
                g.collect_food(2);
                g.add_food(FoodIn::Forage, 4);
                g.spend_food(FoodOut::Pride, 2);
            }
            "field-water" | "field-pact" | "field-pact-atlas" => {
                g.chapter = if scene == "field-water" { 7 } else { 17 };
                g.story.chapter = g.chapter;
                g.territories = [true, g.chapter == 17, false];
                g.pride.stores = 2;
                g.player.pos = if scene == "field-water" {
                    WATER + V2::new(-4., 0.)
                } else {
                    SIDE_SPRING + V2::new(-5.5, 0.)
                };
            }
            "combat-charge" | "combat-counter" | "combat-melee" => {
                let counter = scene == "combat-counter";
                let melee = scene == "combat-melee";
                let world = World::new();
                g.chapter = BOSS_CHAPTER;
                g.story.chapter = BOSS_CHAPTER;
                g.territories = [true; 3];
                g.player.hunger = 80.;
                g.player.yaw = std::f32::consts::PI;
                let start = V2::new(
                    0.,
                    if counter {
                        -16.
                    } else if melee {
                        -15.3
                    } else {
                        -11.5
                    },
                );
                g.player.pos = world.resolve_body(start, g.player.yaw, Body::LION);
                let species = if melee {
                    Species::Nomad
                } else {
                    Species::Rival
                };
                let pos = world.resolve_body(V2::new(0., -20.), 0., species.body());
                let mut king = Animal::new(40, species, pos, 0.);
                king.yaw = (g.player.pos - pos).angle();
                king.alert = 8.;
                if counter {
                    king.cooldown = 1.6;
                } else if melee {
                    king.windup = 0.54;
                } else {
                    king.windup = 0.86;
                    king.rush = true;
                }
                g.animals = vec![king];
            }
            "journey-escort" | "journey-herd" => {
                let world = World::new();
                g.chapter = if scene == "journey-escort" { 9 } else { 16 };
                g.territories = [true, g.chapter == 16, false];
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.stores = 6;
                g.player.hunger = 75.;
                g.sync_story();
                g.campaign.flagged = g.chapter == 9;
                let pos = if g.chapter == 9 {
                    NACRE_FORD
                } else {
                    SIDE_SPRING + V2::new(3., -1.)
                };
                g.player.pos = world.resolve_body(pos, 0., Body::LION);
                g.player.yaw = (g.objective_pos() - g.player.pos).angle();
                g.pride.pos = world.resolve_body(g.player.pos + V2::new(-3.5, 0.), 0., Body::LION);
            }
            "encounter-rescue" | "encounter-carcass" => {
                g.chapter = 24;
                g.story.chapter = 24;
                g.territories = [true; 3];
                g.boss_dead = true;
                g.pride.stores = 6;
                let world = World::new();
                let site = LOOKOUT + V2::new(-11., -14.);
                g.start_encounter(
                    if scene.ends_with("rescue") {
                        crate::wild::EncounterKind::Rescue
                    } else {
                        crate::wild::EncounterKind::Carcass
                    },
                    site,
                    &world,
                );
                let site = g.wild.encounter.as_ref().unwrap().pos;
                g.player.yaw = std::f32::consts::PI;
                g.player.pos =
                    world.resolve_body(site + V2::new(0., 11.), g.player.yaw, Body::LION);
            }
            "outpost" => {
                let world = World::new();
                let den = crate::wild::RIVAL_DENS[0].pos;
                g.chapter = CHAPTERS.len();
                g.story.chapter = g.chapter;
                g.territories = [true; 3];
                g.boss_dead = true;
                g.campaign.pact = WaterPact::Separate;
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.cub_fed = 6;
                g.pride.stores = 18;
                g.player.skills = [2, 1, 1];
                g.player.level = 8;
                g.player.health = g.player.max_health();
                g.player.stamina = g.player.max_stamina();
                g.player.hunger = 75.;
                g.player.yaw = -std::f32::consts::FRAC_PI_2;
                g.player.pos = world.resolve_body(den + V2::new(14., 0.), g.player.yaw, Body::LION);
                g.pride.pos = g.player.pos + V2::new(3., 2.);
                g.update_wild(0., &world);
            }
            "pride" => {
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.cub_fed = 8;
                g.chapter = 12;
                g.territories = [true, true, false];
                g.player.pos = CAMP + V2::new(0., -3.);
                g.pride.pos = CAMP + V2::new(-2., -1.);
                g.pride.stores = 19;
            }
            "water" => {
                g.player.pos = WATER + V2::new(-13., -7.);
                g.pride.recruited = true;
                g.pride.pos = g.player.pos + V2::new(-3., -1.);
                g.chapter = 6;
                g.territories[0] = true;
            }
            "water-choice" => {
                g.player.pos = SPRING + V2::new(0., 8.);
                g.pride.recruited = true;
                g.pride.pos = g.player.pos + V2::new(-3., 0.);
                g.pride.cub = true;
            }
            "edge" => {
                let world = World::new();
                g.player.pos = world.resolve_body(V2::new(77.3, 67.), 0.4, Body::LION);
                g.pride.recruited = true;
                g.pride.pos = g.player.pos + V2::new(-2.5, -3.);
                g.chapter = CHAPTERS.len();
                g.territories = [true; 3];
                g.boss_dead = true;
            }
            "foothill" | "foothill-locked" => {
                g.player.pos = V2::new(6., -28.8);
                if scene == "foothill" {
                    g.chapter = OPEN_SLOPE;
                    g.territories = [true, true, false];
                }
            }
            "ridge" => {
                g.player.pos = BOSS + V2::new(2., 6.);
                g.chapter = BOSS_CHAPTER;
                g.territories = [true; 3];
                g.player.level = 8;
                g.player.skills = [3, 2, 2];
                g.player.health = g.player.max_health();
                g.player.stamina = g.player.max_stamina();
                g.pride.recruited = true;
                g.pride.pos = g.player.pos + V2::new(-3., 0.);
                g.sync_story();
                if let Some(rival) = g.animals.iter_mut().find(|a| a.species == Species::Rival) {
                    rival.yaw = (g.player.pos - rival.pos).angle();
                    rival.windup = 0.7;
                }
            }
            _ => {
                g.player.pos = V2::new(0., -1.);
                g.chapter = 0;
                g.pride.stores = 3;
            }
        }
        g.fit_boundaries();
        g.motion_phase = 90.;
        g.notices.clear();
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drinking::DrinkPhase;

    fn drinking_game(species: Species, source: V2) -> Game {
        let mut g = Game::default();
        g.chapter = 24;
        g.player.pos = source + V2::new(-28., 0.);
        g.pride.recruited = false;
        let mut prey = Animal::new(81, species, source + V2::new(13., 9.), 0.);
        prey.drinking.cooldown = 0.;
        g.animals = vec![prey];
        g
    }

    #[test]
    fn prey_leave_dried_eastern_water_and_resume_visits_after_the_ending() {
        let world = World::default();
        for chapter in [10, 14, 23] {
            let mut g = drinking_game(Species::Zebra, WATER);
            g.chapter = chapter;
            g.animals[0].drinking.phase = DrinkPhase::Drinking;
            g.animals[0].drinking.bank = WATER + V2::new(7., 0.);
            g.update_animals(0.05, &world);
            assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
            g.animals[0].drinking.cooldown = 0.;
            g.update_animals(0.05, &world);
            assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
            let encoded = serde_json::to_string(&g).unwrap();
            let mut loaded: Game = serde_json::from_str(&encoded).unwrap();
            loaded.chapter = 24;
            loaded.animals[0].drinking.cooldown = 0.;
            loaded.update_animals(0.05, &world);
            assert_eq!(loaded.animals[0].drinking.phase, DrinkPhase::Going);
        }
    }

    #[test]
    fn common_prey_walk_to_both_banks_drink_and_return_without_changing_food() {
        let world = World::default();
        for source in [WATER, SPRING] {
            for species in [
                Species::Gazelle,
                Species::Zebra,
                Species::Warthog,
                Species::Buffalo,
            ] {
                for hz in [30, 60] {
                    let mut g = drinking_game(species, source);
                    let home = g.animals[0].home;
                    let mut drank = false;
                    let mut lowered = false;
                    for _ in 0..hz * 95 {
                        g.update_animals(1. / hz as f32, &world);
                        let a = &g.animals[0];
                        assert!(
                            world.body_clear(a.pos, a.yaw, species.body()),
                            "{species:?}: {:?}",
                            a.pos
                        );
                        assert!(g.access().body_clear(a.pos, a.yaw, species.body()));
                        if a.drinking.phase == DrinkPhase::Drinking {
                            drank = true;
                            lowered |= a.drinking.weight() > 0.99;
                            assert!(a.pos.dist(a.drinking.bank) < 0.4);
                            assert_eq!(a.speed, 0.);
                            let level = g.water_levels()[usize::from(source == SPRING)].unwrap();
                            assert!(height(a.pos) > level, "feet must remain on the bank");
                        }
                        if drank && a.drinking.phase == DrinkPhase::Grazing {
                            assert!(a.pos.dist(home) < 0.16);
                            assert!(a.drinking.cooldown >= 110.);
                            break;
                        }
                    }
                    let a = &g.animals[0];
                    assert!(
                        drank && lowered,
                        "{species:?} {source:?} {hz}: {:?}",
                        a.drinking
                    );
                    assert_eq!(
                        a.drinking.phase,
                        DrinkPhase::Grazing,
                        "{species:?} {source:?}"
                    );
                    assert_eq!(a.health, species.health());
                    assert_eq!(a.food, 0);
                    assert_eq!(g.stats.hunts, 0);
                }
            }
        }
    }

    #[test]
    fn drinking_prey_flee_or_counter_when_the_player_disturbs_them() {
        let world = World::default();
        for species in [
            Species::Gazelle,
            Species::Zebra,
            Species::Warthog,
            Species::Buffalo,
        ] {
            let mut g = drinking_game(species, WATER);
            for _ in 0..1800 {
                g.update_animals(1. / 30., &world);
                if g.animals[0].drinking.phase == DrinkPhase::Drinking {
                    break;
                }
            }
            assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Drinking);
            g.player.pos = g.animals[0].pos + V2::new(0., 2.);
            let before = g.animals[0].pos;
            g.update_animals(0.05, &world);
            assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
            assert!(g.animals[0].alert > 0.);
            assert_eq!(g.animals[0].drinking.weight(), 0.);
            assert!(g.animals[0].pos.dist(before) > 0.);
            g.animals[0].drinking.phase = DrinkPhase::Drinking;
            g.hurt_animal(0, 1.);
            assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
            g.update_animals(0.05, &world);
            if species == Species::Buffalo {
                let mut countered = false;
                for _ in 0..90 {
                    g.update_animals(1. / 30., &world);
                    countered |= g.animals[0].windup > 0.;
                    assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
                }
                assert!(
                    countered,
                    "wounded buffalo must counter after its hit reaction"
                );
            }
        }
    }

    #[test]
    fn drinking_state_survives_save_and_missing_fields_accept_old_saves() {
        let world = World::default();
        let mut g = drinking_game(Species::Zebra, WATER);
        for _ in 0..1800 {
            g.update_animals(1. / 30., &world);
            if g.animals[0].drinking.weight() > 0.99 {
                break;
            }
        }
        assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Drinking);
        let mut loaded: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        for _ in 0..30 {
            g.update_animals(1. / 30., &world);
            loaded.update_animals(1. / 30., &world);
        }
        assert_eq!(g.animals[0].pos, loaded.animals[0].pos);
        assert_eq!(
            g.animals[0].drinking.elapsed,
            loaded.animals[0].drinking.elapsed
        );
        let mut old = serde_json::to_value(&g.animals[0]).unwrap();
        old.as_object_mut().unwrap().remove("drinking");
        let animal: Animal = serde_json::from_value(old).unwrap();
        assert_eq!(animal.drinking.phase, DrinkPhase::Grazing);
        assert!(animal.drinking.valid());
    }

    #[test]
    fn drinking_does_not_move_story_prey_or_seek_locked_and_distant_water() {
        let world = World::default();
        for (id, chapter) in [(103, 10), (118, 11), (0, 0)] {
            let mut g = drinking_game(Species::Gazelle, WATER);
            g.animals[0].id = id;
            g.chapter = chapter;
            g.update_animals(0.05, &world);
            assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
        }
        let mut g = drinking_game(Species::Gazelle, WATER);
        g.animals[0].home = V2::new(-50., 30.);
        g.animals[0].pos = g.animals[0].home;
        g.player.pos = g.animals[0].home + V2::new(0., 20.);
        g.update_animals(0.05, &world);
        assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
        let mut restricted = Animal::new(82, Species::Gazelle, V2::new(26., -10.), 0.);
        restricted.drinking.cooldown = 0.;
        assert!(!restricted.update_drinking(
            0.05,
            &world,
            Access {
                east: 31.,
                north: -34.
            },
            g.water_levels(),
        ));
    }

    #[test]
    fn blocked_water_trips_time_out_and_dead_or_departing_prey_stop_drinking() {
        let world = World::default();
        let mut g = drinking_game(Species::Gazelle, WATER);
        g.animals[0].drinking.phase = DrinkPhase::Going;
        g.animals[0].drinking.bank = WATER;
        g.animals[0].drinking.elapsed = 45.;
        g.update_animals(0.05, &world);
        assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
        g.animals[0].drinking.phase = DrinkPhase::Drinking;
        g.animals[0].begin_departure(WATER);
        assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
        g.animals[0].departure = None;
        g.animals[0].drinking.phase = DrinkPhase::Drinking;
        g.animals[0].health = 0.;
        g.animals[0].respawn = 60.;
        g.update_animals(0.05, &world);
        assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
    }

    #[test]
    fn drinking_schedule_is_staggered_and_far_wildlife_stays_asleep() {
        let world = World::default();
        let mut g = drinking_game(Species::Gazelle, WATER);
        g.player.pos = V2::new(-60., 40.);
        g.update_animals(0.05, &world);
        assert_eq!(g.animals[0].drinking.phase, DrinkPhase::Grazing);
        assert_ne!(
            Animal::new(6, Species::Gazelle, WATER, 0.)
                .drinking
                .cooldown,
            Animal::new(7, Species::Gazelle, WATER, 0.)
                .drinking
                .cooldown,
        );
    }

    fn tick(g: &mut Game, w: &World, n: usize, c: Control) {
        for _ in 0..n {
            g.update(1. / 60., c, w);
        }
    }
    #[test]
    fn elephant_chapter_restores_target_and_preserves_saved_wounds_and_catches() {
        let mut g = Game::default();
        g.chapter = 11;
        g.sync_story();
        let index = g.animals.iter().position(|a| a.id == HERD_ID).unwrap();
        assert_eq!(g.animals[index].species, Species::Elephant);
        g.animals[index].species = Species::Buffalo;
        g.animals[index].health = 90.;
        let pos = g.animals[index].pos;
        let mut loaded: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        loaded.sync_story();
        let a = loaded.animals.iter().find(|a| a.id == HERD_ID).unwrap();
        assert_eq!(a.health, 325.);
        assert_eq!(a.species, Species::Elephant);
        assert_eq!(a.pos, pos);
        assert_eq!(loaded.animals.iter().filter(|a| a.id == HERD_ID).count(), 1);
        loaded.animals[index].species = Species::Buffalo;
        loaded.animals[index].health = 0.;
        loaded.animals[index].food = 4;
        loaded.animals[index].corpse = 80.;
        loaded.sync_story();
        assert_eq!(loaded.animals[index].food, 4);
        assert_eq!(loaded.animals[index].pos, pos);
        loaded.animals.retain(|a| a.id != HERD_ID);
        loaded.sync_story();
        assert_eq!(
            loaded
                .animals
                .iter()
                .find(|a| a.id == HERD_ID)
                .unwrap()
                .species,
            Species::Elephant
        );
    }

    #[test]
    fn elephant_chapter_prey_walk_out_on_real_terrain_and_survive_distant_save_reload() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = 11;
        g.sync_story();
        g.player.pos = V2::new(-40., 20.);
        g.animals.retain(|a| a.id == HERD_ID);
        for id in [0, 6, 7] {
            let home = world.resolve_body(
                g.player.pos + V2::new(id as f32, 3.),
                0.,
                Species::Gazelle.body(),
            );
            g.animals.push(Animal::new(id, Species::Gazelle, home, 0.));
        }
        let initial: Vec<_> = g
            .animals
            .iter()
            .filter(|a| a.id < 100)
            .map(|a| (a.id, a.pos, a.home))
            .collect();
        assert!(!initial.is_empty());
        g.sync_seasonal_prey(&world);
        for (id, pos, home) in &initial {
            let a = g.animals.iter().find(|a| a.id == *id).unwrap();
            assert_eq!(a.pos, *pos);
            assert_eq!(a.home, *home);
            assert!(a.final_departure);
        }
        for frame in 0..5000 {
            let before: Vec<_> = g
                .animals
                .iter()
                .filter(|a| a.final_departure)
                .map(|a| (a.id, a.pos, a.species.speed()))
                .collect();
            g.update_animals(1. / 30., &world);
            for (id, pos, speed) in before {
                let Some(a) = g.animals.iter().find(|a| a.id == id) else {
                    assert!(pos.dist(g.player.pos) > 66.);
                    continue;
                };
                assert!(
                    a.pos.dist(pos) <= speed / 30. + 0.03,
                    "prey {id} moved {} at frame {frame}",
                    a.pos.dist(pos)
                );
            }
            if frame == 100 {
                let saved = serde_json::to_string(&g).unwrap();
                g = serde_json::from_str(&saved).unwrap();
                assert!(g.validate());
                g.sync_story();
            }
            if g.animals.iter().all(|a| a.id >= 100) {
                break;
            }
        }
        for (id, _, home) in &initial {
            assert!(!g.animals.iter().any(|a| a.id == *id));
            let a = g
                .campaign
                .seasonal_prey
                .iter()
                .find(|a| a.id == *id)
                .unwrap();
            assert_eq!(a.home, *home);
        }
        g.chapter = 12;
        g.sync_seasonal_prey(&world);
        for (id, _, home) in initial {
            if Game::reduced_prey_slot(id) {
                assert!(!g.animals.iter().any(|a| a.id == id));
            } else {
                let a = g.animals.iter().find(|a| a.id == id).unwrap();
                assert!(a.pos.dist(g.player.pos) > 66.);
                assert_eq!(a.home, home);
                assert_eq!(a.departure, None);
            }
        }
    }

    #[test]
    fn elephant_exodus_keeps_carcasses_neighbors_and_predators_and_blocks_local_respawns() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = 11;
        g.sync_story();
        g.animals = vec![
            Animal::new(0, Species::Gazelle, V2::new(-40., 20.), 0.),
            Animal::new(1, Species::Zebra, V2::new(50., 20.), 0.),
            Animal::new(2, Species::Hyena, V2::new(-40., 30.), 0.),
        ];
        g.animals[0].health = 0.;
        g.animals[0].food = 1;
        g.animals[0].corpse = 100.;
        let corpse = g.animals[0].pos;
        g.update_animals(0.05, &world);
        assert_eq!(g.animals[0].pos, corpse);
        assert_eq!(g.animals[0].food, 1);
        assert!(g.animals.iter().all(|a| !a.story_fleeing));
        g.animals[0].corpse = 0.;
        g.update_animals(0.05, &world);
        assert!(!g.animals[0].alive());
        g.player.pos = V2::new(65., -60.);
        for _ in 0..200 {
            g.update_rare_wildlife(120., &world);
            assert!(
                g.animals
                    .iter()
                    .filter(|a| a.species.large())
                    .all(|a| region(a.pos) != 0)
            );
        }
        g.chapter = 12;
        g.update_animals(0.05, &world);
        assert!(g.animals[0].alive());
        g.animals = vec![Animal::new(1, Species::Zebra, V2::new(27., 20.), 0.)];
        g.player.pos = V2::new(27., 25.);
        g.chapter = 11;
        g.sync_seasonal_prey(&world);
        assert!(g.animals[0].final_departure);
        assert_eq!(g.animals[0].pos, V2::new(27., 20.));
    }

    #[test]
    fn elephant_showdown_standardized_combat_pressure() {
        let world = World::with_solids(vec![]);
        let mut results = Vec::new();
        for species in [Species::Buffalo, Species::Elephant, Species::Giraffe] {
            let mut g = Game::default();
            g.chapter = 24;
            g.player.pos = V2::new(0., -15.);
            g.player.yaw = std::f32::consts::PI;
            g.animals = vec![Animal::new(40, species, V2::new(0., -20.), 0.)];
            let mut food = 0;
            let strikes = [0., 90_f32.to_radians(), std::f32::consts::PI].map(|yaw| {
                let mut kill = g.clone();
                kill.animals[0].yaw = yaw;
                let mut hits = 0;
                while kill.animals[0].alive() {
                    kill.hurt_animal(0, 26.);
                    hits += 1;
                    assert!(hits < 110);
                }
                food = kill.animals[0].food;
                hits
            });
            g.hurt_animal(0, 26.);
            g.update_animals(0.02, &world);
            // Buffalo first needs to approach; both attacks use the same
            // initial player position and damage input.
            for _ in 0..150 {
                if g.animals[0].windup > 0. {
                    break;
                }
                g.update_animals(0.02, &world);
            }
            assert!(g.animals[0].windup > 0.);
            let mut evaded = g.clone();
            evaded.player.pos.x += 6.;
            for _ in 0..65 {
                g.update_animals(0.02, &world);
                evaded.update_animals(0.02, &world);
            }
            assert_eq!(evaded.player.health, 100.);
            results.push((species, strikes, 100. - g.player.health, food));
        }
        assert_eq!(results[0], (Species::Buffalo, [35, 6, 7], 25., 4));
        assert_eq!(results[1], (Species::Elephant, [84, 19, 22], 48., 8));
        assert_eq!(results[2], (Species::Giraffe, [18, 13, 16], 42., 6));
        println!(
            "combat pressure (species, hits front/flank/rear, frontal unavoided hit, food): {results:?}"
        );
    }
    #[test]
    fn rare_wildlife_is_scarce_safe_and_saved_without_duplicates() {
        let world = World::default();
        let mut g = Game::default();
        let mut appeared = [false; 2];
        for _ in 0..1000 {
            g.update_rare_wildlife(120., &world);
            for a in g.animals.iter().filter(|a| a.species.large()) {
                appeared[usize::from(a.species == Species::Elephant)] = true;
                assert!(a.pos.dist(CAMP) >= 20.);
                assert!(a.pos.dist(g.player.pos) >= 28.);
                assert!(world.body_clear(a.pos, a.yaw, a.species.body()));
            }
            assert!(g.animals.iter().filter(|a| a.species.large()).count() <= 2);
        }
        assert_eq!(appeared, [true, true]);
        let decoded: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(decoded.rng, g.rng);
        assert_eq!(decoded.rare_wildlife_timer, g.rare_wildlife_timer);
        assert_eq!(
            decoded.animals.iter().filter(|a| a.species.large()).count(),
            2
        );
        for a in g.animals.iter_mut().filter(|a| a.species.large()) {
            a.health = 0.;
            a.respawn = 5.;
        }
        g.update_animals(0.02, &world);
        assert!(
            g.animals
                .iter()
                .filter(|a| a.species.large())
                .all(|a| !a.alive())
        );
    }
    #[test]
    fn final_rival_scales_with_skills_and_setting() {
        let mut game = Game::new(1);
        game.chapter = BOSS_CHAPTER;
        game.player.skills = [0; 3];
        let untrained = game.rival_max_health();
        game.player.skills = [4, 2, 2];
        let trained = game.rival_max_health();
        assert!(trained > untrained * 1.4, "{untrained} -> {trained}");
        let mut caps = Vec::new();
        for difficulty in 0..3 {
            game.difficulty = difficulty;
            caps.push(game.rival_max_health());
        }
        assert!(caps[0] < caps[1] && caps[1] < caps[2], "{caps:?}");
        assert!(caps[2] > Species::Rival.health() * 2.);
    }
    #[test]
    fn saved_rival_keeps_its_wounds_on_the_new_health_ceiling() {
        let mut game = Game::new(2);
        game.chapter = BOSS_CHAPTER;
        game.pride.recruited = true;
        let mut king = Animal::new(40, Species::Rival, BOSS, 0.);
        king.health = Species::Rival.health() / 2.;
        game.animals = vec![king];
        game.sync_story();
        let cap = game.rival_max_health();
        let king = game.animals.iter().find(|a| a.id == 40).unwrap();
        assert!((king.max_health - cap).abs() < 0.01);
        assert!((king.health - cap / 2.).abs() < 1.);
        let wounded = king.health;
        game.sync_story();
        let again = game.animals.iter().find(|a| a.id == 40).unwrap();
        assert!((again.health - wounded).abs() < 0.01, "rescaled twice");
    }
    #[test]
    fn difficulty_switch_preserves_rival_wounds_across_all_tiers() {
        for from in 0..3 {
            for to in 0..3 {
                for fraction in [1., 0.5, 0.25, 0.001] {
                    let mut game = Game::new(from);
                    game.chapter = BOSS_CHAPTER;
                    game.sync_story();
                    let king = game.animals.iter_mut().find(|a| a.id == 40).unwrap();
                    king.health = king.max_health * fraction;
                    game.save_due = false;
                    game.set_difficulty(to);
                    let cap = game.rival_max_health();
                    let king = game.animals.iter().find(|a| a.id == 40).unwrap();
                    assert_eq!(king.max_health, cap);
                    assert!((king.health_fraction() - fraction).abs() < 0.00001);
                    assert_eq!(king.rage, rival_rage(fraction, to));
                    assert!(king.alive());
                    if from != to {
                        assert!(game.save_due);
                    }
                    let health = king.health;
                    game.save_due = false;
                    game.sync_story();
                    game.set_difficulty(to);
                    assert_eq!(
                        game.animals.iter().find(|a| a.id == 40).unwrap().health,
                        health
                    );
                    assert!(!game.save_due, "unchanged difficulty must not rescale");
                }
            }
        }
    }
    #[test]
    fn difficulty_switch_does_not_revive_a_defeated_rival() {
        let mut game = Game::new(0);
        game.chapter = BOSS_CHAPTER;
        game.sync_story();
        let king = game.animals.iter_mut().find(|a| a.id == 40).unwrap();
        king.health = 0.;
        game.boss_dead = true;
        game.set_difficulty(2);
        game.sync_story();
        assert_eq!(game.animals.iter().find(|a| a.id == 40).unwrap().health, 0.);
        assert!(game.boss_dead);
    }
    #[test]
    fn saved_rival_reconciles_difficulty_and_keeps_wounds_on_reload() {
        use crate::save::SaveData;

        for (from, to) in [(0, 2), (2, 0), (1, 2)] {
            let mut game = Game::new(from);
            game.chapter = BOSS_CHAPTER;
            game.sync_story();
            let king = game.animals.iter_mut().find(|a| a.id == 40).unwrap();
            king.health = king.max_health * 0.5;
            // A save can contain a rival created before its difficulty changed.
            game.difficulty = to;
            let mut save = SaveData::default();
            save.settings.difficulty = to;
            save.game = Some(game);
            for _ in 0..2 {
                let bytes = serde_json::to_vec(&save).unwrap();
                save = SaveData::decode(&bytes).unwrap();
                let game = save.game.as_ref().unwrap();
                let king = game.animals.iter().find(|a| a.id == 40).unwrap();
                assert_eq!(king.max_health, game.rival_max_health());
                assert!((king.health_fraction() - 0.5).abs() < 0.00001);
            }
        }
    }
    #[test]
    fn a_wounded_king_shortens_its_recovery_and_chains_one_bite() {
        let world = World::with_solids(vec![]);
        let mut game = Game::new(1);
        game.chapter = BOSS_CHAPTER;
        game.player.pos = V2::new(0., -22.6);
        game.player.health = 500.;
        let mut king = Animal::new(40, Species::Rival, V2::new(0., -20.), 0.);
        king.max_health = 400.;
        king.health = 60.;
        king.alert = 6.;
        game.animals = vec![king];
        game.update_animals(1. / 60., &world);
        assert_eq!(game.animals[0].rage, 2);
        assert_eq!(game.animals[0].combo, 1);
        for _ in 0..150 {
            game.update_animals(1. / 60., &world);
        }
        let king = &game.animals[0];
        assert_eq!(king.combo, 0, "the extra bite is spent once");
        assert!(
            king.windup > 0. || king.cooldown <= 1.21,
            "desperate recovery {} windup {}",
            king.cooldown,
            king.windup
        );
    }
    #[test]
    fn the_king_turns_on_the_lioness_beside_it() {
        let world = World::with_solids(vec![]);
        let mut game = Game::new(1);
        game.chapter = BOSS_CHAPTER;
        game.pride.recruited = true;
        game.campaign.nara_joined = true;
        game.player.pos = V2::new(30., -20.);
        let mut king = Animal::new(40, Species::Rival, V2::new(0., -20.), 0.);
        king.max_health = 400.;
        king.health = 300.;
        king.alert = 6.;
        game.animals = vec![king];
        game.pride.pos = V2::new(9., -18.);
        game.pride.companions[0].pos = V2::new(4.5, -20.);
        let before = game.pride.companions[0].health;
        for _ in 0..120 {
            game.update_animals(1. / 60., &world);
        }
        assert!(
            game.pride.companions[0].health < before,
            "the nearest lioness must be threatened too"
        );
    }
    #[test]
    fn every_hostile_animal_turns_on_the_lioness_beside_it() {
        let world = World::with_solids(vec![]);
        for species in [
            Species::Hyena,
            Species::Nomad,
            Species::Buffalo,
            Species::Warthog,
            Species::Elephant,
            Species::Giraffe,
        ] {
            let mut game = Game::new(1);
            game.chapter = 10;
            game.pride.recruited = true;
            game.campaign.nara_joined = true;
            game.player.pos = V2::new(20., -20.);
            let mut beast = Animal::new(220, species, V2::new(0., -20.), 0.);
            beast.alert = 6.;
            // Prey answers only once the pride has drawn blood.
            beast.health = species.health() - 1.;
            game.animals = vec![beast];
            game.pride.pos = V2::new(9., -18.);
            game.pride.companions[0].pos = V2::new(3.8, -20.);
            let before = game.pride.companions[0].health;
            for _ in 0..150 {
                game.update_animals(1. / 60., &world);
            }
            let beast = &game.animals[0];
            assert!(
                game.pride.companions[0].health < before,
                "{species:?} ignored the lioness: hp {} -> {}, alert {}, windup {}, cooldown {}, pos {:?}",
                before,
                game.pride.companions[0].health,
                beast.alert,
                beast.windup,
                beast.cooldown,
                beast.pos
            );
        }
    }
    #[test]
    fn a_charge_sweeps_the_lioness_in_its_lane() {
        let world = World::with_solids(vec![]);
        let mut game = Game::new(1);
        game.chapter = BOSS_CHAPTER;
        game.pride.recruited = true;
        game.campaign.nara_joined = true;
        game.player.pos = V2::new(20., -40.);
        let mut king = Animal::new(40, Species::Rival, V2::new(0., -20.), 0.);
        king.max_health = 400.;
        king.health = 300.;
        king.alert = 6.;
        king.yaw = std::f32::consts::FRAC_PI_2;
        king.charge = 0.3;
        king.charge_hit = false;
        game.animals = vec![king];
        game.pride.pos = V2::new(-6., -18.);
        game.pride.companions[0].pos = V2::new(2.4, -20.);
        let before = game.pride.companions[0].health;
        for _ in 0..30 {
            game.update_animals(1. / 60., &world);
        }
        assert!(
            game.pride.companions[0].health < before,
            "a charge must not pass through a lioness"
        );
    }
    #[test]
    fn large_animals_are_peaceful_until_attacked_and_allow_escape() {
        let world = World::with_solids(vec![]);
        for species in [Species::Giraffe, Species::Elephant] {
            let mut g = Game::default();
            g.chapter = OPEN_NORTH;
            g.player.pos = V2::new(0., -35.);
            g.animals = vec![Animal::new(80, species, V2::new(0., -40.), 0.)];
            g.update_animals(0.02, &world);
            assert_eq!(g.animals[0].alert, 0.);
            g.hurt_animal(0, 26.);
            assert_eq!(g.animals[0].stun, 0.);
            g.update_animals(0.02, &world);
            assert_eq!(g.animals[0].windup, 0.9);
            g.roar_in(&world);
            assert_eq!(g.animals[0].windup, 0.9);
            g.player.roar = 0.;
            g.animals[0].health = g.animals[0].health_cap() * 0.25;
            g.roar_in(&world);
            assert_eq!(g.animals[0].windup, 0.);
            assert!(g.animals[0].cooldown >= 2.);
            g.player.pos = V2::new(30., -40.);
            for _ in 0..300 {
                g.update_animals(0.02, &world);
            }
            assert_eq!(g.animals[0].alert, 0.);
            assert!(g.animals[0].pos.dist(g.animals[0].home) < 16.);
        }
    }
    #[test]
    fn hostile_melee_commits_hits_once_and_returns_on_hit_or_miss() {
        let world = World::with_solids(vec![]);
        let origin = V2::new(0., -20.);
        for species in [
            Species::Hyena,
            Species::Nomad,
            Species::Rival,
            Species::Buffalo,
            Species::Warthog,
            Species::Giraffe,
            Species::Elephant,
        ] {
            for evade in [false, true] {
                let mut g = Game::new(1);
                g.chapter = BOSS_CHAPTER;
                g.player.pos = origin
                    + V2::new(
                        0.,
                        if species.large() {
                            5.25
                        } else if matches!(species, Species::Rival | Species::Nomad) {
                            4.85
                        } else {
                            4.35
                        },
                    );
                g.player.yaw = std::f32::consts::PI;
                g.animals = vec![Animal::new(40, species, origin, 0.)];
                g.animals[0].health -= 1.;
                g.update_animals(0.02, &world);
                assert!(g.animals[0].windup > BITE_CONTACT);
                let mut peak = 0.0_f32;
                let mut hits = 0;
                for _ in 0..75 {
                    if evade && g.animals[0].strike_path.is_some() {
                        g.player.pos.x = 5.;
                    }
                    let hp = g.player.health;
                    g.events.clear();
                    g.update_animals(1. / 60., &world);
                    let a = &g.animals[0];
                    peak = peak.max(a.pos.dist(origin));
                    if g.player.health < hp {
                        hits += 1;
                        assert_eq!(a.windup, 0.);
                    }
                    if peak > 0. && a.strike_path.is_none() && a.cooldown > 0. {
                        break;
                    }
                }
                assert!(peak > 0.12, "{species:?} travel {peak}");
                assert_eq!(hits, usize::from(!evade), "{species:?}");
                assert!(g.animals[0].pos.dist(origin) < 0.01, "{species:?} landing");
                assert!(g.animals[0].cooldown > 0.8);
            }
        }
    }
    #[test]
    fn rival_charge_commits_to_aim_and_can_be_dodged() {
        let world = World::new();
        let mut hit = Game::default();
        hit.chapter = BOSS_CHAPTER;
        let origin = V2::new(0., -65.);
        hit.player.pos = origin + V2::new(0., 6.);
        hit.animals = vec![Animal::new(1, Species::Rival, origin, 0.)];
        hit.update_animals(0.016, &world);
        assert!(hit.animals[0].windup > 0.);
        let mut dodge = hit.clone();
        dodge.player.pos.x += 6.;
        for _ in 0..94 {
            hit.update_animals(0.016, &world);
            dodge.update_animals(0.016, &world);
        }
        assert!(hit.player.health < 100.);
        assert_eq!(dodge.player.health, 100.);
        assert!(hit.animals[0].pos.dist(origin) > 7.);
        assert!(hit.animals[0].cooldown > 1.);
    }
    #[test]
    fn rival_charge_reaches_the_player_before_body_separation() {
        let world = World::new();
        let mut straddling = Game::showcase("combat-charge");
        straddling.player.pos.x = 2.9;
        straddling.player.yaw = std::f32::consts::FRAC_PI_4;
        assert_eq!(
            straddling.combat_hint(&world).map(|h| h.cue),
            Some(CombatCue::Sidestep)
        );
        straddling.player.pos.x = 4.2;
        assert_eq!(
            straddling.combat_hint(&world).map(|h| h.cue),
            Some(CombatCue::WaitClear)
        );
        for fps in [20, 30, 60] {
            let dt = 1. / fps as f32;
            let dodge_at = (0.56 / dt).ceil() as usize;
            for (yaw, health) in [
                (0., 60.9),
                (std::f32::consts::FRAC_PI_2, 54.1),
                (std::f32::consts::PI, 66.),
            ] {
                let mut g = Game::showcase("combat-charge");
                g.player.yaw = yaw;
                assert_eq!(
                    g.combat_hint(&world).map(|h| h.cue),
                    Some(CombatCue::Sidestep)
                );
                let mut dodged = g.clone();
                for frame in 0..(1.7 / dt).ceil() as usize {
                    g.update(dt, Control::default(), &world);
                    dodged.update(
                        dt,
                        Control {
                            movement: if frame >= dodge_at {
                                V2::new(-1., 0.)
                            } else {
                                V2::default()
                            },
                            dodge: frame == dodge_at,
                            ..Control::default()
                        },
                        &world,
                    );
                }
                assert!(
                    (g.player.health - health).abs() < 0.001,
                    "stationary yaw {yaw} at {fps} fps: {}",
                    g.player.health
                );
                assert!(g.animals[0].charge_hit);
                assert_eq!(
                    dodged.player.health, 100.,
                    "sidestep from yaw {yaw} at {fps} fps"
                );
            }
        }
    }
    #[test]
    fn the_king_flanks_the_south_boulder_after_losing_sight_of_the_player() {
        let world = World::new();
        for fps in [20, 30, 60] {
            let mut g = Game::new(1);
            g.chapter = BOSS_CHAPTER;
            g.territories = [true; 3];
            g.campaign.pact = WaterPact::Shared;
            g.player.pos = BOSS + V2::new(5.599, 6.879);
            let mut king = Animal::new(40, Species::Rival, BOSS, 0.);
            king.pos = BOSS + V2::new(-5., 10.128);
            king.yaw = (g.player.pos - king.pos).angle();
            king.alert = 6.;
            king.health = 11.3;
            assert!(!world.melee_clear(king.pos, g.player.pos));
            g.animals = vec![king];
            let mut warned = false;
            for step in 0..(fps * 4) {
                g.update_animals(1. / fps as f32, &world);
                let king = &g.animals[0];
                assert!(world.body_clear(king.pos, king.yaw, Species::Rival.body()));
                assert!(king.pos.dist(BOSS) <= RIVAL_CHASE_LIMIT);
                if king.windup > 0. {
                    assert!(world.melee_clear(king.pos, g.player.pos));
                    eprintln!(
                        "at {fps} Hz the king resumes combat after {:.2} s",
                        (step + 1) as f32 / fps as f32
                    );
                    warned = true;
                    break;
                }
            }
            assert!(
                warned,
                "king stays behind the rock at {fps} FPS: {:?}",
                g.animals[0].pos
            );
        }
    }
    #[test]
    fn the_king_breaks_off_at_the_ridge_and_the_charge_preview_stops_there() {
        let world = World::with_solids(vec![]);
        let home = V2::new(0., -55.);
        let mut g = Game::default();
        g.chapter = BOSS_CHAPTER;
        let mut king = Animal::new(40, Species::Rival, home, 0.);
        king.pos += V2::new(0., RIVAL_CHASE_LIMIT - 1.);
        king.alert = 5.;
        king.windup = 0.2;
        king.rush = true;
        g.player.pos = home + V2::new(0., RIVAL_ESCAPE_LIMIT + 1.);
        let lane = king.charge_lane().unwrap();
        assert!((lane.length - (1. + CHARGE_NOSE + CHARGE_RADIUS)).abs() < 0.001);
        g.animals = vec![king];
        let mut furthest: f32 = 0.;
        for _ in 0..240 {
            g.update_animals(1. / 60., &world);
            furthest = furthest.max(g.animals[0].pos.dist(home));
        }
        assert!(furthest <= RIVAL_CHASE_LIMIT + 0.001);
        assert!(g.animals[0].pos.dist(home) < 4.);
        assert_eq!(g.animals[0].alert, 0.);
        assert_eq!(g.player.health, 100.);

        g.animals[0] = Animal::new(40, Species::Rival, home, 0.);
        g.animals[0].pos += V2::new(0., RIVAL_CHASE_LIMIT + 0.2);
        g.player.pos = home + V2::new(0., RIVAL_CHASE_LIMIT - 3.);
        g.update_animals(1. / 60., &world);
        assert!(
            g.animals[0].windup > 0.,
            "the king still fights a nearby lion"
        );
    }
    #[test]
    fn melee_cue_matches_contact_in_front_but_not_at_the_flank_or_behind_cover() {
        let open = World::with_solids(vec![]);
        let origin = V2::new(0., -20.);
        let blocked = World::with_solids(vec![Solid {
            pos: origin + V2::new(0., 2.4),
            radius: 0.35,
            top: 2.,
        }]);
        let mut fighter = Animal::new(201, Species::Nomad, origin, 0.);
        fighter.alert = 5.;
        fighter.windup = 0.48;
        let mut seed = Game::default();
        seed.chapter = 6;
        seed.animals = vec![fighter];
        seed.player.yaw = std::f32::consts::PI;
        seed.player.pos = origin + V2::new(0., 4.7);
        let warning = seed.combat_hint(&open).unwrap();
        assert_eq!(warning.cue, CombatCue::Dodge);
        assert_eq!(warning.source, origin);
        assert_eq!(warning.bearing(seed.player.pos, 0.).0, "Behind you");
        let mut cover = seed.clone();
        assert!(cover.combat_hint(&blocked).is_none());
        let mut flank = seed.clone();
        flank.player.pos = origin + V2::new(4.4, 0.);
        assert!(flank.combat_hint(&open).is_none());
        for _ in 0..30 {
            seed.update_animals(1. / 60., &open);
            cover.update_animals(1. / 60., &blocked);
            flank.update_animals(1. / 60., &open);
        }
        assert_eq!(seed.player.health, 76.);
        assert_eq!(cover.player.health, 100.);
        assert_eq!(flank.player.health, 100.);
    }
    #[test]
    fn a_dodge_tap_keeps_its_direction_even_through_reload() {
        let arena = World::with_solids(vec![]);
        for hz in [20, 30, 60] {
            let mut base = Game::default();
            base.animals.clear();
            base.player.pos = V2::new(0., -22.);
            for (movement, target) in [
                (V2::new(0.65, 0.), V2::new(2.4, 0.)),
                (V2::default(), V2::new(0., -2.4)),
            ] {
                let mut g = base.clone();
                let dt = 1. / hz as f32;
                g.update(
                    dt,
                    Control {
                        movement,
                        dodge: true,
                        ..Default::default()
                    },
                    &arena,
                );
                let data = serde_json::to_vec(&g).unwrap();
                g = serde_json::from_slice(&data).unwrap();
                for _ in 0..hz {
                    g.update(dt, Control::default(), &arena);
                    assert_eq!(g.player.jump, 0.);
                    assert_eq!(g.player.jump_prepare, 0.);
                }
                assert!(g.player.pos.dist(base.player.pos + target) < 0.001, "{hz}");
                assert!(
                    g.player.dodge_direction.is_none(),
                    "keeping a previous direction would affect a later press"
                );
            }
        }
        let mut at_wall = Game::default();
        at_wall.animals.clear();
        at_wall.chapter = OPEN_NORTH;
        at_wall.player.pos = V2::new(PLAY_X - 1., 0.);
        at_wall.update(
            0.05,
            Control {
                movement: V2::new(1., 0.),
                dodge: true,
                ..Default::default()
            },
            &arena,
        );
        tick(&mut at_wall, &arena, 20, Control::default());
        assert!(arena.body_clear(at_wall.player.pos, at_wall.player.yaw, Body::LION));
        assert!(at_wall.player.pos.x <= PLAY_X - Body::LION.radius + 0.001);
    }
    #[test]
    fn grazing_animals_arrive_without_repeated_stride_restarts() {
        let world = World::with_solids(vec![]);
        for species in [
            Species::Giraffe,
            Species::Zebra,
            Species::Hyena,
            Species::Gazelle,
            Species::Buffalo,
            Species::Elephant,
            Species::Warthog,
        ] {
            for hz in [20, 32, 60] {
                let mut g = Game::default();
                g.chapter = 24;
                g.story.chapter = 24;
                g.player.pos = V2::new(-12., -48.);
                g.player.hunger = 100.;
                let home = V2::new(0., -35.);
                let start = home + V2::new((80_f32 * 1.7).sin() * 6. - 0.98, 80_f32.cos() * 6.);
                let mut animal = Animal::new(80, species, start, 0.);
                animal.home = home;
                g.animals = vec![animal];
                let mut previous_speed: Option<f32> = None;
                let mut restarts = 0;
                let mut largest_change: f32 = 0.;
                for _ in 0..hz * 10 {
                    g.update(1. / hz as f32, Control::default(), &world);
                    let speed = g.animals[0].speed;
                    if let Some(previous) = previous_speed {
                        largest_change = largest_change.max((speed - previous).abs());
                        restarts += usize::from((speed > 0.2) != (previous > 0.2));
                    }
                    previous_speed = Some(speed);
                }
                assert!(
                    largest_change < 0.12 && restarts <= 2,
                    "{species:?} at {hz}Hz: largest speed change {largest_change}, {restarts} stride restarts"
                );
                assert!(g.animals[0].pos.dist(start) > 2.);
                assert_eq!(g.animals[0].health, species.health());
                assert!(g.validate());
            }
        }
    }

    #[test]
    fn camp_flank_can_be_walked_in_both_directions_at_multiple_frame_rates() {
        let world = World::new();
        for hz in [20, 32, 60] {
            let mut g = Game::default();
            g.animals.clear();
            g.chapter = OPEN_SLOPE;
            g.story.chapter = OPEN_SLOPE;
            g.player.pos = CAMP + V2::new(5.2, -2.5);
            for target in [(5.2, 10.5), (0., 10.5), (5.2, 10.5), (5.2, -2.5)] {
                let target = CAMP + V2::new(target.0, target.1);
                for _ in 0..hz * 15 {
                    let d = target - g.player.pos;
                    if d.len() < 0.12 {
                        break;
                    }
                    g.update(
                        1. / hz as f32,
                        Control {
                            movement: d.unit() * (d.len() / 0.3).min(1.),
                            ..Default::default()
                        },
                        &world,
                    );
                    assert_eq!(g.player.jump, 0.);
                    assert!(world.body_clear(g.player.pos, g.player.yaw, Body::LION));
                }
                assert!(
                    g.player.pos.dist(target) < 0.2,
                    "{hz}Hz: {:?} toward {target:?}",
                    g.player.pos
                );
                if target.x == CAMP.x {
                    assert!(height(g.player.pos) > terrain_height(CAMP) + 4.8);
                }
            }
            assert_eq!(g.stats.dodges, 0);
            assert_eq!(g.player.health, 100.);
        }
    }

    #[test]
    fn camp_ledge_jump_descends_onto_flanks_and_restores_midair_saves() {
        let world = World::with_solids(vec![]);
        for hz in [20, 30, 60] {
            for direction in [V2::new(-1., 0.), V2::new(0., 1.)] {
                let mut g = Game::default();
                g.animals.clear();
                g.chapter = OPEN_SLOPE;
                g.story.chapter = OPEN_SLOPE;
                g.player.pos = CAMP
                    + if direction.x < 0. {
                        V2::new(-1.8, 10.5)
                    } else {
                        V2::new(0., 11.6)
                    };
                g.player.yaw = direction.angle();
                assert!(world.body_clear(g.player.pos, g.player.yaw, Body::LION));
                let start_y = height(g.player.pos);
                let dt = 1. / hz as f32;
                g.update(
                    dt,
                    Control {
                        movement: direction,
                        jump: true,
                        ..Default::default()
                    },
                    &world,
                );
                let mut previous_y = height(g.player.pos) + g.player.jump;
                let mut descended = false;
                let mut saved = false;
                for _ in 0..hz * 3 {
                    if !g.player.ledge_jump {
                        break;
                    }
                    g.update(dt, Control::default(), &world);
                    let y = height(g.player.pos) + g.player.jump;
                    assert!(
                        (y - previous_y).abs() < dt * 21.,
                        "discontinuous altitude at {hz}Hz: {previous_y} -> {y}"
                    );
                    previous_y = y;
                    descended |= y < start_y - 0.5;
                    if g.player.jump_elapsed > 0.2 && g.player.jump > 0. {
                        if !saved {
                            let velocity = g.player.jump_v;
                            let altitude = g.player.jump;
                            let data = crate::save::SaveData {
                                game: Some(g.clone()),
                                ..Default::default()
                            };
                            let bytes = serde_json::to_vec(&data).unwrap();
                            g = crate::save::SaveData::decode(&bytes).unwrap().game.unwrap();
                            assert!(g.player.ledge_jump);
                            assert_eq!(g.player.jump_v, velocity);
                            assert_eq!(g.player.jump, altitude);
                            saved = true;
                        }
                    }
                }
                assert!(descended && saved, "{hz}Hz {direction:?}: {:?}", g.player);
                assert!(!g.player.ledge_jump && g.player.jump == 0.);
                assert_eq!(g.player.landing, JUMP_LAND_TIME);
                assert!(
                    height(g.player.pos) < start_y - 2.5,
                    "{hz}Hz {direction:?}: {start_y} -> {} at {:?}",
                    height(g.player.pos),
                    g.player.pos
                );
                assert!(world.body_clear(g.player.pos, g.player.yaw, Body::LION));
                assert_eq!(g.stats.jumps, 1);
                assert_eq!(g.stats.dodges, 0);
                assert_eq!(g.player.health, 100.);
            }
        }
    }

    #[test]
    fn blocked_camp_ledge_landing_recovers_without_another_jump() {
        let world = World::new();
        let mut g = Game::default();
        g.animals.clear();
        g.chapter = OPEN_SLOPE;
        g.story.chapter = OPEN_SLOPE;
        let dt = 1. / 60.;
        let pos = CAMP + V2::new(-1., 6.);
        let yaw = 0.;
        let floor = body_floor(pos, yaw, Body::LION);
        assert!(!camp_support_clear(pos, yaw, Body::LION));
        assert!(world.body_gap(pos, yaw, Body::LION) > 0.);
        g.player.pos = pos;
        g.player.yaw = yaw;
        g.player.jump = floor - height(pos);
        g.player.jump_v = -4.;
        g.player.jump_speed = DODGE_SPEED;
        g.player.jump_direction = Some(V2::from_angle(yaw));
        g.player.ledge_jump = true;
        for frame in 0..180 {
            let before = g.player.pos;
            let before_y = height(before) + g.player.jump;
            g.update(dt, Control::default(), &world);
            if frame < 45 {
                assert!(g.player.ledge_jump && g.player.pos.dist(pos) < 0.001);
            }
            assert!(before.dist(g.player.pos) <= DODGE_SPEED * dt + 0.021);
            assert!((height(g.player.pos) + g.player.jump - before_y).abs() < dt * 21.);
            if !g.player.ledge_jump {
                break;
            }
        }
        assert!(
            !g.player.ledge_jump,
            "still suspended from {pos:?} at {:?}, yaw {yaw}, recovery {:?}",
            g.player.pos, g.player_recovery
        );
        assert!(g.player.pos.dist(pos) > 0.1);
        assert!(world.body_clear(g.player.pos, g.player.yaw, Body::LION));
        assert_eq!(g.stats.jumps, 0);
    }

    #[test]
    fn ledge_flight_cannot_relaunch_or_cross_a_wall_or_locked_region() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.animals.clear();
        g.player.pos = CAMP + V2::new(-1.8, 10.5);
        g.player.yaw = -std::f32::consts::FRAC_PI_2;
        let input = Control {
            movement: V2::new(-1., 0.),
            jump: true,
            ..Default::default()
        };
        g.update(0.05, input, &world);
        for _ in 0..8 {
            g.update(0.05, input, &world);
        }
        assert!(g.player.ledge_jump && g.player.jump_v < 0.);
        assert_eq!(g.stats.jumps, 1);
        let access = Access::FULL;
        let from = V2::new(0., 0.);
        let next = world.move_body_air(from, 0., V2::new(300., 0.), 20., access);
        assert!(access.body_clear(next, 0., Body::LION));
        assert!(world.body_clear(next, 0., Body::LION));
        let access = Access {
            east: 31.,
            north: -34.,
        };
        let next = world.move_body_air(from, 0., V2::new(60., 0.), 20., access);
        assert!(access.body_clear(next, 0., Body::LION));
        let start = CAMP + V2::new(0., 2.);
        let next = world.move_body_air(
            start,
            0.,
            CAMP + V2::new(0., 10.5),
            height(start) + 0.2,
            Access::FULL,
        );
        assert!(
            camp_rock_height(next).is_none()
                && body_floor(next, 0., Body::LION) < height(start) + 0.3,
            "low leap crossed the granite wall: {start:?} -> {next:?}"
        );
    }

    #[test]
    fn jump_has_weighted_takeoff_and_flight_at_multiple_frame_rates() {
        let arena = World::with_solids(vec![]);
        for hz in [20, 30, 60, 120] {
            for direction in [V2::default(), V2::new(1., 0.)] {
                let mut g = Game::default();
                g.animals.clear();
                g.player.pos = V2::new(0., -40.);
                let start = g.player.pos;
                let dt = 1. / hz as f32;
                let mut peak: f32 = 0.;
                let mut elapsed = 0.;
                g.update(
                    dt,
                    Control {
                        jump: true,
                        movement: direction,
                        ..Default::default()
                    },
                    &arena,
                );
                loop {
                    peak = peak.max(g.player.jump);
                    elapsed += dt;
                    if g.player.jump == 0. && g.player.jump_prepare == 0. {
                        break;
                    }
                    assert_eq!(g.player.evade, 0.);
                    assert_eq!(g.player.dodge_remaining, 0.);
                    assert!(elapsed <= JUMP_PREP_TIME + JUMP_FLIGHT + dt);
                    g.update(dt, Control::default(), &arena);
                }
                assert!((0.86..0.872).contains(&peak), "{hz}Hz: {peak}");
                assert!((g.player.pos.dist(start) - 2.4).abs() < 0.001);
                assert!(elapsed <= JUMP_PREP_TIME + JUMP_FLIGHT + dt + 0.001);
                assert_eq!(g.player.landing, JUMP_LAND_TIME);
                assert_eq!(g.stats.jumps, 1);
                assert_eq!(g.stats.dodges, 0);
                assert_eq!(g.player.health, 100.);
            }
        }
    }

    #[test]
    fn running_jump_keeps_takeoff_momentum_after_releasing_sprint_and_reloading() {
        let arena = World::with_solids(vec![]);
        for hz in [20, 32, 60, 120] {
            for (strength, sprint, expected) in [
                (0.5, false, 2.4),
                (1., false, WALK_SPEED * JUMP_FLIGHT),
                (1., true, SPRINT_SPEED * JUMP_FLIGHT),
            ] {
                let dt = 1. / hz as f32;
                let mut g = Game::default();
                g.animals.clear();
                g.player.pos = V2::new(0., -40.);
                let mut control = Control {
                    movement: V2::new(strength, 0.),
                    sprint,
                    ..Default::default()
                };
                for _ in 0..hz / 2 {
                    g.update(dt, control, &arena);
                }
                let start = g.player.pos;
                control.jump = true;
                g.update(dt, control, &arena);
                g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
                let mut peak: f32 = 0.;
                for frame in 0..hz * 2 {
                    g.update(dt, Control::default(), &arena);
                    peak = peak.max(g.player.jump);
                    if frame == hz / 3 {
                        g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
                    }
                    assert!(g.validate());
                    if g.player.landing > 0. {
                        break;
                    }
                }
                let distance = g.player.pos.dist(start);
                assert!(
                    (distance - expected).abs() < 0.002,
                    "{hz}Hz, strength={strength}, sprint={sprint}: {distance} vs {expected}"
                );
                assert!((0.86..0.872).contains(&peak));
                assert_eq!(g.player.landing, JUMP_LAND_TIME);
            }
        }
    }

    #[test]
    fn sprint_jump_stops_the_whole_body_at_rocks_and_restores_legacy_saves() {
        let wall = World::with_solids(vec![Solid {
            pos: V2::new(0., -35.),
            radius: 1.,
            top: 3.,
        }]);
        for hz in [20, 32, 60, 120] {
            let mut g = Game::default();
            g.animals.clear();
            g.player.pos = V2::new(0., -40.);
            g.player.speed = SPRINT_SPEED;
            g.update(
                1. / hz as f32,
                Control {
                    jump: true,
                    sprint: true,
                    movement: V2::new(0., 1.),
                    ..Default::default()
                },
                &wall,
            );
            let mut legacy = serde_json::to_value(&g).unwrap();
            legacy["player"]
                .as_object_mut()
                .unwrap()
                .remove("jump_speed");
            let restored: Game = serde_json::from_value(legacy.clone()).unwrap();
            assert!(restored.validate());
            assert_eq!(restored.player.jump_speed, 0.);
            legacy["player"]["jump_speed"] = serde_json::json!(SPRINT_SPEED + 1.);
            assert!(!serde_json::from_value::<Game>(legacy).unwrap().validate());
            for _ in 0..hz * 2 {
                g.update(1. / hz as f32, Control::default(), &wall);
                assert!(wall.body_clear(g.player.pos, g.player.yaw, Body::LION));
                assert!(g.validate());
            }
            assert!(g.player.pos.z < -36.);
            assert_eq!(g.player.jump, 0.);
        }
    }

    #[test]
    fn jump_preparation_flight_and_landing_follow_simulation_time() {
        let arena = World::with_solids(vec![]);
        for hz in [20, 25, 30, 60] {
            let mut g = Game::default();
            g.animals.clear();
            let dt = 1. / hz as f32;
            g.update(
                dt,
                Control {
                    jump: true,
                    ..Default::default()
                },
                &arena,
            );
            assert!(g.player.jump_prepare > 0.);
            assert_eq!(g.player.jump, 0.);
            assert!(g.player.jump_progress().is_none());
            while g.player.jump_prepare > 0. {
                g.update(dt, Control::default(), &arena);
            }
            let mut progress = g.player.jump_progress().unwrap();
            assert!((progress - g.player.jump_elapsed / JUMP_FLIGHT).abs() < 0.0001);
            while g.player.jump > 0. || g.player.jump_v > 0. {
                g.update(dt, Control::default(), &arena);
                if let Some(next) = g.player.jump_progress() {
                    assert!(next > progress && g.player.landing == 0.);
                    progress = next;
                }
            }
            assert!(progress > 0.85);
            assert_eq!(g.player.landing, JUMP_LAND_TIME);
            for _ in 0..=(JUMP_LAND_TIME * hz as f32).ceil() as u32 {
                g.update(dt, Control::default(), &arena);
            }
            assert_eq!(g.player.landing, 0.);
            assert!(g.player.jump_progress().is_none());
        }
    }

    #[test]
    fn holding_attack_does_not_interrupt_a_committed_dodge() {
        let arena = World::with_solids(vec![]);
        let mut g = Game::default();
        g.animals.clear();
        g.player.pos = V2::new(0., -22.);
        let attack = Control {
            attack: true,
            ..Control::default()
        };
        g.update(1. / 60., attack, &arena);
        assert!(g.player.attack > 0.);
        g.update(
            1. / 60.,
            Control {
                movement: V2::new(1., 0.),
                dodge: true,
                ..attack
            },
            &arena,
        );
        while g.player.dodge_remaining > 0. {
            assert_eq!(g.player.attack, 0.);
            assert_eq!(g.player.jump, 0.);
            g.update(1. / 60., attack, &arena);
        }
        assert!(g.player.pos.dist(V2::new(2.4, -22.)) < 0.001);
        assert_eq!(g.player.attack, 0.);
        g.update(1. / 60., attack, &arena);
        assert!(
            g.player.attack > 0.,
            "attack resumes as the paws return to the ground"
        );
    }
    #[test]
    fn rival_pack_leaves_time_to_land_between_bites() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.chapter = 10;
        g.player.pos = V2::new(48., 22.);
        g.player.invulnerable = 6.;
        g.animals = [V2::new(0., 3.5), V2::new(3.5, 0.), V2::new(0., -3.5)]
            .into_iter()
            .enumerate()
            .map(|(i, offset)| {
                Animal::new(
                    crate::campaign::FORD_GUARDS[i],
                    Species::Nomad,
                    g.player.pos + offset,
                    0.,
                )
            })
            .collect();
        let mut contacts = Vec::new();
        for tick in 0..240 {
            let before: [bool; 3] = std::array::from_fn(|i| g.animals[i].windup > 0.);
            g.update_animals(1. / 60., &world);
            for (a, was_winding_up) in g.animals.iter().zip(before) {
                if was_winding_up && a.windup == 0. {
                    contacts.push(tick);
                }
            }
        }
        assert!(contacts.len() >= 3, "{contacts:?}");
        assert!(
            contacts.windows(2).all(|pair| pair[1] - pair[0] >= 46),
            "{contacts:?}"
        );
    }
    #[test]
    fn a_roaming_hyena_returns_to_its_range_instead_of_following_to_the_ambush() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.chapter = 3;
        g.player.pos = AMBUSH_APPROACH;
        let home = V2::new(-61., -22.);
        let pos = g.player.pos + V2::new(0., -6.);
        let mut hyena = Animal::new(18, Species::Hyena, home, 0.);
        hyena.pos = pos;
        hyena.alert = 6.;
        g.animals = vec![hyena];
        for _ in 0..90 {
            g.update_animals(1. / 60., &world);
        }
        let hyena = &g.animals[0];
        assert_eq!(hyena.alert, 0.);
        assert!(hyena.pos.dist(home) < pos.dist(home) - 5.);
        assert_eq!(g.player.health, 100.);
    }
    #[test]
    fn chapter_two_hyena_returns_when_the_player_leaves_its_patrol() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 1;
        g.sync_story();
        let home = WATER + V2::new(-18., 8.);
        g.player.pos = home + V2::new(-24., 0.);
        let enemy = g.animals.iter_mut().find(|a| a.id == 105).unwrap();
        enemy.pos = g.player.pos + V2::new(2., 0.);
        enemy.arrival = None;
        enemy.alert = 6.;
        enemy.windup = 0.02;
        g.update_animals(0.05, &world);
        let enemy = g.animals.iter().find(|a| a.id == 105).unwrap();
        assert_eq!(g.player.health, 100.);
        assert_eq!(enemy.alert, 0.);
        assert!(enemy.pos.dist(home) < 22.);
    }
    #[test]
    fn empty_den_does_not_create_food() {
        let mut g = Game::default();
        g.player.pos = CAMP;
        g.interact();
        assert_eq!(g.pride.stores, 0);
        assert!(!g.upgrade(9));
        g.player.points = 0;
        assert!(!g.upgrade(0));
    }
    #[test]
    fn defeat_keeps_progress_and_food_is_bounded() {
        let w = World::new();
        let mut g = Game::default();
        g.chapter = 5;
        g.territories[0] = true;
        g.pride.stores = 9;
        let fallen = V2::new(-30., -14.);
        g.player.pos = fallen;
        g.hurt_player(1000.);
        assert_eq!(g.pride.stores, 7);
        assert_eq!(g.player.pos, fallen);
        assert_eq!(
            g.retreat,
            Some(Retreat {
                cause: DefeatCause::Combat,
                meals_lost: 2
            })
        );
        let save = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        g.hurt_player(1000.);
        let phase = g.motion_phase;
        g.update(
            0.05,
            Control {
                movement: V2::new(1., 0.),
                ..Control::default()
            },
            &w,
        );
        assert_eq!(
            (
                g.pride.stores,
                g.stats.defeats,
                g.player.pos,
                g.motion_phase
            ),
            (7, 1, fallen, phase)
        );
        g.complete_retreat(&w);
        g.complete_retreat(&w);
        assert_eq!((g.pride.stores, g.stats.defeats), (7, 1));
        assert_eq!(g.chapter, 5);
        assert!(g.territories[0]);
        assert!(g.player.pos.dist(CAMP) <= 4.);
        assert!(w.body_clear(g.player.pos, g.player.yaw, Body::LION));
        assert_eq!(g.player.health, g.player.max_health() * 0.5);
        assert!(g.validate());
        let i = 0;
        g.hurt_animal(i, 999.);
        g.player.pos = g.animals[i].pos;
        g.pride.stores = g.food_capacity();
        g.interact();
        assert_eq!(g.pride.stores, g.food_capacity());
        assert_eq!(g.animals[i].food, 1);
    }
    #[test]
    fn hunger_ends_the_run_when_food_and_fullness_reach_zero() {
        let w = World::new();
        let mut g = Game::new(1);
        g.player.hunger = 0.001;
        g.player.invulnerable = 5.;
        let mut has_food = g.clone();
        has_food.pride.stores = 2;
        has_food.update(0.02, Control::default(), &w);
        assert_eq!(has_food.player.hunger, 36.);
        assert_eq!(has_food.pride.stores, 1);
        assert_eq!(has_food.campaign.meals, 1);
        has_food.update(0.02, Control::default(), &w);
        assert!(has_food.retreat.is_none());
        assert_eq!((has_food.pride.stores, has_food.campaign.meals), (1, 1));

        g.update(0.02, Control::default(), &w);
        assert_eq!(
            g.retreat,
            Some(Retreat {
                cause: DefeatCause::Hunger,
                meals_lost: 0
            })
        );
        assert_eq!(g.player.health, 0.);
        assert_eq!(g.stats.defeats, 1);
        assert!(g.validate());
        g.complete_retreat(&w);
        assert_eq!(g.player.hunger, 35.);
        g.update(0.02, Control::default(), &w);
        assert!(g.retreat.is_none());
    }
    #[test]
    fn simulation_stays_finite_during_long_mixed_input_run() {
        let mut g = Game::default();
        let w = World::new();
        let mut rng = Rng(87);
        for i in 0..25000 {
            let c = Control {
                movement: V2::from_angle((i as f32 * 0.013).sin() * 4.),
                attack: i % 38 == 0,
                jump: i % 93 == 0,
                dodge: i % 77 == 0,
                interact: i % 180 == 0,
                roar: i % 440 == 0,
                sprint: i % 600 < 250,
                stalk: i % 600 > 500,
            };
            g.update(0.016 + rng.float() * 0.006, c, &w);
            g.complete_retreat(&w);
            if i % 100 == 0 {
                assert!(g.validate(), "invalid simulation at {i}");
            }
        }
    }
    #[test]
    fn invalid_frame_time_does_not_poison_state() {
        let mut g = Game::default();
        let w = World::new();
        for dt in [f32::NAN, f32::INFINITY, -1., 0.] {
            g.update(dt, Control::default(), &w);
        }
        assert!(g.validate());
        assert_eq!(g.motion_phase, 0.);
    }
    #[test]
    fn first_claim_uses_the_water_bank_only() {
        let mut g = Game::default();
        g.chapter = 2;
        g.sync_story();
        g.player.pos = STONES[0];
        g.animals
            .push(Animal::new(105, Species::Hyena, STONES[0], 0.));
        let i = g.animals.iter().position(|a| a.id == 105).unwrap();
        g.animals[i].pos = STONES[0] + V2::new(5., 0.);
        g.roar();
        assert!(!g.territories[0]);
        g.animals[i].health = 0.;
        g.player.roar = 0.;
        g.player.stamina = 100.;
        g.roar();
        assert!(!g.territories[0]);
        g.player.pos = WATER;
        g.player.roar = 0.;
        g.player.stamina = 100.;
        g.roar();
        assert!(g.territories[0]);
    }
    #[test]
    fn claim_keeps_guard_remains_available_after_the_chapter_changes() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        g.chapter = 1;
        g.sync_story();
        g.player.pos = STONES[0];
        let index = g.animals.iter().position(|a| a.id == 105).unwrap();
        let position = g.animals[index].pos;
        g.hurt_animal(index, 500.);
        g.campaign.steps = 15;
        g.advance_story();
        assert_eq!(g.chapter, 2);
        let remains = g.animals.iter().find(|a| a.id == 105).unwrap();
        assert_eq!(remains.pos, position);
        assert!(!remains.alive() && remains.corpse > 0.);
        g.update_animals(0.05, &world);
        assert!(g.animals.iter().any(|a| a.id == 105 && a.corpse > 0.));
    }
    #[test]
    fn roaming_hyena_breaks_off_at_story_crossings() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        for (chapter, player) in [(16, HERD_BEND + V2::new(0., 5.)), (19, HERD_TRACKS[0])] {
            g.chapter = chapter;
            g.player.pos = player;
            let home = player + V2::new(-18., 6.);
            let mut hyena = Animal::new(12, Species::Hyena, home, 0.);
            hyena.pos = g.player.pos + V2::new(2.5, 0.);
            hyena.alert = 6.;
            hyena.windup = 0.02;
            let start = hyena.pos;
            g.animals = vec![hyena];
            let health = g.player.health;
            for _ in 0..30 {
                g.update_animals(0.05, &world);
            }
            assert_eq!(g.player.health, health);
            assert_eq!(g.animals[0].windup, 0.);
            assert!(g.animals[0].pos.dist(home) < start.dist(home) - 2.);
        }
    }
    #[test]
    fn spring_party_fights_before_gathering_to_drink() {
        use crate::{narrative::FieldRole, pride::Duty, save::SaveData};
        for stores in [0, 5] {
            let world = World::with_solids(vec![]);
            let mut g = Game::default();
            g.chapter = 15;
            g.pride.recruited = true;
            g.campaign.nara_joined = true;
            g.campaign.sisters_joined = true;
            g.pride.stores = stores;
            g.player.pos = SPRING_BANK;
            g.pride.command = Duty::Idle;
            g.pride.home_duties = [Duty::Guard, Duty::Forage, Duty::Idle];
            g.pride.pos = SPRING_BANK + V2::new(-3., -2.);
            for (i, c) in g.pride.companions.iter_mut().enumerate() {
                c.pos = SPRING_BANK + V2::new(i as f32 * 2. - 2., -3.);
            }
            g.sync_story();
            let mut hyena = Animal::new(140, Species::Hyena, SPRING_BANK + V2::new(0., -1.), 0.);
            hyena.health = 10000.;
            hyena.max_health = 10000.;
            hyena.alert = 5.;
            g.animals = vec![hyena];
            let saved = SaveData {
                game: Some(g),
                ..Default::default()
            };
            let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                .unwrap()
                .game
                .unwrap();
            let duties = g.pride.home_duties;
            assert!(g.water_actor_site(FieldRole::Sena).is_none());
            let before = g.animals.iter().find(|a| a.id == 140).unwrap().health;
            for _ in 0..180 {
                world.begin_navigation_frame();
                g.update_pride(1. / 60., &world);
            }
            assert!(g.animals.iter().find(|a| a.id == 140).unwrap().health < before);
            assert!(g.pride.health < 120., "Sena must take part");
            for (i, c) in g.pride.companions.iter().enumerate() {
                assert!(c.cooldown > 0., "member {} must take part", i + 1);
            }
            assert_eq!(g.campaign.group_drink_clock, 0.);
            for a in g.animals.iter_mut().filter(|a| matches!(a.id, 140 | 141)) {
                a.health = 0.;
            }
            for role in [
                FieldRole::Sena,
                FieldRole::Nara,
                FieldRole::Imani,
                FieldRole::Kora,
            ] {
                assert!(g.water_actor_site(role).is_some());
            }
            for _ in 0..360 {
                world.begin_navigation_frame();
                g.update_pride(1. / 60., &world);
            }
            assert!(
                g.pride
                    .pos
                    .dist(g.water_actor_site(FieldRole::Sena).unwrap())
                    < 0.8
            );
            for (i, role) in [FieldRole::Nara, FieldRole::Imani, FieldRole::Kora]
                .into_iter()
                .enumerate()
            {
                assert!(
                    g.pride.companions[i]
                        .pos
                        .dist(g.water_actor_site(role).unwrap())
                        < 0.8,
                    "{role:?} did not reach the bank"
                );
            }
            assert_eq!(g.pride.home_duties, duties);
        }
    }
    #[test]
    fn thorn_battle_keeps_all_recruited_companions_following_after_reload() {
        use crate::{pride::Duty, save::SaveData};
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.chapter = 14;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.player.pos = PAINTED_STONES;
        g.pride.command = Duty::Idle;
        g.pride.home_duties = [Duty::Guard, Duty::Forage, Duty::Idle];
        g.pride.pos = PAINTED_STONES + V2::new(-15., 0.);
        for (i, c) in g.pride.companions.iter_mut().enumerate() {
            c.pos = PAINTED_STONES + V2::new(15., i as f32 * 3.);
        }
        g.sync_story();
        let saved = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        let duties = g.pride.home_duties;
        let before = g.pride.companions.clone().map(|c| c.pos.dist(g.player.pos));
        for member in 0..4 {
            assert!(g.hunter_available(member));
            assert!(
                g.mission_hunt(member),
                "member {member} must remain visible and follow"
            );
        }
        for _ in 0..120 {
            world.begin_navigation_frame();
            g.update_pride(1. / 60., &world);
        }
        for (i, c) in g.pride.companions.iter().enumerate() {
            assert!(
                c.pos.dist(g.player.pos) < before[i] - 5.,
                "member {} did not follow",
                i + 1
            );
        }
        assert_eq!(g.pride.home_duties, duties);
        g.chapter = 15;
        assert!((0..4).all(|member| g.hunter_on_mission(member)));
        g.chapter = 24;
        assert!((0..4).all(|member| !g.mission_hunt(member)));
        assert_eq!(g.pride.home_duties, duties);
    }
    #[test]
    fn ford_roar_scatters_near_wounded_guards_but_leaves_the_claim_contested() {
        let mut g = Game::default();
        g.chapter = 14;
        g.sync_story();
        g.wild.dens_seen[1] = true;
        g.player.pos = STONES[1] + V2::new(-3., 0.);
        g.animals = [(1., 45.), (4., 51.), (18., 35.)]
            .into_iter()
            .enumerate()
            .map(|(i, (distance, hp))| {
                let mut a = Animal::new(
                    crate::campaign::FORD_GUARDS[i],
                    Species::Nomad,
                    g.player.pos + V2::new(0., distance),
                    0.,
                );
                a.health = hp;
                a
            })
            .collect();
        assert!(g.objective_hint().0.contains("@y@"));
        let xp = g.player.xp;
        g.roar();
        assert_eq!(g.player.stamina, 80.);
        let retreating = &g.animals[0];
        let from = retreating.pos;
        assert!(retreating.alive() && retreating.departure.is_some());
        assert!(g.animals[1..].iter().all(Animal::active));
        assert_eq!(g.progress(), (1, 3));
        assert_eq!(g.player.xp - xp, Species::Nomad.xp());
        assert!(!g.territories[1]);
        let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        let world = World::with_solids(vec![]);
        for _ in 0..20 {
            g.update_animals(0.05, &world);
        }
        assert!(g.animals[0].pos.dist(from) > 3.);
        assert_eq!(g.progress(), (1, 3));
    }
    #[test]
    fn rescue_and_recruit_cannot_skip_their_requirements() {
        let mut g = Game::default();
        g.player.pos = LOOKOUT;
        g.pride.stores = 2;
        g.interact();
        assert!(!g.pride.recruited);
        g.chapter = 3;
        g.story.chapter = 3;
        g.interact();
        assert!(g.pride.recruited);
        g.chapter = 6;
        g.sync_story();
        for a in &mut g.animals {
            if CUB_PURSUERS.contains(&a.id) {
                a.pos = a.home;
                a.arrival = None;
            }
        }
        g.player.stalking = false;
        g.player.pos = CUB;
        g.interact();
        assert!(!g.pride.cub);
        for a in &mut g.animals {
            if a.pos.dist(CUB) < 13. {
                a.health = 0.;
            }
        }
        g.interact();
        assert!(g.pride.cub);
    }
    #[test]
    fn closing_the_cub_scene_allows_a_neutral_input_before_leaving() {
        let mut g = Game::default();
        let world = World::new();
        g.chapter = 7;
        g.territories[0] = true;
        g.pride.cub = true;
        g.pride.recruited = true;
        g.pride.stores = 2;
        g.pride.pos = CUB_TRACK;
        g.player.pos = CUB + V2::new(-4., 4.);
        g.player.health = 66.;
        g.player.hunger = 60.;
        for _ in 0..60 {
            g.update(1. / 60., Control::default(), &world);
        }
        assert_eq!(g.player.health, 66.);
        assert!(
            g.animals
                .iter()
                .filter(|a| CUB_PURSUERS.contains(&a.id))
                .all(|a| a.alert == 0. && a.alive())
        );
        for _ in 0..5000 {
            if g.story_interaction_ready() {
                break;
            }
            let (from, to) = g.story_guide().unwrap();
            g.player.pos = from + (to - from).unit() * 2.;
            g.update(
                1. / 60.,
                Control {
                    stalk: true,
                    ..Control::default()
                },
                &world,
            );
        }
        assert!(g.story_interaction_ready());
        assert_eq!(g.player.health, 66.);
    }

    #[test]
    fn jumping_has_no_dodge_protection_and_sprint_uses_stamina() {
        let mut g = Game::default();
        g.player.pos = V2::new(0., -25.);
        g.animals.clear();
        g.player.jump = 1.;
        g.hurt_player(30.);
        assert_eq!(g.player.health, 70.);
        g.player.jump = 0.;
        let w = World::with_solids(vec![]);
        tick(
            &mut g,
            &w,
            45,
            Control {
                movement: V2::new(0., 1.),
                sprint: true,
                ..Default::default()
            },
        );
        assert!(g.player.stamina < 95.);
        assert!(g.stats.steps > 5.);
    }
    #[test]
    fn stick_deflection_scales_speed_without_diagonal_boost() {
        let world = World::with_solids(vec![]);
        for (movement, expected) in [
            (V2::new(0.25, 0.), 1.225),
            (V2::new(0.5, 0.), 2.45),
            (V2::new(1., 0.), 4.9),
            (V2::new(1., 1.), 4.9),
            (V2::default(), 0.),
        ] {
            let mut game = Game::default();
            game.player.pos = V2::default();
            tick(
                &mut game,
                &world,
                60,
                Control {
                    movement,
                    ..Default::default()
                },
            );
            assert!((game.player.pos.len() - expected).abs() < 0.001);
            assert!((game.player.speed - expected).abs() < 0.001);
        }
    }

    #[test]
    fn holding_sprint_at_exhaustion_stays_slow_until_the_lion_recovers() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.animals.clear();
        g.player.pos = V2::new(0., -20.);
        g.player.stamina = 12.;
        let run = Control {
            movement: V2::new(0., -1.),
            sprint: true,
            ..Default::default()
        };
        tick(&mut g, &world, 120, run);
        for _ in 0..60 {
            g.update(1. / 60., run, &world);
            assert!(
                g.player.speed < 4.2,
                "exhaustion briefly restored sprint speed"
            );
        }
        tick(&mut g, &world, 100, Control::default());
        g.update(1. / 60., run, &world);
        assert!(
            g.player.speed > 8.,
            "recovering stamina restores the sprint"
        );
    }

    #[test]
    fn pounce_travels_out_and_back_without_crossing_a_rock() {
        for blocked in [false, true] {
            let origin = V2::new(0., -20.);
            let world = World::with_solids(if blocked {
                vec![Solid {
                    pos: origin + V2::new(0., 2.9),
                    radius: 0.4,
                    top: 2.,
                }]
            } else {
                vec![]
            });
            let mut g = Game::new(1);
            g.player.pos = origin;
            g.player.yaw = 0.;
            g.animals.clear();
            for _ in 0..3 {
                g.start_bite(&world);
                let mut farthest = 0.0_f32;
                for _ in 0..32 {
                    g.update(1. / 60., Control::default(), &world);
                    farthest = farthest.max(g.player.pos.z - origin.z);
                    assert!(world.body_clear(g.player.pos, g.player.yaw, Body::LION));
                }
                assert!(g.player.pos.dist(origin) < 0.001);
                if blocked {
                    assert!(farthest < 0.7);
                } else {
                    assert!((farthest - BITE_DISTANCE).abs() < 0.001);
                }
            }
        }
    }
    #[test]
    fn opening_gazelle_dies_in_one_stalking_pounce_even_if_it_notices_the_lion() {
        let world = World::with_solids(vec![]);
        for alert in [0., 3.] {
            let mut g = Game::default();
            g.player.pos = V2::new(0., -20.);
            g.player.yaw = 0.;
            g.animals.retain(|a| a.id == 0);
            g.animals[0].pos = g.player.pos + V2::new(0., 2.8);
            g.animals[0].home = g.animals[0].pos;
            g.animals[0].alert = alert;
            g.update(
                1. / 60.,
                Control {
                    stalk: true,
                    attack: true,
                    ..Default::default()
                },
                &world,
            );
            for _ in 0..30 {
                g.update(
                    1. / 60.,
                    Control {
                        stalk: true,
                        ..Default::default()
                    },
                    &world,
                );
            }
            assert_eq!(g.animals[0].health, 0., "alert {alert}");
            assert_eq!(g.stats.hunts, 1);
            assert_eq!(g.animals[0].food, 1);
            assert_eq!(
                g.chapter, 0,
                "the hunt still needs collecting, eating and returning"
            );
        }
    }
    #[test]
    fn a_new_player_can_catch_the_startled_opening_gazelle_without_sprinting() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.animals.retain(|a| a.id == 0);
        g.animals[0].alert = 6.;
        g.player.pos = g.animals[0].pos + V2::new(0., 9.);
        g.player.yaw = V2::new(0., -1.).angle();
        for _ in 0..8 * 60 {
            let delta = g.animals[0].pos - g.player.pos;
            g.update(
                1. / 60.,
                Control {
                    movement: delta.unit(),
                    attack: delta.len() < 3.65,
                    ..Default::default()
                },
                &world,
            );
            if !g.animals[0].alive() {
                break;
            }
        }
        assert_eq!(g.stats.hunts, 1);
        assert_eq!(g.animals[0].food, 1);
        assert_eq!(g.chapter, 0);
    }
    #[test]
    fn opening_prey_health_applies_to_saved_and_respawned_targets_only() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        assert_eq!((g.animals[0].health, g.animals[1].health), (26., 34.));
        g.animals[0].health = 34.;
        g.sync_story();
        assert_eq!(g.animals[0].health, 26.);
        g.animals[0].health = 12.;
        g.sync_story();
        assert_eq!(g.animals[0].health, 12.);
        g.animals[0].health = 0.;
        g.animals[0].corpse = 0.;
        g.animals[0].respawn = 0.;
        g.update_animals(0.05, &world);
        assert_eq!(g.animals[0].health, 26.);
        g.chapter = 1;
        g.animals[0].health = 34.;
        g.sync_story();
        assert_eq!(g.animals[0].health, 34.);
    }
    #[test]
    fn spring_gazelle_can_be_targeted_and_hunted_without_gating_the_retreat() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 16;
        g.campaign.food_missions_done = 7;
        g.sync_story();
        g.campaign.steps = 3;
        g.animals.clear();
        g.ensure_spring_herd();
        let target = g.animals[0].pos;
        g.animals[0].health = 1.;
        g.player.pos = target + V2::new(0., -2.5);
        g.player.yaw = 0.;
        g.update(
            0.04,
            Control {
                attack: true,
                stalk: true,
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.target, Some(96));
        for _ in 0..10 {
            g.update(
                0.04,
                Control {
                    stalk: true,
                    ..Default::default()
                },
                &world,
            );
        }
        let gazelle = g.animals.iter().find(|a| a.id == 96).unwrap();
        assert!(!gazelle.alive() && gazelle.food == 1);
        assert_eq!(
            g.chapter, 16,
            "an uncollected kill cannot finish the ambush"
        );
    }

    #[test]
    fn standoff_gazelles_watch_the_player_without_fearing_the_escort() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 19;
        g.animals.clear();
        g.ensure_spring_herd();
        let bank = g.animals[0].pos;
        g.player.pos = bank + V2::new(0., 22.);
        g.pride.recruited = true;
        g.pride.pos = bank + V2::new(0., 1.);
        g.update_animals(0.05, &world);
        assert_eq!(g.animals[0].alert, 0.);
        g.chapter = 20;
        g.update_animals(0.05, &world);
        assert!(g.animals[0].alert > 0.);
        g.chapter = 19;
        g.animals[0].alert = 0.;
        g.player.pos = g.animals[0].pos + V2::new(0., 1.);
        g.update_animals(0.05, &world);
        assert!(g.animals[0].alert > 0.);
    }

    #[test]
    fn bite_only_lands_on_closure_and_checks_current_reach() {
        let world = World::new();
        let mut g = Game::default();
        g.player.pos = V2::default();
        g.animals = vec![Animal::new(0, Species::Hyena, V2::new(0., 2.8), 0.)];
        g.animals[0].windup = 0.7;
        g.update(
            0.04,
            Control {
                attack: true,
                ..Default::default()
            },
            &world,
        );
        assert!(g.events.contains(&Event::Attack));
        let mut escaped = g.clone();
        escaped.animals[0].pos.z += 8.;
        for game in [&mut g, &mut escaped] {
            for _ in 0..4 {
                game.update(0.04, Control::default(), &world);
                assert!(!game.events.contains(&Event::Hit));
            }
            game.update(0.04, Control::default(), &world);
        }
        assert!(g.events.contains(&Event::Hit));
        assert!(!escaped.events.contains(&Event::Hit));
        let hp = g.animals[0].health;
        for _ in 0..7 {
            g.update(0.04, Control::default(), &world);
            assert_eq!(g.animals[0].health, hp);
        }
    }
    #[test]
    fn hits_apply_stun_knockback_and_interrupt_windups() {
        let world = World::new();
        let mut g = Game::default();
        g.animals = vec![Animal::new(0, Species::Hyena, V2::new(0., 3.), 0.)];
        g.player.pos = V2::default();
        g.player.yaw = 0.;
        g.animals[0].windup = 0.7;
        let start = g.animals[0].pos;
        g.bite_contact(&world);
        assert!(g.animals[0].stun > 0.);
        assert_eq!(g.animals[0].windup, 0.);
        assert!(g.animals[0].knock.len() > 1.);
        for _ in 0..12 {
            g.update(1. / 60., Control::default(), &world);
        }
        assert!(
            g.animals[0].pos.dist(start) > 0.5,
            "knockback shoves the animal"
        );

        // The boss keeps a shorter stagger so its charge remains threatening.
        let mut boss = Game::default();
        boss.chapter = BOSS_CHAPTER;
        boss.animals = vec![Animal::new(1, Species::Rival, V2::new(0., 3.), 0.)];
        boss.player.pos = V2::default();
        boss.bite_contact(&world);
        assert!(boss.animals[0].stun > 0. && boss.animals[0].stun < 0.4);
    }
    #[test]
    fn full_status_matches_the_reason_for_refusing_another_meal() {
        for (health_gap, full) in [(0., true), (1., false), (12., false), (25., false)] {
            let mut g = Game::default();
            g.player.health = g.player.max_health() - health_gap;
            g.pride.stores = 3;
            assert_eq!(g.is_full(), full);
            assert_eq!(g.full_label(), full);
            assert_eq!(g.eat(), !full);
            assert_eq!(g.pride.stores, if full { 3 } else { 2 });
        }
    }

    #[test]
    fn full_state_requires_capped_health_and_not_hungry() {
        for hunger in [0., 24.9, 25., 36., 99., 100.] {
            for health_gap in [0., 1., 25.] {
                let mut g = Game::default();
                g.player.hunger = hunger;
                g.player.health = g.player.max_health() - health_gap;
                assert_eq!(g.is_full(), health_gap == 0.);
                assert_eq!(
                    g.full_label(),
                    health_gap == 0. && hunger >= HUNGRY_THRESHOLD
                );
            }
        }
    }

    #[test]
    fn full_label_tracks_health_cap_regardless_of_stores() {
        let mut g = Game::default();
        g.pride.stores = 2;
        g.player.health = g.player.max_health() - 12.;
        assert!(!g.full_label());
        assert!(g.eat());
        assert!(g.is_full());
        assert!(g.full_label());

        g.pride.stores = 0;
        assert!(g.full_label());
        assert!(!g.eat());
    }

    #[test]
    fn meals_can_be_eaten_continuously_until_health_is_full() {
        let mut g = Game::default();
        g.pride.stores = 3;
        g.player.health = g.player.max_health() - 24.;
        assert!(!g.is_full());
        assert!(g.eat());
        assert_eq!(g.player.health, g.player.max_health() - 12.);
        assert!(g.eat());
        assert_eq!(g.player.health, g.player.max_health());
        assert!(g.is_full());
        assert_eq!(g.pride.stores, 1);
        // A third portion is refused even though food remains.
        assert!(!g.eat());
        assert_eq!(g.pride.stores, 1);
    }

    #[test]
    fn eating_is_blocked_while_an_enemy_threatens_the_player() {
        let mut g = Game::default();
        g.chapter = 24;
        g.animals.clear();
        g.pride.stores = 2;
        g.player.health = g.player.max_health() - 20.;
        let mut enemy = Animal::new(1, Species::Hyena, g.player.pos + V2::new(0., 6.), 0.);
        enemy.alert = 1.;
        g.animals.push(enemy);
        assert!(g.in_combat());
        assert_eq!(g.meal_block_reason().unwrap().1, "战斗中无法进食。");
        assert!(!g.eat());
        assert_eq!(g.pride.stores, 2);
        assert_eq!(g.player.health, g.player.max_health() - 20.);
    }

    #[test]
    fn alerted_animal_beyond_the_combat_radius_does_not_block_a_meal() {
        let mut g = Game::default();
        g.animals.clear();
        g.pride.stores = 2;
        g.player.health = g.player.max_health() - 20.;
        let mut enemy = Animal::new(10, Species::Buffalo, g.player.pos + V2::new(0., 16.), 0.);
        enemy.alert = 4.;
        g.animals.push(enemy);
        assert!(!g.in_combat());
        assert!(g.eat());
        assert_eq!(g.pride.stores, 1);
    }

    #[test]
    fn status_tag_follows_combat_stalking_hungry_full_priority() {
        let mut g = Game::default();
        g.chapter = 24;
        g.animals.clear();
        g.pride.stores = 2;
        let gap_health = |g: &mut Game| g.player.health = g.player.max_health() - 20.;
        let full_health = |g: &mut Game| g.player.health = g.player.max_health();

        // Nothing active: no tag.
        gap_health(&mut g);
        g.player.hunger = 50.;
        g.player.stalking = false;
        assert_eq!(g.status_tag(), None);

        // Low hunger only.
        g.player.hunger = 10.;
        assert_eq!(g.status_tag(), Some(StatusTag::Hungry));

        // Full health wins over a high hunger value.
        full_health(&mut g);
        g.player.hunger = 90.;
        assert_eq!(g.status_tag(), Some(StatusTag::Full));

        // Hunger still shows at full health and a meal can be taken.
        g.player.hunger = 10.;
        assert_eq!(g.status_tag(), Some(StatusTag::Hungry));

        // Stalking beats hunger and full.
        gap_health(&mut g);
        g.player.hunger = 10.;
        g.player.stalking = true;
        assert_eq!(g.status_tag(), Some(StatusTag::Stalking));
        full_health(&mut g);
        assert_eq!(g.status_tag(), Some(StatusTag::Stalking));

        // Combat beats stalking, hunger and full.
        let mut enemy = Animal::new(11, Species::Hyena, g.player.pos + V2::new(0., 6.), 0.);
        enemy.alert = 1.;
        g.animals.push(enemy);
        assert_eq!(g.status_tag(), Some(StatusTag::Combat));
        g.player.stalking = false;
        assert_eq!(g.status_tag(), Some(StatusTag::Combat));
    }

    #[test]
    fn hungry_lion_eats_at_full_health_until_hunger_is_restored() {
        let mut g = Game::default();
        g.pride.stores = 2;
        g.player.health = g.player.max_health();
        g.player.hunger = 10.;
        assert!(g.is_full());
        assert_eq!(g.status_tag(), Some(StatusTag::Hungry));

        assert!(g.eat());
        assert_eq!(g.player.health, g.player.max_health());
        assert!(g.player.hunger >= HUNGRY_THRESHOLD);
        assert_eq!(g.pride.stores, 1);
        assert_eq!(g.status_tag(), Some(StatusTag::Full));

        // Health is full and hunger is no longer low: the next meal is refused.
        assert!(!g.eat());
        assert_eq!(g.pride.stores, 1);
    }

    #[test]
    fn meal_refusal_matches_health_and_stores_without_a_cooldown() {
        for hunger in [0., 24.9, 36., 98.9, 99., 100.] {
            for stores in [0, 1, 3] {
                for health_gap in [0., 25.] {
                    let mut g = Game::default();
                    g.player.hunger = hunger;
                    g.player.health = g.player.max_health() - health_gap;
                    g.pride.stores = stores;
                    let label = g.full_label();
                    let ate = g.eat();
                    let needs_meal = health_gap > 0. || hunger < HUNGRY_THRESHOLD;
                    assert_eq!(label, health_gap == 0. && hunger >= HUNGRY_THRESHOLD);
                    assert_eq!(ate, stores > 0 && needs_meal);
                    assert_eq!(g.pride.stores, stores - u32::from(ate));
                }
            }
        }
    }
    #[test]
    fn low_hunger_slows_stamina_recovery() {
        let world = World::new();
        let mut hungry = Game::default();
        hungry.player.stamina = 50.;
        hungry.player.hunger = 10.;
        let mut fed = Game::default();
        fed.player.stamina = 50.;
        fed.player.hunger = 80.;
        for _ in 0..30 {
            hungry.update(1. / 60., Control::default(), &world);
            fed.update(1. / 60., Control::default(), &world);
        }
        assert!(hungry.player.stamina < fed.player.stamina);
    }
    #[test]
    fn boss_windup_survives_bite_and_roar_even_at_low_health() {
        let mut g = Game::default();
        g.chapter = BOSS_CHAPTER;
        g.player.pos = V2::new(0., -40.);
        g.animals = vec![Animal::new(1, Species::Rival, V2::new(0., -36.), 3.14)];
        g.animals[0].windup = 0.8;
        g.bite_contact(&World::new());
        assert_eq!(g.animals[0].windup, 0.8);
        assert_eq!(g.animals[0].stun, 0.);
        assert!(g.animals[0].health < Species::Rival.health());
        g.animals[0].health = 30.;
        let alert = g.animals[0].alert;
        g.roar();
        assert_eq!(g.animals[0].windup, 0.8);
        assert_eq!(g.animals[0].cooldown, 0.);
        assert_eq!(g.animals[0].alert, alert);
    }
    #[test]
    fn immediate_dodge_protects_the_frame_the_button_is_pressed() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        g.player.pos = V2::new(0., -28.);
        g.animals = vec![Animal::new(0, Species::Hyena, V2::new(0., -25.), 3.14)];
        g.animals[0].windup = 0.01;
        g.update(
            1. / 60.,
            Control {
                dodge: true,
                movement: V2::new(1., 0.),
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.player.health, 100.);
        assert!(g.player.evade > 0. && g.player.jump < 0.7);
        assert!(g.player.pos.x > 4.5 / 60.);
    }

    #[test]
    fn jump_save_restores_preparation_and_cannot_turn_into_an_air_dodge() {
        let arena = World::with_solids(vec![]);
        for hz in [20, 32, 60, 120] {
            let dt = 1. / hz as f32;
            let mut g = Game::default();
            g.animals.clear();
            g.player.pos = V2::new(0., -40.);
            let start = g.player.pos;
            g.update(
                dt,
                Control {
                    jump: true,
                    movement: V2::new(0., 1.),
                    ..Default::default()
                },
                &arena,
            );
            assert!(g.player.jump_prepare > 0. && g.validate());
            g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            for _ in 0..(hz as f32 * 0.74) as u32 {
                g.update(
                    dt,
                    Control {
                        dodge: true,
                        jump: true,
                        attack: true,
                        ..Default::default()
                    },
                    &arena,
                );
                assert_eq!(g.player.evade, 0.);
                assert_eq!(g.player.dodge_remaining, 0.);
                assert_eq!(g.stats.dodges, 0);
                assert_eq!(g.stats.jumps, 1);
                assert!(g.validate());
            }
            for _ in 0..hz {
                g.update(dt, Control::default(), &arena);
            }
            assert!((g.player.pos.dist(start) - 2.4).abs() < 0.001);
            assert_eq!(g.player.jump, 0.);
            assert!(g.player.jump_direction.is_none());
        }
    }

    #[test]
    fn sustained_walk_into_a_rock_steps_clear_and_releasing_stops_recovery() {
        let world = World::with_solids(vec![Solid {
            pos: V2::new(0., -38.),
            radius: 0.9,
            top: 2.,
        }]);
        let mut game = Game::default();
        game.animals.clear();
        game.player.yaw = 0.;
        game.player.pos = world.resolve_body(V2::new(0., -40.), 0., Body::LION);
        let start = game.player.pos;
        let dt = 1. / 60.;
        let mut released = false;
        for _ in 0..120 {
            let before = game.player.pos;
            game.update(
                dt,
                Control {
                    movement: V2::new(0., 1.),
                    ..Default::default()
                },
                &world,
            );
            assert!(world.body_clear(game.player.pos, game.player.yaw, Body::LION));
            if (game.player.pos.x - start.x).abs() > 0.09 {
                assert!(game.player.pos.dist(before) <= 0.041);
                released = true;
                break;
            }
        }
        assert!(released, "lion stayed pinned against the rock");
        let released_pos = game.player.pos;
        for _ in 0..60 {
            game.update(dt, Control::default(), &world);
        }
        assert!(game.player.pos.dist(released_pos) < 0.001);
    }

    #[test]
    fn a_rock_blocks_melee_for_both_sides() {
        let rock = Solid {
            pos: V2::new(0., -22.),
            radius: 0.25,
            top: 1.8,
        };
        let world = World::with_solids(vec![rock]);
        let mut g = Game::new(1);
        g.player.pos = rock.pos + V2::new(-2.19, 0.);
        g.player.yaw = std::f32::consts::FRAC_PI_2;
        g.animals = vec![Animal::new(
            50,
            Species::Hyena,
            rock.pos + V2::new(1.83, 0.),
            -std::f32::consts::FRAC_PI_2,
        )];
        g.animals[0].windup = 0.01;
        let mut open = g.clone();
        open.player.pos.z += 1.2;
        let mut attack = g.clone();
        attack.update(
            1. / 60.,
            Control {
                attack: true,
                ..Default::default()
            },
            &world,
        );
        attack.bite_contact(&world);
        assert_eq!(attack.target, None);
        assert_eq!(attack.animals[0].health, Species::Hyena.health());
        assert_eq!(attack.player.health, 100.);
        // A clear swing from the flank reaches the same target.
        open.bite_contact(&world);
        assert!(open.animals[0].health < Species::Hyena.health());
        // The hostile strike also lands when both fighters are clear of cover.
        g.player.pos.z += 1.;
        g.animals[0].pos.z += 1.;
        g.update(1. / 60., Control::default(), &world);
        assert!(g.player.health < 100.);
    }
    #[test]
    fn objective_tracks_required_food_and_hides_after_the_story() {
        let mut g = Game::default();
        g.chapter = 0;
        g.animals[0].health = 0.;
        g.animals[0].food = 3;
        g.animals[0].corpse = 20.;
        assert_eq!(g.objective_pos(), g.animals[0].pos);
        g.pride.stores = 2;
        g.campaign.steps = 1;
        assert_eq!(g.objective_pos(), g.player.pos);
        g.campaign.steps = 3;
        assert_eq!(g.objective_pos(), CAMP);
        g.chapter = CHAPTERS.len();
        assert!(g.objective().is_none());
    }
    #[test]
    fn animal_bodies_separate_from_player_and_each_other() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        g.player.pos = V2::new(0., -25.);
        g.animals = vec![
            Animal::new(0, Species::Hyena, g.player.pos, 0.),
            Animal::new(1, Species::Buffalo, g.player.pos + V2::new(0.3, 0.2), 1.57),
        ];
        for _ in 0..120 {
            g.separate_bodies(&world);
        }
        for a in &g.animals {
            assert!(
                body_contact(
                    (a.pos, a.yaw, a.species.body()),
                    (g.player.pos, g.player.yaw, Body::LION)
                )
                .1 < 0.01
            );
        }
        let a = &g.animals[0];
        let b = &g.animals[1];
        assert!(
            body_contact(
                (a.pos, a.yaw, a.species.body()),
                (b.pos, b.yaw, b.species.body())
            )
            .1 < 0.01
        );
    }
    #[test]
    fn crowding_at_a_locked_ridge_separates_without_crossing_it() {
        let world = World::with_solids(vec![]);
        let access = Access::for_chapter(0);
        for (player, prey) in [
            (
                V2::new(access.east_at(0.) - 1.1, 0.),
                V2::new(access.east_at(0.) - 0.52, 0.),
            ),
            (
                V2::new(0., access.north_at(0.) + 2.8),
                V2::new(0.15, access.north_at(0.15) + 1.45),
            ),
        ] {
            let mut g = Game::default();
            g.player.pos = access.constrain_body(player, g.player.yaw, Body::LION);
            g.animals = vec![Animal::new(0, Species::Zebra, prey, 0.)];
            g.animals[0].pos = access.constrain_body(prey, 0., Species::Zebra.body());
            g.animals[0].home = g.animals[0].pos;
            let overlap = |g: &Game| {
                let a = &g.animals[0];
                body_contact(
                    (a.pos, a.yaw, a.species.body()),
                    (g.player.pos, g.player.yaw, Body::LION),
                )
                .1
            };
            assert!(overlap(&g) > 0.2);
            for _ in 0..120 {
                g.separate_bodies(&world);
            }
            let a = &g.animals[0];
            let access = g.access();
            for (pos, yaw, body) in [
                (a.pos, a.yaw, a.species.body()),
                (g.player.pos, g.player.yaw, Body::LION),
            ] {
                assert!(
                    access.body_clear(pos, yaw, body),
                    "body crossed the locked ridge at {pos:?}"
                );
            }
            assert!(overlap(&g) < 0.01);
        }
    }

    #[test]
    fn sena_and_player_stay_inside_when_squeezed_at_the_locked_ridge() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.chapter = 5;
        g.pride.recruited = true;
        let access = g.access();
        g.player.pos = V2::new(access.east_at(0.) - 1.25, 0.);
        g.pride.pos = V2::new(access.east_at(0.) - 0.68 * 0.86, 0.);
        g.pride.yaw = 0.;
        g.animals.clear();
        for _ in 0..120 {
            g.separate_bodies(&world);
        }
        let companion = Body::LION.scaled(0.86);
        assert!(access.body_clear(g.pride.pos, g.pride.yaw, companion));
        assert!(access.body_clear(g.player.pos, g.player.yaw, Body::LION));
        assert!(
            body_contact(
                (g.pride.pos, g.pride.yaw, companion),
                (g.player.pos, g.player.yaw, Body::LION)
            )
            .1 < 0.01
        );
    }

    #[test]
    fn cooperative_hunt_records_senas_participation() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        g.player.pos = V2::new(0., -20.);
        g.pride.pos = V2::new(0., -15.);
        g.pride.recruited = true;
        g.pride.command = Duty::Hunt;
        g.animals = vec![Animal::new(0, Species::Gazelle, V2::new(0., -14.), 0.)];
        g.animals[0].alert = 3.;
        g.update_pride(1. / 60., &world);
        assert!(g.animals[0].sena_hit);
        assert!(g.work_paused());
        g.collect_food(1);
        g.update_pride(1. / 60., &world);
        assert!(g.animals[0].sena_hit);
        g.hurt_animal(0, 100.);
        assert_eq!(g.stats.cooperative_hunts, 1);
    }

    #[test]
    fn every_recruited_hunter_can_assist_and_keeps_state_on_reload() {
        let world = World::with_solids(vec![]);
        for member in 1..4 {
            let mut g = Game::default();
            g.chapter = 24;
            g.campaign.nara_joined = true;
            g.campaign.sisters_joined = true;
            g.pride.stores = 12;
            g.player.pos = V2::new(0., -40.);
            assert!(g.assign_duty(member, Duty::Hunt));
            let c = &mut g.pride.companions[member - 1];
            c.pos = V2::new(0., -35.);
            g.animals = vec![Animal::new(0, Species::Gazelle, V2::new(0., -34.), 0.)];
            g.animals[0].alert = 3.;
            g.update_pride(1. / 60., &world);
            assert!(g.animals[0].sena_hit, "member {member}");
            assert!(g.pride.companions[member - 1].cooldown > 0.);
            g.hurt_animal(0, 100.);
            assert_eq!(g.stats.cooperative_hunts, 1);
            let data = crate::save::SaveData {
                game: Some(g.clone()),
                ..Default::default()
            };
            let loaded = crate::save::SaveData::decode(&serde_json::to_vec(&data).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert_eq!(loaded.duty(member), Duty::Hunt);
            assert_eq!(
                loaded.pride.companions[member - 1].pos,
                g.pride.companions[member - 1].pos
            );
            let mut old = serde_json::to_value(data).unwrap();
            old["game"]["pride"]
                .as_object_mut()
                .unwrap()
                .remove("companions");
            let loaded = crate::save::SaveData::decode(&serde_json::to_vec(&old).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert_eq!(loaded.pride.companions[member - 1].health, 120.);
        }
    }

    #[test]
    fn hunting_excludes_absent_busy_starving_and_injured_companions() {
        let world = World::with_solids(vec![]);
        for (chapter, stores, health) in
            [(0, 12, 120.), (11, 12, 120.), (18, 0, 120.), (18, 12, 10.)]
        {
            let mut g = Game::default();
            g.chapter = chapter;
            g.pride.stores = stores;
            g.player.pos = V2::new(0., -40.);
            g.pride.home_duties[0] = Duty::Hunt;
            g.pride.companions[0].pos = V2::new(0., -35.);
            g.pride.companions[0].health = health;
            g.animals = vec![Animal::new(0, Species::Gazelle, V2::new(0., -34.), 0.)];
            g.animals[0].alert = 3.;
            g.update_pride(1. / 60., &world);
            assert!(
                !g.animals[0].sena_hit,
                "chapter {chapter}, stores {stores}, health {health}"
            );
        }
    }

    #[test]
    fn new_companions_respect_locked_ridges_when_bodies_push_them() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = OPEN_SLOPE;
        g.pride.stores = 12;
        g.assign_duty(1, Duty::Hunt);
        g.player.pos = V2::new(0., SOUTH_SLOPE + 2.);
        g.pride.companions[0].pos = g.player.pos;
        for _ in 0..90 {
            g.update(
                1. / 60.,
                Control {
                    movement: V2::new(0., -1.),
                    ..Default::default()
                },
                &world,
            );
            let c = &g.pride.companions[0];
            assert!(g.access().contains(c.pos));
            assert!(world.body_clear(c.pos, c.yaw, Body::LION.scaled(Companion::scale(1))));
        }
    }

    #[test]
    fn ambush_zebra_stays_near_the_hunting_ground_when_repeatedly_spooked() {
        let world = World::new();
        for chapter in [4, 18] {
            let home = if chapter == 4 {
                AMBUSH_ZEBRA
            } else {
                SPRING_ZEBRA
            };
            let mut furthest = 0_f32;
            for heading in 0..8 {
                let mut g = Game::default();
                g.chapter = chapter;
                g.animals = vec![Animal::new(AMBUSH_ID, Species::Zebra, home, 0.)];
                let rear = V2::from_angle(heading as f32 * std::f32::consts::FRAC_PI_4) * -6.;
                for _ in 0..1800 {
                    g.player.pos = g.animals[0].pos + rear;
                    g.update_animals(1. / 60., &world);
                    furthest = furthest.max(g.animals[0].pos.dist(home));
                }
            }
            assert!(
                furthest <= 18.01,
                "chapter {}: zebra escaped {furthest:.1}m",
                chapter + 1
            );
            assert!(furthest > 5., "the zebra must still flee when startled");
            println!(
                "chapter {}: repeatedly spooked zebra stayed within {furthest:.2}m",
                chapter + 1
            );
        }
    }
    #[test]
    fn a_distant_saved_ambush_zebra_returns_without_losing_wounds_or_progress() {
        let world = World::new();
        for chapter in [4, 18] {
            let mut g = Game::default();
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            let home = g.ambush_zebra().unwrap().1.home;
            let mut zebra = Animal::new(AMBUSH_ID, Species::Zebra, home, 0.);
            zebra.pos = home + V2::new(45., 22.);
            zebra.health = 31.;
            zebra.alert = 6.;
            zebra.sena_hit = true;
            g.animals = vec![zebra];
            g.player.pos = home + V2::new(-10., 0.);
            g.campaign.steps = 7;
            let saved = crate::save::SaveData {
                game: Some(g),
                ..Default::default()
            };
            let mut saved = serde_json::to_value(saved).unwrap();
            saved["game"]["animals"][0]
                .as_object_mut()
                .unwrap()
                .remove("ambush_returning");
            let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                .unwrap()
                .game
                .unwrap();
            for _ in 0..2400 {
                g.update_animals(1. / 60., &world);
            }
            let zebra = g.ambush_zebra().unwrap().1;
            assert!(
                zebra.pos.dist(home) < 18.,
                "chapter {}: distant zebra did not return: {:?}",
                chapter + 1,
                zebra.pos
            );
            assert_eq!(zebra.health, 31.);
            assert!(zebra.sena_hit);
            assert_eq!(g.campaign.steps, 7);
            assert_eq!(g.objective_pos(), zebra.pos);
            // A resumed hunt must still accept a real pounce and collection.
            let mut g = g;
            g.campaign.scenes_seen = u32::from(u16::MAX);
            g.campaign.food_missions_done = 7;
            g.campaign.nara_joined = chapter == 18;
            g.campaign.sisters_joined = chapter == 18;
            g.pride.stores = 12;
            g.wild.next_event = 600.;
            g.wild.raid_checked = true;
            g.player.pos = g.animals[0].pos + V2::new(0., -5.);
            let hunts = g.stats.hunts;
            for _ in 0..1800 {
                let zebra = g.ambush_zebra().unwrap().1;
                if !zebra.alive() {
                    break;
                }
                let delta = zebra.pos - g.player.pos;
                g.update(
                    1. / 60.,
                    Control {
                        movement: delta.unit(),
                        attack: delta.len() < 3.5,
                        ..Control::default()
                    },
                    &world,
                );
            }
            assert!(!g.ambush_zebra().unwrap().1.alive());
            assert_eq!(g.stats.hunts, hunts + 1);
            for _ in 0..60 {
                g.update(1. / 60., Control::default(), &world);
            }
            g.player.pos = g.ambush_zebra().unwrap().1.pos;
            assert!(
                g.context().1.starts_with("@x@"),
                "{:?}, player {:?}, zebra {:?}",
                g.context(),
                g.player.pos,
                g.ambush_zebra().map(|(_, a)| (a.pos, a.food))
            );
            g.interact();
            g.update(1. / 60., Control::default(), &world);
            assert_eq!(
                g.chapter,
                chapter + 1,
                "recovered catch must finish the chapter: steps {}, progress {:?}, context {:?}, animals {:?}",
                g.campaign.steps,
                g.progress(),
                g.context(),
                g.animals
                    .iter()
                    .filter(|a| a.id == AMBUSH_ID)
                    .map(|a| (a.pos, a.health, a.corpse, a.food))
                    .collect::<Vec<_>>()
            );
        }
    }
    #[test]
    fn startled_ambush_objective_tracks_the_animal_before_the_first_roar() {
        for chapter in [4, 18] {
            let mut g = Game::default();
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            let i = g.ambush_zebra().unwrap().0;
            g.animals[i].arrival = None;
            let pos = g.animals[i].pos;
            assert_eq!(
                g.objective_pos(),
                if chapter == 4 {
                    pos + V2::new(0., -6.)
                } else {
                    pos
                }
            );
            g.animals[i].alert = 6.;
            assert_eq!(g.objective_pos(), pos);
            g.animals[i].alert = 0.;
            g.animals[i].ambush_returning = true;
            assert_eq!(g.objective_pos(), pos);
        }
    }
    #[test]
    fn a_wounded_sena_can_still_finish_the_first_ambush() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = 4;
        g.pride.recruited = true;
        g.player.pos = AMBUSH_APPROACH;
        g.animals.clear();
        for _ in 0..1200 {
            g.update(1. / 60., Control::default(), &world);
            g.pride.health = 5.;
        }
        g.player.pos = AMBUSH_ZEBRA + V2::new(2., -6.);
        for _ in 0..360 {
            g.update(1. / 60., Control::default(), &world);
            g.pride.health = 5.;
            if g.ambush_zebra().is_some_and(|(_, zebra)| zebra.sena_hit) {
                break;
            }
        }
        assert!(
            g.ambush_zebra().is_some_and(|(_, zebra)| zebra.sena_hit),
            "a wounded Sena never joined the ambush"
        );
    }
    #[test]
    fn first_ambush_works_without_food_and_requires_the_players_bite() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = 4;
        g.pride.recruited = true;
        g.player.pos = AMBUSH_APPROACH;
        g.animals.clear();
        for _ in 0..1200 {
            g.update(1. / 60., Control::default(), &world);
        }
        let (_, zebra) = g.ambush_zebra().unwrap();
        assert_eq!(zebra.health, Species::Zebra.health());
        assert!(
            g.pride.pos.dist(AMBUSH_FLANK) <= 1.5,
            "Sena stopped at {:?}",
            g.pride.pos
        );

        // Spook the zebra into Sena's lane without attacking it.
        g.player.pos = AMBUSH_ZEBRA + V2::new(2., -6.);
        for _ in 0..360 {
            g.update(1. / 60., Control::default(), &world);
            if g.ambush_zebra().is_some_and(|(_, zebra)| zebra.sena_hit) {
                break;
            }
        }
        let (_, zebra) = g.ambush_zebra().unwrap();
        assert!(zebra.sena_hit && zebra.alive());
        assert_eq!(g.pride.stores, 0);
        assert_eq!(g.stats.cooperative_hunts, 0);
        // Walking and pouncing must still work once Sena has intercepted it,
        // even without the stamina to sprint.
        g.player.stamina = 0.;
        for _ in 0..720 {
            let Some((_, zebra)) = g.ambush_zebra() else {
                break;
            };
            let delta = zebra.pos - g.player.pos;
            g.update(
                1. / 60.,
                Control {
                    movement: delta.unit(),
                    attack: delta.len() < 3.5,
                    ..Control::default()
                },
                &world,
            );
        }
        assert_eq!(
            g.chapter,
            4,
            "player at {:?}, zebra at {:?}, nearest obstacle {:?}, Sena at {:?}",
            g.player.pos,
            g.ambush_zebra().map(|(_, zebra)| (zebra.pos, zebra.health)),
            world.nearest_gap(g.player.pos),
            g.pride.pos
        );
        assert_eq!(g.stats.cooperative_hunts, 1);
    }

    #[test]
    fn a_solo_ambush_catch_waits_for_collection_instead_of_respawning() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = 4;
        g.pride.recruited = true;
        g.player.pos = AMBUSH_APPROACH;
        g.sync_story();
        let (i, _) = g.ambush_zebra().unwrap();
        g.hurt_animal(i, Species::Zebra.health());
        for _ in 0..2160 {
            g.update(1. / 60., Control::default(), &world);
        }
        let (_, zebra) = g.ambush_zebra().unwrap();
        assert!(!zebra.alive() && !zebra.sena_hit);
        assert!(zebra.corpse > 0. && zebra.food > 0);
        g.player.pos = zebra.pos;
        g.interact();
        g.update(1. / 60., Control::default(), &world);
        assert_eq!(g.chapter, 5);
        assert_eq!(g.stats.cooperative_hunts, 0);
    }
}
