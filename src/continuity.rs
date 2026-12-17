//! Persistent animal identities and continuous entry, staging and departure.
use crate::{game::*, math::V2, world::*};

// Covers every animal draw radius plus camera lag and the largest body.
pub(crate) const VISIBLE_WILDLIFE_RADIUS: f32 = 66.;

/// Departure intent; quest completion, rewards and population archives belong
/// to the caller. The existing serialized travel fields store the chosen route.
#[derive(Clone, Copy)]
pub(crate) enum Departure {
    Walk,
    Flee,
    Disperse(V2),
    Migrate,
}

impl Animal {
    fn needs_departure(&self, observer: V2, intent: Departure) -> bool {
        self.alive()
            && (self
                .departure
                .is_none_or(|to| to.dist(observer) <= VISIBLE_WILDLIFE_RADIUS + 1.)
                || !matches!(intent, Departure::Walk) && !self.final_departure)
    }

    /// Starts a route without moving the body or changing health and rewards.
    pub(crate) fn begin_departure(&mut self, to: V2) {
        self.stop_drinking();
        self.arrival = None;
        self.departure = Some(to);
        self.alert = 0.;
        self.windup = 0.;
        self.charge = 0.;
        self.stun = 0.;
        self.knock = V2::default();
        self.roar_exposure = 0.;
        self.strike_path = None;
        self.story_fleeing = false;
        self.story_returning = false;
        self.navigation = Navigation::default();
    }

    /// Selects a destination beyond all draw radii. Repeated synchronization
    /// preserves a valid route and its navigation progress.
    pub(crate) fn depart(&mut self, world: &World, observer: V2, intent: Departure) {
        if !self.needs_departure(observer, intent) {
            return;
        }
        let running = !matches!(intent, Departure::Walk);
        let (exits, preferred, farthest): (&[V2], V2, bool) = match intent {
            Departure::Walk => (&[], self.pos, false),
            Departure::Flee => (
                &[
                    V2::new(-65., -80.),
                    V2::new(60., -80.),
                    V2::new(-65., 55.),
                    V2::new(65., 55.),
                ],
                self.pos,
                false,
            ),
            Departure::Disperse(toward) => (
                &[
                    V2::new(-68., -10.),
                    V2::new(60., -80.),
                    V2::new(12., 55.),
                    V2::new(-65., 55.),
                    V2::new(65., 55.),
                ],
                toward,
                false,
            ),
            Departure::Migrate => (
                &[
                    V2::new(-70., 60.),
                    V2::new(75., 60.),
                    V2::new(-70., -105.),
                    V2::new(75., -105.),
                ],
                observer,
                true,
            ),
        };
        let allowed = |p: V2| {
            self.species.predator() || p.dist(crate::content::CAMP) >= self.species.camp_clearance()
        };
        let to = exits
            .iter()
            .map(|&p| world.resolve_body(p, self.yaw, self.species.body()))
            .filter(|&p| {
                p.dist(observer) > VISIBLE_WILDLIFE_RADIUS + 2.
                    && world.body_clear(p, self.yaw, self.species.body())
                    && allowed(p)
            })
            .min_by(|a, b| {
                let order = a.dist(preferred).total_cmp(&b.dist(preferred));
                if farthest { order.reverse() } else { order }
            })
            .unwrap_or_else(|| {
                wildlife_entry_where(
                    world,
                    observer,
                    self.pos,
                    self.yaw,
                    self.species.body(),
                    VISIBLE_WILDLIFE_RADIUS + 2.,
                    allowed,
                )
            });
        self.begin_departure(to);
        self.final_departure |= running;
    }

    /// Defeat presentation only; the encounter owns progression and rewards.
    pub(crate) fn flee_defeated(&mut self, world: &World, observer: V2) {
        self.health = self.health.max(1.);
        self.corpse = 0.;
        self.food = 0;
        self.respawn = 0.;
        self.depart(world, observer, Departure::Flee);
    }

    pub(crate) fn departure_finished(&self, observer: V2) -> bool {
        self.departure.is_some()
            && !self.story_fleeing
            && !self.story_returning
            && self.pos.dist(observer) > VISIBLE_WILDLIFE_RADIUS
    }
}

pub(crate) fn unseen_relocation(
    world: &World,
    observer: V2,
    from: V2,
    to: V2,
    yaw: f32,
    body: Body,
) -> Option<V2> {
    if from.dist(observer) <= VISIBLE_WILDLIFE_RADIUS
        || to.dist(observer) <= VISIBLE_WILDLIFE_RADIUS
    {
        return None;
    }
    let safe = world.resolve_body(to, yaw, body);
    (safe.dist(to) < 0.01
        && safe.dist(observer) > VISIBLE_WILDLIFE_RADIUS
        && world.body_clear(safe, yaw, body))
    .then_some(safe)
}

/// New animals enter beyond the largest scene draw radius.
pub(crate) fn wildlife_entry(world: &World, observer: V2, home: V2, yaw: f32, body: Body) -> V2 {
    wildlife_entry_where(
        world,
        observer,
        home,
        yaw,
        body,
        VISIBLE_WILDLIFE_RADIUS,
        |_| true,
    )
}

pub(crate) fn animal_entry(
    world: &World,
    observer: V2,
    home: V2,
    yaw: f32,
    species: Species,
) -> V2 {
    wildlife_entry_where(
        world,
        observer,
        species.camp_target(home),
        yaw,
        species.body(),
        VISIBLE_WILDLIFE_RADIUS,
        |p| species.predator() || p.dist(crate::content::CAMP) >= species.camp_clearance(),
    )
}

fn wildlife_entry_where(
    world: &World,
    observer: V2,
    home: V2,
    yaw: f32,
    body: Body,
    radius: f32,
    allowed: impl Fn(V2) -> bool,
) -> V2 {
    let home = world.resolve_body(home, yaw, body);
    if home.dist(observer) > radius && allowed(home) {
        return home;
    }
    (-7..=7)
        .flat_map(|x| (-7..=7).map(move |z| V2::new(x as f32 * 10., z as f32 * 10.)))
        .filter_map(|p| {
            let p = world.resolve_body(p, yaw, body);
            (p.dist(observer) > radius && world.body_clear(p, yaw, body) && allowed(p)).then_some(p)
        })
        .min_by(|a, b| a.dist(home).total_cmp(&b.dist(home)))
        .unwrap_or(home)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{campaign::*, content::*, save::SaveData};

    #[test]
    fn departure_cancels_combat_and_arrival_without_changing_identity_or_rewards() {
        let world = World::new();
        let observer = V2::new(-32., 9.);
        for intent in [
            Departure::Walk,
            Departure::Flee,
            Departure::Disperse(V2::new(60., -80.)),
            Departure::Migrate,
        ] {
            let mut a = Animal::new(900, Species::Nomad, observer, 0.7);
            a.health = 12.;
            a.arrival = Some(WATER);
            a.alert = 3.;
            a.windup = 1.;
            a.charge = 1.;
            a.stun = 1.;
            a.knock = V2::new(4., 2.);
            a.strike_path = Some((a.pos, a.pos + V2::new(1., 0.)));
            a.roar_exposure = 5.;
            a.story_returning = true;
            let identity = (a.id, a.pos, a.yaw, a.home, a.health, a.food);
            a.depart(&world, observer, intent);
            assert_eq!((a.id, a.pos, a.yaw, a.home, a.health, a.food), identity);
            assert!(!a.active());
            assert!(a.arrival.is_none() && a.strike_path.is_none());
            assert_eq!(
                (a.alert, a.windup, a.charge, a.stun, a.roar_exposure),
                (0., 0., 0., 0., 0.)
            );
            assert_eq!(a.knock, V2::default());
            assert!(!a.story_returning);
            let to = a.departure.unwrap();
            assert!(to.dist(observer) > VISIBLE_WILDLIFE_RADIUS + 2.);
            assert!(world.body_clear(to, a.yaw, a.species.body()));
            let saved = serde_json::to_vec(&a).unwrap();
            a.depart(&world, observer, intent);
            assert_eq!(serde_json::to_vec(&a).unwrap(), saved);
            let restored: Animal = serde_json::from_slice(&saved).unwrap();
            assert_eq!(restored.departure, Some(to));
            assert_eq!(restored.final_departure, a.final_departure);
            assert_eq!(restored.pos, identity.1);
        }
    }

    #[test]
    fn departures_move_continuously_and_finish_out_of_view_for_every_species() {
        let world = World::new();
        for species in [
            Species::Gazelle,
            Species::Zebra,
            Species::Warthog,
            Species::Buffalo,
            Species::Giraffe,
            Species::Elephant,
            Species::Hyena,
            Species::Rival,
            Species::Nomad,
        ] {
            for intent in [Departure::Walk, Departure::Flee, Departure::Migrate] {
                let mut g = Game::new(1);
                // Keep ambient chapter spawns out of this isolated lifecycle.
                g.chapter = 0;
                g.player.pos = V2::new(-32., 9.);
                let mut a = Animal::new(900, species, g.player.pos, 0.);
                a.depart(&world, g.player.pos, intent);
                g.animals = vec![a];
                let mut last = g.player.pos;
                for _ in 0..3600 {
                    g.update_animals(0.05, &world);
                    let Some(a) = g.animals.first() else {
                        assert!(last.dist(g.player.pos) > VISIBLE_WILDLIFE_RADIUS);
                        break;
                    };
                    assert!(
                        a.pos.dist(last) <= species.speed().max(5.4) * 0.05 + 0.02,
                        "{species:?} jumped from {last:?} to {:?}",
                        a.pos
                    );
                    assert!(!a.active());
                    last = a.pos;
                }
                assert!(g.animals.is_empty(), "{species:?} stalled: {:?}", g.animals);
            }
        }
    }

    #[test]
    fn departure_handles_defeat_retargeting_and_visible_boundary() {
        let world = World::new();
        let observer = V2::new(-32., 9.);
        let mut a = Animal::new(900, Species::Nomad, observer, 0.);
        a.health = 0.;
        a.corpse = 30.;
        a.respawn = 120.;
        a.depart(&world, observer, Departure::Walk);
        assert!(a.departure.is_none(), "dismissal cannot revive a corpse");
        a.flee_defeated(&world, observer);
        assert_eq!((a.health, a.corpse, a.respawn, a.food), (1., 0., 0., 0));
        assert!(a.final_departure);
        let to = a.departure.unwrap();
        a.depart(&world, to, Departure::Flee);
        assert!(a.departure.unwrap().dist(to) > VISIBLE_WILDLIFE_RADIUS + 2.);
        assert_eq!(a.pos, observer);
        a.pos = observer + V2::new(VISIBLE_WILDLIFE_RADIUS, 0.);
        assert!(!a.departure_finished(observer));
        a.pos.x += 0.01;
        assert!(a.departure_finished(observer));
        a.story_returning = true;
        assert!(!a.departure_finished(observer));
    }

    #[test]
    fn a_saved_scout_walks_out_of_view_after_the_raid_and_nara_recruitment() {
        let world = World::new();
        for chapter in [6, 7, 8, 9] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.sync_story();
            g.player.pos = CAMP + V2::new(-8., -35.);
            let pos = CAMP + V2::new(0., -35.);
            let mut scout = Animal::new(152, Species::Hyena, pos, 0.);
            scout.begin_departure(pos);
            g.animals = vec![scout];
            let saved = SaveData {
                game: Some(g),
                ..Default::default()
            };
            let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                .unwrap()
                .game
                .unwrap();
            let scout = &g.animals[0];
            assert_eq!(scout.pos, pos);
            assert!(!scout.active());
            assert!(scout.departure.unwrap().dist(g.player.pos) > VISIBLE_WILDLIFE_RADIUS);
            for _ in 0..120 {
                let before = g.animals[0].pos;
                g.update_animals(1. / 60., &world);
                assert!(g.animals[0].pos.dist(before) < 0.2);
            }
            assert!(
                g.animals[0].pos.dist(pos) > 2.,
                "chapter {chapter}: scout remains frozen"
            );
            for _ in 0..2400 {
                g.update_animals(0.05, &world);
                if !g.animals.iter().any(|a| a.id == 152) {
                    break;
                }
            }
            assert!(
                !g.animals.iter().any(|a| a.id == 152),
                "chapter {chapter}: scout never finishes leaving: {:?}",
                g.animals
                    .iter()
                    .map(|a| (a.pos, a.departure, a.speed, a.pos.dist(g.player.pos)))
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn direct_repositioning_requires_both_ends_outside_the_visible_area() {
        let world = World::with_solids(vec![]);
        let observer = V2::new(-60., -50.);
        let from = V2::new(35., 25.);
        let to = V2::new(45., 25.);
        assert_eq!(
            unseen_relocation(&world, observer, from, to, 0., Body::LION),
            Some(to)
        );
        assert!(unseen_relocation(&world, observer, observer, to, 0., Body::LION).is_none());
        assert!(unseen_relocation(&world, observer, from, observer, 0., Body::LION).is_none());
    }

    #[test]
    fn every_chapter_preserves_existing_bodies_and_enters_new_actors_out_of_view() {
        let world = World::new();
        let mut g = Game::new(1);
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.pride.cub = true;
        g.pride.stores = 120;
        g.campaign.food_missions_done = 7;
        g.wild.raid_checked = true;
        g.player.hunger = 100.;
        for chapter in 0..=24 {
            g.chapter = chapter;
            let before = g.clone();
            g.sync_story();
            for a in &g.animals {
                if let Some(old) = before.animals.iter().find(|old| old.id == a.id) {
                    if (old.alive() || old.corpse > 0.)
                        && old.pos.dist(g.player.pos) <= VISIBLE_WILDLIFE_RADIUS
                    {
                        assert_eq!(a.pos, old.pos, "chapter {chapter}, actor {}", a.id);
                    }
                } else if a.alive() {
                    assert!(
                        a.pos.dist(g.player.pos) > 55.,
                        "actor {} appeared in view",
                        a.id
                    );
                }
            }
            assert_eq!(g.pride.pos, before.pride.pos);
            for (a, b) in g.pride.companions.iter().zip(&before.pride.companions) {
                assert_eq!(a.pos, b.pos);
            }
            for _ in 0..90 {
                let before = g.clone();
                g.update(1. / 60., Control::default(), &world);
                for a in &g.animals {
                    if let Some(old) = before.animals.iter().find(|old| old.id == a.id) {
                        if (old.alive() || old.corpse > 0. && !a.alive())
                            && (old.pos.dist(g.player.pos) <= VISIBLE_WILDLIFE_RADIUS
                                || a.pos.dist(g.player.pos) <= VISIBLE_WILDLIFE_RADIUS)
                        {
                            assert!(
                                a.pos.dist(old.pos) < 0.55,
                                "chapter {chapter} actor {} moved {} m",
                                a.id,
                                a.pos.dist(old.pos)
                            );
                        }
                    }
                }
                assert!(g.pride.pos.dist(before.pride.pos) < 0.3);
                for (a, b) in g.pride.companions.iter().zip(&before.pride.companions) {
                    assert!(a.pos.dist(b.pos) < 0.3);
                }
                for (a, b) in g.narrative.actors.iter().zip(&before.narrative.actors) {
                    assert!(a.pos.dist(b.pos) < 0.1, "field actor {:?} jumped", a.role);
                }
            }
            let saved = SaveData {
                game: Some(g.clone()),
                ..Default::default()
            };
            let restored = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                .unwrap()
                .game
                .unwrap();
            for a in &g.animals {
                if let Some(b) = restored.animals.iter().find(|b| b.id == a.id) {
                    assert_eq!(a.pos, b.pos, "reload actor {}", a.id);
                }
            }
            assert_eq!(g.pride.pos, restored.pride.pos);
            for (a, b) in g.narrative.actors.iter().zip(&restored.narrative.actors) {
                assert_eq!(a.pos, b.pos);
            }
        }
    }

    #[test]
    fn all_species_walk_into_a_visible_home_and_retarget_without_relocation() {
        let world = World::new();
        for species in [
            Species::Gazelle,
            Species::Zebra,
            Species::Warthog,
            Species::Buffalo,
            Species::Giraffe,
            Species::Elephant,
            Species::Hyena,
            Species::Rival,
            Species::Nomad,
        ] {
            let mut g = Game::new(1);
            g.chapter = BOSS_CHAPTER;
            g.animals.clear();
            let home = V2::new(-32., 9.);
            g.player.pos = home;
            g.summon_animal(900, species, home, 0.);
            assert!(g.animals[0].pos.dist(home) > 66.);
            let original = g.animals[0].pos;
            g.summon_animal(900, species, home + V2::new(1., 0.), 0.);
            assert_eq!(g.animals[0].pos, original);
            // Keep the observer away from combat while the newcomer travels.
            g.player.pos = V2::new(65., -60.);
            for _ in 0..3600 {
                let before = g.animals[0].pos;
                g.update(1. / 60., Control::default(), &world);
                if before.dist(g.player.pos) <= VISIBLE_WILDLIFE_RADIUS
                    || g.animals[0].pos.dist(g.player.pos) <= VISIBLE_WILDLIFE_RADIUS
                {
                    assert!(g.animals[0].pos.dist(before) < 0.55, "{species:?}");
                }
                if g.animals[0].arrival.is_none() {
                    break;
                }
            }
            assert!(
                g.animals[0].arrival.is_none(),
                "{species:?} entry stalled at {:?}",
                g.animals[0].pos
            );
            let before = g.animals[0].pos;
            g.dismiss_animal(900);
            assert_eq!(g.animals[0].pos, before);
        }
    }

    #[test]
    fn camp_recovery_keeps_every_companion_at_its_actual_position() {
        let world = World::new();
        let mut g = Game::new(1);
        g.pride.recruited = true;
        g.pride.pos = WATER;
        let positions = g.pride.companions.clone().map(|a| a.pos);
        g.player.health = 0.;
        g.retreat = Some(Retreat {
            cause: DefeatCause::Combat,
            meals_lost: 0,
        });
        g.complete_retreat(&world);
        assert_eq!(g.pride.pos, WATER);
        assert_eq!(g.pride.companions.clone().map(|a| a.pos), positions);
    }

    #[test]
    fn rescue_lioness_keeps_her_position_when_the_event_ends_or_changes() {
        use crate::wild::EncounterKind;
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 24;
        g.wild.secured = [true; 3];
        g.wild.dens_seen = [true; 3];
        g.animals.clear();
        g.start_encounter(EncounterKind::Rescue, WATER, &world);
        let original = g.wild.rescue_lioness.as_ref().unwrap().pos;
        assert!(original.dist(g.player.pos) > 55.);
        g.start_encounter(EncounterKind::Rescue, CUB, &world);
        assert_eq!(g.wild.rescue_lioness.as_ref().unwrap().pos, original);
        g.wild.encounter.as_mut().unwrap().seconds = 0.;
        g.update_wild(1. / 60., &world);
        if let Some(a) = &g.wild.rescue_lioness {
            assert!(a.pos.dist(original) < 0.1);
            assert!(a.leaving);
        }
    }
}

impl Game {
    pub(crate) fn summon_animal(&mut self, id: u32, species: Species, home: V2, yaw: f32) {
        let home = species.camp_target(home);
        if let Some(a) = self.animals.iter_mut().find(|a| a.id == id) {
            if a.alive() && a.species == species {
                if a.home.dist(home) > 0.1 || a.departure.is_some() {
                    a.home = home;
                    a.departure = None;
                    a.final_departure = false;
                    a.arrival = Some(home);
                    if !(self.chapter == 19 && matches!(id, 150 | 151))
                        && let Some(pos) = unseen_relocation(
                            &World::new(),
                            self.player.pos,
                            a.pos,
                            home,
                            a.yaw,
                            a.species.body(),
                        )
                    {
                        a.pos = pos;
                        a.arrival = None;
                    }
                    a.navigation = Navigation::default();
                }
                return;
            }
            // A carcass remains in place through its full visible lifetime.
            if a.corpse > 0. && a.pos.dist(self.player.pos) <= VISIBLE_WILDLIFE_RADIUS {
                return;
            }
        }
        let world = World::new();
        let start = animal_entry(&world, self.player.pos, home, yaw, species);
        if start.dist(self.player.pos) <= VISIBLE_WILDLIFE_RADIUS {
            return;
        }
        let home = world.resolve_body(home, yaw, species.body());
        let mut animal = Animal::new(id, species, start, yaw);
        animal.home = home;
        animal.arrival = (start.dist(home) > 0.1).then_some(home);
        if let Some(slot) = self.animals.iter_mut().find(|a| a.id == id) {
            *slot = animal;
        } else {
            self.animals.push(animal);
        }
    }

    pub(crate) fn dismiss_animal(&mut self, id: u32) {
        let Some(a) = self.animals.iter_mut().find(|a| a.id == id) else {
            return;
        };
        if a.needs_departure(self.player.pos, Departure::Walk) {
            a.depart(&World::new(), self.player.pos, Departure::Walk);
        }
    }
}
