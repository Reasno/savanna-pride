//! Decisions made on the last page of an illustrated scene.
use crate::{
    campaign::{HuntTarget, Instinct, WaterPact},
    content::*,
    game::{Game, Species},
};

impl Game {
    pub fn story_choice_pending(&self, chapter: usize) -> bool {
        self.chapter == chapter
            && self.food_mission().is_none()
            && match chapter {
                6 => self.campaign.steps & 1 != 0 && self.campaign.instinct == Instinct::Undecided,
                11 => self.campaign.hunt_target == HuntTarget::Undecided,
                17 => self.campaign.pact == WaterPact::Undecided,
                _ => false,
            }
    }

    pub fn story_choices(chapter: usize) -> Option<[(Text, Text); 2]> {
        Some(match chapter {
            6 => [
                (
                    Text("Restrain claws", "收敛利爪"),
                    Text(
                        "Lower your claws and step back. Let the cub live.",
                        "收住利爪，退开，让幼崽活下来。",
                    ),
                ),
                (
                    Text("Kill the cub", "杀死幼崽"),
                    Text(
                        "Pounce on the cub behind Nara and kill it.",
                        "扑向纳拉身后的幼崽，杀死它。",
                    ),
                ),
            ],
            11 => [
                (
                    Text("Hunt the elephant", "猎杀大象"),
                    Text(
                        "A hard fight against heavy stomps; eight portions.",
                        "迎战重踏，战斗更艰难；猎获八份食物。",
                    ),
                ),
                (
                    Text("Hunt the giraffe", "猎杀长颈鹿"),
                    Text(
                        "Avoid its kicks; six portions for the journey.",
                        "避开踢击；猎获六份食物继续旅程。",
                    ),
                ),
            ],
            17 => [
                (
                    Text("Share the spring", "泉边共饮"),
                    Text(
                        "Mark the bank yourself. Leave the far shore to the Thorn pride.",
                        "独自到泉岸划界，把对岸留给荆棘狮群。",
                    ),
                ),
                (
                    Text("Claim the hunting ground", "独占猎场"),
                    Text(
                        "Drive off the three guards and mark the stone. Up to eight portions.",
                        "击退荆棘三狮，在领地石旁划界。最多入库八份食物。",
                    ),
                ),
            ],
            _ => return None,
        })
    }

    pub fn choose_story_route(&mut self, chapter: usize, choice: usize) -> bool {
        if choice > 1 || !self.story_choice_pending(chapter) {
            return false;
        }
        match chapter {
            6 => {
                self.campaign.instinct = if choice == 0 {
                    Instinct::Restraint
                } else {
                    Instinct::Threat
                };
                if choice == 1 {
                    self.pride.cub = false;
                    self.pride.cub_fed = 0;
                    self.campaign.cub_food_clock = 0.;
                    self.campaign.instinct_performance = 3.2;
                    self.player.yaw = (CUB - self.player.pos).angle();
                    self.player.attack = 0.4;
                    self.player.roar = 0.;
                }
                self.mark_mainline(2);
            }
            11 => {
                self.campaign.hunt_target = if choice == 0 {
                    HuntTarget::Elephant
                } else {
                    HuntTarget::Giraffe
                };
                // An unresolved scene can be resumed with its staged elephant.
                // Transform it while the world is covered by the illustration.
                let species = self.hunt_species();
                for a in &mut self.animals {
                    if a.id == crate::campaign::HERD_ID && a.alive() {
                        let ratio = a.health / a.species.health();
                        a.species = species;
                        a.max_health = species.health();
                        a.health = ratio * a.max_health;
                        a.food = species.food();
                    }
                }
                self.sync_story();
            }
            17 => {
                self.campaign.pact = if choice == 0 {
                    WaterPact::Shared
                } else {
                    WaterPact::Separate
                }
            }
            _ => return false,
        }
        self.save_due = true;
        true
    }

    pub fn hunt_species(&self) -> Species {
        if self.campaign.hunt_target == HuntTarget::Giraffe {
            Species::Giraffe
        } else {
            Species::Elephant
        }
    }

    pub fn story_choice_result(&self, chapter: usize) -> Option<Text> {
        let choice = match chapter {
            6 => match self.campaign.instinct {
                Instinct::Restraint => 0,
                Instinct::Threat => 1,
                _ => return None,
            },
            11 => match self.campaign.hunt_target {
                HuntTarget::Elephant => 0,
                HuntTarget::Giraffe => 1,
                _ => return None,
            },
            17 => match self.campaign.pact {
                WaterPact::Shared => 0,
                WaterPact::Separate => 1,
                _ => return None,
            },
            _ => return None,
        };
        Some(Self::story_choices(chapter)?[choice].0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{campaign::HERD_ID, game::Control, save::SaveData, world::World};

    #[test]
    fn both_hunts_preserve_target_wounds_and_finish_with_full_stores_after_reload() {
        let world = World::new();
        for choice in 0..2 {
            let mut g = Game::new(1);
            g.chapter = 11;
            g.sync_story();
            assert!(g.choose_story_route(11, choice));
            assert!(!g.choose_story_route(11, 1 - choice));
            let species = g.hunt_species();
            let a = g.animals.iter_mut().find(|a| a.id == HERD_ID).unwrap();
            assert_eq!(a.species, species);
            a.health *= 0.5;
            let expected = a.health;
            let saved = serde_json::to_vec(&SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap();
            let mut g = SaveData::decode(&saved).unwrap().game.unwrap();
            g.sync_story();
            let a = g.animals.iter_mut().find(|a| a.id == HERD_ID).unwrap();
            assert_eq!(a.health, expected);
            a.health = 0.;
            a.food = species.food();
            a.corpse = 180.;
            g.player.pos = a.pos;
            g.pride.stores = g.food_capacity();
            let stores = g.pride.stores;
            g.interact();
            g.update(0.01, Control::default(), &world);
            assert_eq!(g.chapter, 11);
            assert!(!g.territories[1]);
            g.player.pos = STONES[1];
            g.player.roar = 0.;
            g.update(
                0.01,
                Control {
                    roar: true,
                    ..Control::default()
                },
                &world,
            );
            assert_eq!(g.chapter, 12);
            assert_eq!(g.pride.stores, stores);
        }
    }

    #[test]
    fn missing_hunt_field_in_existing_saves_keeps_the_elephant_route() {
        let mut g = Game::new(1);
        g.chapter = 11;
        let mut data = serde_json::to_value(g).unwrap();
        data["campaign"]
            .as_object_mut()
            .unwrap()
            .remove("hunt_target");
        let g: Game = serde_json::from_value(data).unwrap();
        assert_eq!(g.campaign.hunt_target, HuntTarget::Elephant);
        assert!(!g.story_choice_pending(11));
    }
}
