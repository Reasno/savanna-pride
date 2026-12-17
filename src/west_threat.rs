//! Physical evidence of the male intruding into the western hunting ground.
use crate::{
    campaign::HuntTarget,
    content::*,
    game::{Animal, Game, Species},
    math::V2,
};

pub const INTRUDER_KILL_ID: u32 = 163;
pub const WEST_SCENT_TRAIL: [V2; 3] = [WEST_BOUNDARY, V2::new(-33., 0.), V2::new(-37., -7.)];
pub const WEST_THREAT: V2 = WEST_SCENT_TRAIL[2];

impl Game {
    pub fn intruder_kill_species(&self) -> Species {
        match self.campaign.hunt_target {
            HuntTarget::Giraffe => Species::Elephant,
            _ => Species::Giraffe,
        }
    }

    pub(crate) fn restore_intruder_kill(&mut self) {
        if self.chapter != 12 || self.animals.iter().any(|a| a.id == INTRUDER_KILL_ID) {
            return;
        }
        let mut body = Animal::new(
            INTRUDER_KILL_ID,
            self.intruder_kill_species(),
            WEST_THREAT + V2::new(0., -3.),
            2.,
        );
        body.health = 0.;
        body.food = 0;
        body.corpse = 180.;
        body.yaw = 1.2;
        self.animals.push(body);
        self.save_due = true;
    }

    pub fn west_threat_story(&self, chapter: usize, page: usize) -> Option<Text> {
        if chapter != 12 {
            return None;
        }
        Some(match page {
            1 if self.intruder_kill_species() == Species::Elephant => Text(
                "An elephant lies in the flattened grass, its trunk still. Earlier you brought down a giraffe with your companions. This great body is not your kill. Deep claw marks score the earth beside it.",
                "一头大象倒在伏草里，长鼻一动不动。你和同伴先前合力猎下的是长颈鹿，眼前这具庞大的尸体不属于你们。泥土里还留着深深的爪痕。",
            ),
            3 if self.discoveries[4] => self.exploration_story(12, 3)?,
            _ => *STORY_SCENES
                .iter()
                .find(|scene| scene.chapter == 12)?
                .lines
                .get(page)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{save::SaveData, world::World};

    #[test]
    fn intruder_kill_matches_the_other_hunt_and_survives_inspection_reload() {
        for (hunt, species, name) in [
            (HuntTarget::Elephant, Species::Giraffe, "长颈鹿"),
            (HuntTarget::Giraffe, Species::Elephant, "大象"),
        ] {
            let mut g = Game::new(1);
            g.chapter = 12;
            g.campaign.hunt_target = hunt;
            g.player.pos = WEST_THREAT;
            g.sync_story();
            let food = g.pride.stores;
            assert!(g.story_interact());
            let save = SaveData {
                game: Some(g),
                ..Default::default()
            };
            let mut g = SaveData::decode(&serde_json::to_vec(&save).unwrap())
                .unwrap()
                .game
                .unwrap();
            g.update_animals(240., &World::with_solids(vec![]));
            g.sync_story();
            let bodies: Vec<_> = g
                .animals
                .iter()
                .filter(|a| a.id == INTRUDER_KILL_ID)
                .collect();
            assert_eq!(bodies.len(), 1);
            assert_eq!(bodies[0].species, species);
            assert!(!bodies[0].alive() && bodies[0].corpse > 0.);
            assert!(!bodies[0].picked_clean());
            assert!(World::new().body_clear(bodies[0].pos, bodies[0].yaw, species.body()));
            assert_eq!(bodies[0].food, 0);
            assert_eq!(g.pride.stores, food);
            assert!(g.west_threat_story(12, 1).unwrap().1.contains(name));
            assert!(!g.ridge_king_visible());
            for line in 0..6 {
                assert_ne!(g.dialogue_speaker(12, line).1, "赤岩之王");
            }
        }
    }
}
