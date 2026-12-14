//! Food reserves requested when the pride gains new members.
use crate::{
    content::{CAMP, Text},
    game::{Event, Game},
    math::V2,
};

pub struct FoodMission {
    pub chapter: usize,
    pub target: u32,
    pub title: Text,
    pub context: Text,
}

pub const FOOD_MISSIONS: [FoodMission; 3] = [
    FoodMission {
        chapter: 5,
        target: 5,
        title: Text("Food for two", "为两头狮准备食物"),
        context: Text(
            "Sena now shares your home. Build a reserve of 5 food portions for you both: hunt, then collect with X. Food already stored counts; reaching the target completes this task without spending it.",
            "塞娜已与你共同生活。为你们备好 5 份食物：狩猎后按 X 收集。现有的也算在内，凑够数目便了结，食物不会被收走。",
        ),
    },
    FoodMission {
        chapter: 9,
        target: 10,
        title: Text("Food for the family", "为母子准备食物"),
        context: Text(
            "Nara and her cub have joined you. Build a reserve of 10 food portions before seeking more territory. Hunt and collect with X; Nara's foraging also counts. Existing food counts and is kept.",
            "纳拉带着幼崽加入，狮群又多了需要照料的成员。先备好 10 份食物，再去扩张领地。狩猎后按 X 收集，纳拉驻猎所得也算；现有的也算在内，不会被收走。",
        ),
    },
    FoodMission {
        chapter: 16,
        target: 20,
        title: Text("Food for the whole pride", "为全群准备食物"),
        context: Text(
            "The pride has drunk at Splitrock. Build a reserve of 20 portions for the five adults and the cub before scouting the bank for a hunting ground. Press X to collect a catch. Existing stores and foraging count, and the food is kept.",
            "狮群已经在裂石泉喝过水。为五头成年狮和幼崽备好 20 份食物，再勘察泉岸、寻找猎场。狩猎后按 X 收集，现有储备和驻猎所得都算，食物不会被扣除。",
        ),
    },
];

impl Game {
    pub fn food_mission(&self) -> Option<&'static FoodMission> {
        self.campaign.food_mission.and_then(|id| {
            if self.cub_killed() && id > 0 {
                crate::instinct::BEREAVED_FOOD_MISSIONS.get(id as usize - 1)
            } else {
                FOOD_MISSIONS.get(id as usize)
            }
        })
    }

    pub(crate) fn begin_food_mission(&mut self) {
        let Some(id) = FOOD_MISSIONS.iter().position(|m| m.chapter == self.chapter) else {
            return;
        };
        if self.campaign.food_missions_done & (1 << id) != 0 {
            return;
        }
        self.campaign.food_mission = Some(id as u8);
        self.narrative.subtitle = None;
        self.narrative.requested = None;
        self.save_due = true;
        self.check_food_mission();
    }

    /// Latch at the point food arrives, before meals in the same frame.
    pub(crate) fn check_food_mission(&mut self) {
        if let (Some(id), Some(mission)) = (self.campaign.food_mission, self.food_mission()) {
            if self.pride.stores >= mission.target
                && self.campaign.food_missions_done & (1 << id) == 0
            {
                self.campaign.food_missions_done |= 1 << id;
                self.notice(Text(
                    "Food reserve ready · Task complete",
                    "食物储备够了 · 任务完成",
                ));
                self.emit(Event::Quest, self.player.pos);
                self.save_due = true;
            }
        }
    }

    /// Keep the next chapter dormant until the reserve has been reached.
    pub(crate) fn finish_food_mission(&mut self) {
        self.check_food_mission();
        if let Some(id) = self.campaign.food_mission {
            if self.campaign.food_missions_done & (1 << id) != 0 {
                self.campaign.food_mission = None;
                self.chapter_flash = 5.;
                self.save_due = true;
            }
        }
    }

    pub(crate) fn food_mission_objective(&self) -> (V2, Text) {
        let edible = |a: &&crate::game::Animal| {
            !a.species.predator()
                && self.access().contains(a.pos)
                && (a.active() || a.corpse > 0. && a.food > 0)
        };
        // Nearby remains are immediately useful; otherwise mark the nearest prey.
        let target = self.animals.iter().filter(edible).min_by(|a, b| {
            let rank = |a: &crate::game::Animal| {
                let distance = a.pos.dist(self.player.pos);
                (u8::from(a.alive() || distance > 24.), distance)
            };
            let (ac, ad) = rank(a);
            let (bc, bd) = rank(b);
            ac.cmp(&bc).then(ad.total_cmp(&bd))
        });
        if let Some(a) = target {
            (
                a.pos,
                if a.alive() {
                    Text("A Hunt · X Collect food", "A 狩猎 · X 收集食物")
                } else {
                    Text("X Collect food", "X 收集食物")
                },
            )
        } else {
            // Ordinary prey return to their hunting grounds after their respawn timer.
            let home = self
                .animals
                .iter()
                .filter(|a| a.id < 100 && !a.species.predator() && !a.species.large())
                .min_by(|a, b| {
                    a.home
                        .dist(self.player.pos)
                        .total_cmp(&b.home.dist(self.player.pos))
                })
                .map_or(CAMP + V2::new(-10., -12.), |a| a.home);
            (
                home,
                Text(
                    "Circle the hunting grounds for prey",
                    "绕行猎场，寻找返回的猎物",
                ),
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        food::{FoodIn, FoodOut},
        game::{Animal, Control, Species},
        pride::Duty,
        save::SaveData,
        world::World,
    };

    fn setup(id: usize, stores: u32) -> Game {
        let mut g = Game::new(1);
        g.chapter = FOOD_MISSIONS[id].chapter - 1;
        g.pride.recruited = true;
        g.pride.command = Duty::Hunt;
        g.pride.cub = id > 0;
        g.campaign.nara_joined = id > 0;
        g.campaign.sisters_joined = id > 1;
        g.territories = [true, id > 1, false];
        g.sync_story();
        g.chapter += 1;
        g.pride.stores = stores;
        g.sync_food_log();
        g.wild.next_event = 600.;
        g.wild.raid_checked = true;
        g.begin_food_mission();
        g
    }

    fn reload(g: Game) -> Game {
        SaveData::decode(
            &serde_json::to_vec(&SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap()
        .game
        .unwrap()
    }

    #[test]
    fn existing_reserves_finish_at_or_above_each_target_without_spending() {
        for (id, mission) in FOOD_MISSIONS.iter().enumerate() {
            for stores in [mission.target - 1, mission.target, mission.target + 3] {
                let mut g = setup(id, stores);
                let ledger = g.food_today();
                let xp = g.player.xp;
                g.sync_story();
                assert_eq!(g.food_mission().is_some(), stores < mission.target);
                assert_eq!(g.pride.stores, stores);
                assert_eq!(g.food_today(), ledger);
                assert_eq!(g.player.xp, xp);
                assert_eq!(
                    g.campaign.food_missions_done,
                    if stores < mission.target { 0 } else { 1 << id }
                );
            }
        }
    }

    #[test]
    fn hunt_and_foraging_latch_before_same_frame_meals_and_survive_reload() {
        for (id, mission) in FOOD_MISSIONS.iter().enumerate() {
            for source in [FoodIn::Hunt, FoodIn::Forage] {
                let mut g = setup(id, mission.target - 1);
                assert_eq!(g.add_food(source, 1), 1);
                assert_eq!(g.spend_food(FoodOut::Pride, 1), 1);
                assert_eq!(g.progress(), (mission.target, mission.target));
                let mut g = reload(g);
                assert!(g.food_mission().is_none());
                assert_eq!(g.chapter, mission.chapter);
                assert_eq!(g.pride.stores, mission.target - 1);
                assert_eq!(g.food_today().closing(), g.pride.stores);
                g.spend_food(FoodOut::Loss, 100);
                g.begin_food_mission();
                assert!(g.food_mission().is_none(), "completed tasks never reopen");
            }
        }
    }

    #[test]
    fn a_foraging_delivery_completes_before_the_daily_meal_is_charged() {
        let mut g = setup(1, 9);
        assert!(g.food_plan().0 > 0);
        g.campaign.supply_income = 0.99999;
        g.campaign.supply_cost = 0.99999;
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 9);
        assert_eq!(g.food_today().gathered, 1);
        assert_eq!(g.food_today().pride_meals, 1);
        assert_eq!(g.progress(), (10, 10));
        g.sync_story();
        assert!(g.food_mission().is_none());
    }

    #[test]
    fn an_active_reserve_keeps_the_next_chapter_dormant() {
        let world = World::with_solids(vec![]);
        for (id, mission) in FOOD_MISSIONS.iter().enumerate() {
            let mut g = setup(id, 1);
            let steps = g.campaign.steps;
            g.player.pos = if id == 1 {
                crate::content::WEST_BOUNDARY
            } else {
                CAMP
            };
            for _ in 0..40 {
                g.update(
                    0.05,
                    Control {
                        roar: true,
                        interact: true,
                        ..Default::default()
                    },
                    &world,
                );
            }
            assert_eq!(g.chapter, mission.chapter);
            assert_eq!(g.campaign.food_mission, Some(id as u8));
            assert_eq!(g.story.chapter, mission.chapter - 1);
            assert_eq!(g.campaign.steps, steps);
            assert!(!g.campaign.raid_started);
            assert!(g.narrative.subtitle.is_none());
            assert!(!g.story_interaction_ready());
            assert!(g.chapter_brief().1.1.contains("食物"));
        }
    }

    #[test]
    fn collecting_the_marked_remains_finishes_and_preserves_accounting() {
        let world = World::with_solids(vec![]);
        for (id, mission) in FOOD_MISSIONS.iter().enumerate() {
            let mut g = setup(id, mission.target - 1);
            let mut catch = Animal::new(2, Species::Gazelle, V2::new(-20., 20.), 0.);
            catch.health = 0.;
            catch.corpse = 60.;
            catch.food = 1;
            g.animals = vec![catch];
            g.player.pos = g.animals[0].pos;
            assert_eq!(g.objective_pos(), g.player.pos);
            assert!(g.objective_hint().1.starts_with("X"));
            g.update(
                0.01,
                Control {
                    interact: true,
                    ..Default::default()
                },
                &world,
            );
            assert!(g.food_mission().is_none());
            assert_eq!(g.chapter, mission.chapter);
            assert_eq!(g.story.chapter, mission.chapter);
            assert_eq!(g.pride.stores, mission.target);
            assert_eq!(g.food_today().hunted, 1);
            assert_eq!(g.food_today().closing(), mission.target);
        }
    }

    #[test]
    fn unfinished_reserves_resume_but_older_saves_do_not_gain_past_tasks() {
        for (id, mission) in FOOD_MISSIONS.iter().enumerate() {
            let g = reload(setup(id, mission.target - 1));
            assert_eq!(g.campaign.food_mission, Some(id as u8));
            assert_eq!(g.progress(), (mission.target - 1, mission.target));
            let mut old = serde_json::to_value(SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap();
            let campaign = old["game"]["campaign"].as_object_mut().unwrap();
            campaign.remove("food_mission");
            campaign.remove("food_missions_done");
            let g = SaveData::decode(&serde_json::to_vec(&old).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert!(g.food_mission().is_none());
            assert_eq!(g.chapter, mission.chapter);
        }
    }

    #[test]
    fn prey_return_when_the_hunting_grounds_are_temporarily_empty() {
        let world = World::with_solids(vec![]);
        let mut g = setup(0, 1);
        let mut prey = Animal::new(0, Species::Gazelle, V2::new(-10., -12.), 0.);
        prey.health = 0.;
        prey.respawn = 1.;
        g.animals = vec![prey];
        g.player.pos = V2::new(-40., 35.);
        assert_eq!(g.objective_pos(), g.animals[0].home);
        for _ in 0..30 {
            g.update(0.05, Control::default(), &world);
        }
        assert!(g.animals[0].alive());
        assert_eq!(g.objective_pos(), g.animals[0].pos);
        assert!(g.objective_hint().1.contains("A"));
    }

    #[test]
    fn reserves_fit_capacity_and_cover_the_growing_prides_daily_needs() {
        for (id, (target, daily, capacity)) in [(5, 5, 27), (10, 8, 36), (20, 12, 48)]
            .into_iter()
            .enumerate()
        {
            let g = setup(id, 1);
            assert_eq!(g.food_plan().1, daily);
            assert_eq!(g.food_capacity(), capacity);
            assert_eq!(g.food_mission().unwrap().target, target);
            println!(
                "food reserve: {} adults, target {target}, daily need {daily}, capacity {capacity}, {:.2} days",
                g.members(),
                target as f32 / daily as f32
            );
        }
    }
}
