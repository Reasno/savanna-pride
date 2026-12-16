//! Persistent animal identities and continuous entry, staging and departure.
use crate::{game::*, math::V2, world::*};

// Covers every animal draw radius plus camera lag and the largest body.
pub(crate) const VISIBLE_WILDLIFE_RADIUS: f32 = 66.;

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
        if a.alive()
            && a.departure
                .is_none_or(|to| to.dist(self.player.pos) <= VISIBLE_WILDLIFE_RADIUS + 1.)
        {
            let world = World::new();
            // Leave room for navigation's stopping tolerance beyond every
            // draw radius, so an exiting animal can be removed out of view.
            let to = wildlife_entry_where(
                &world,
                self.player.pos,
                a.pos,
                a.yaw,
                a.species.body(),
                VISIBLE_WILDLIFE_RADIUS + 2.,
                |p| {
                    a.species.predator()
                        || p.dist(crate::content::CAMP) >= a.species.camp_clearance()
                },
            );
            a.arrival = None;
            a.begin_departure(to);
        }
    }
}
