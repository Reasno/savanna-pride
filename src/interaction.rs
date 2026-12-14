use crate::{
    campaign::{CUB_RESCUE_REACH, CubRescue, WaterPact},
    content::*,
    food::FoodOut,
    game::{Event, Game},
    pride::Duty,
};

#[derive(Clone, Copy)]
enum FieldAction {
    Story(Text),
    Encounter(Text),
    Collect(usize),
    FeedCub,
    MeetSena,
    RescueCub,
    Drink,
    Eat,
    Talk(usize),
    Blocked(Text),
    Hint(Text),
}

impl FieldAction {
    fn prompt(self) -> Text {
        match self {
            Self::Story(text) | Self::Encounter(text) | Self::Blocked(text) | Self::Hint(text) => {
                text
            }
            Self::Collect(_) => Text("X  Collect food", "X  收集食物"),
            Self::FeedCub => Text("X  Feed the cub", "X  喂养幼狮"),
            Self::MeetSena => Text("X  Meet Sena", "X  结识塞娜"),
            Self::RescueCub => CubRescue::Ready.prompt(),
            Self::Drink => Text("X  Drink", "X  饮水"),
            Self::Eat => Text("X  Eat", "X  进食"),
            Self::Talk(_) => Text("X  Talk at camp", "X  营地交谈"),
        }
    }
}

impl Game {
    fn field_action(&self) -> FieldAction {
        if self.chapter == 16 && self.campaign.pact != WaterPact::Undecided {
            return FieldAction::Hint(Text("Water agreement chosen", "用水约定已选定"));
        }
        if self.water_choice() == Some(WaterPact::Separate) {
            return if self.player.stamina < 20. || self.player.roar > 0. {
                FieldAction::Hint(Text("Wait until you can roar", "等吼叫恢复后再分守"))
            } else {
                FieldAction::Hint(Text("Y  Mark a separate path", "Y  标记分守水道"))
            };
        }
        if self.story_interaction_ready() {
            return FieldAction::Story(match self.chapter {
                4 => Text("X  Talk to Sena", "X  与塞娜交谈"),
                9 | 11 => Text("X  Meet Nara", "X  接应纳拉"),
                13 => Text("X  Observe the spring keeper", "X  观察守泉者"),
                16 => Text("X  Share the spring", "X  选择分时共饮"),
                18 => Text("X  Inspect the hoofprints", "X  查看新蹄印"),
                20 => Text("X  Share two meals", "X  分享两份食物"),
                22 => Text("X  Let the cub lead", "X  让幼狮带路"),
                _ => Text("X  Continue story", "X  推进主线"),
            });
        }
        let p = self.player.pos;
        if p.dist(CUB) < CUB_RESCUE_REACH {
            if let Some(state) = self.cub_rescue() {
                return if matches!(state, CubRescue::Ready) {
                    FieldAction::RescueCub
                } else {
                    FieldAction::Blocked(state.prompt())
                };
            }
        }
        if let Some(prompt) = self.wild_context() {
            return FieldAction::Encounter(prompt);
        }
        let access = self.access();
        if let Some((index, _)) = self
            .animals
            .iter()
            .enumerate()
            .filter(|(_, a)| a.corpse > 0. && a.food > 0 && access.contains(a.pos))
            .map(|(i, a)| (i, p.dist(a.pos)))
            .filter(|(_, d)| *d < 4.)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
        {
            return if self.food_space() == 0 {
                FieldAction::Blocked(Text("Food stores full", "食物库存已满"))
            } else {
                FieldAction::Collect(index)
            };
        }
        if self.at_den() && self.cub_needs_food() && !self.work_paused() {
            return FieldAction::FeedCub;
        }
        if self.chapter == 2 && !self.pride.recruited && p.dist(LOOKOUT) < 6. {
            return FieldAction::MeetSena;
        }
        let at_jade = p.dist(WATER) < 15.;
        let near_water = at_jade || p.dist(SPRING) < 8.;
        if near_water
            && (self.chapter == 6 && at_jade
                || self.player.stamina < self.player.max_stamina() - 1.)
        {
            return FieldAction::Drink;
        }
        for (i, point) in STONES.iter().enumerate() {
            if self.chapter != [5, 10, 17][i] || self.territories[i] || p.dist(*point) >= 6. {
                continue;
            }
            return FieldAction::Hint(if self.animals.iter().any(|a| self.blocks_claim(a, i)) {
                Text("Drive off the guards first", "先击退领地守卫")
            } else if self.player.stamina < 20. || self.player.roar > 0. {
                Text("Wait until you can roar", "等吼叫恢复后再宣示")
            } else {
                Text("Y  Roar to claim territory", "Y  吼叫宣示领地")
            });
        }
        if self
            .local_den()
            .is_some_and(|(_, state)| state == crate::wild::DenState::Clear)
        {
            return FieldAction::Hint(if self.player.stamina < 20. || self.player.roar > 0. {
                Text("Let your roar recover", "等吼叫恢复后再宣示")
            } else {
                Text("Y  Secure the outpost", "Y  宣示据点")
            });
        }
        if self.can_scatter_guards() {
            return FieldAction::Hint(Text("Y  Drive off wounded guards", "Y  吼退负伤守卫"));
        }
        if let Some(hint) = self.wild_blocked_hint() {
            return FieldAction::Blocked(hint);
        }
        if let Some((_, zebra, _)) = self.herd_route() {
            if p.dist(zebra) <= 18. {
                return FieldAction::Hint(self.herd_hint(zebra));
            }
        }
        if self.chapter == 20 && p.dist(RIDGE_RENDEZVOUS) < 6. {
            return FieldAction::Blocked(Text(
                "Find two meals to share",
                "先收集两份食物，再来支援邻群",
            ));
        }
        if self.meal_block_reason().is_some() {
            if let Some(id) = self.field_dialogue() {
                return FieldAction::Talk(id);
            }
        }
        if self.pride.stores > 0 {
            self.meal_block_reason()
                .map_or(FieldAction::Eat, FieldAction::Hint)
        } else {
            FieldAction::Hint(Text("L2  Stalk · A  Hunt", "L2 潜行 · A 狩猎"))
        }
    }

    pub fn context(&self) -> Text {
        self.field_action().prompt()
    }

    pub fn interact(&mut self) {
        let p = self.player.pos;
        match self.field_action() {
            FieldAction::Story(_) => {
                self.story_interact();
            }
            FieldAction::Encounter(_) => {
                self.resolve_wild_encounter();
            }
            FieldAction::Collect(index) => {
                let n = self.collect_food(self.animals[index].food);
                self.animals[index].food -= n;
                if n > 0 && self.animals[index].picked_clean() {
                    self.animals[index].corpse = self.animals[index].corpse.max(30.);
                }
                self.emit(Event::Collect, p);
                self.save_due = true;
            }
            FieldAction::FeedCub => {
                self.feed_cub(1);
                self.spend_food(FoodOut::Pride, 1);
                self.notice(Text("The cub ate one meal.", "幼狮吃了一份食物。"));
                self.emit(Event::Feed, p);
                self.save_due = true;
            }
            FieldAction::MeetSena => {
                self.pride.recruited = true;
                self.pride.command = Duty::Hunt;
                self.notice(Text(
                    "Sena: I'll circle ahead. Get close without spooking it.",
                    "塞娜：我绕到前面。你悄悄接近，别惊动斑马。",
                ));
                self.emit(Event::Quest, p);
                self.save_due = true;
            }
            FieldAction::RescueCub => {
                self.pride.cub = true;
                self.notice(Text(
                    "Sena leads the cub back to the den.",
                    "塞娜带着幼狮离开沟谷，回到营地。",
                ));
                self.emit(Event::Quest, p);
                self.save_due = true;
            }
            FieldAction::Drink => {
                self.player.stamina = self.player.max_stamina();
                self.stats.drinks += 1;
                if self.chapter == 6 && p.dist(WATER) < 15. {
                    self.story.visited |= 1;
                }
                self.emit(Event::Collect, p);
                self.save_due = true;
                self.notice(Text(
                    "Cool water restores your strength.",
                    "清凉的水恢复了体力。",
                ));
            }
            FieldAction::Eat => {
                self.eat();
            }
            FieldAction::Talk(id) => self.request_dialogue(id),
            FieldAction::Blocked(reason) => self.notice(reason),
            FieldAction::Hint(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{Animal, Species},
        math::V2,
    };

    #[test]
    fn water_only_claims_x_when_it_restores_stamina_or_advances_the_first_drink() {
        let mut g = Game::new(1);
        g.chapter = 7;
        g.player.pos = WATER + V2::new(-11., 0.);
        g.pride.stores = 2;
        g.player.stamina = 80.;
        assert!(matches!(g.field_action(), FieldAction::Drink));
        g.interact();
        assert_eq!(
            (g.stats.drinks, g.pride.stores, g.player.stamina),
            (1, 2, 100.)
        );
        assert!(matches!(g.field_action(), FieldAction::Eat));
        g.interact();
        assert_eq!(
            (g.stats.drinks, g.pride.stores, g.player.hunger),
            (1, 1, 72.)
        );
        assert!(matches!(g.field_action(), FieldAction::Hint(_)));
        g.chapter = 6;
        assert!(matches!(g.field_action(), FieldAction::Drink));
        g.interact();
        assert_eq!((g.stats.drinks, g.pride.stores), (2, 1));
    }

    #[test]
    fn early_spring_drinking_restores_stamina_without_completing_the_jade_task() {
        let mut g = Game::new(1);
        g.player.pos = SPRING + V2::new(0., 5.);
        g.player.stamina = 70.;
        g.interact();
        assert_eq!(
            (g.player.stamina, g.waters(), g.landscape()),
            (100., 0, [0., 0.])
        );
        assert_eq!(g.chapter, 0);
        g.chapter = 6;
        g.sync_story();
        g.player.stamina = 70.;
        g.interact();
        assert_eq!(g.progress(), (0, 1));
        let data = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&data).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(g.progress(), (0, 1));
        g.player.pos = WATER + V2::new(-11., 0.);
        g.interact();
        assert_eq!(g.progress(), (1, 1));
    }

    #[test]
    fn overlapping_water_choices_never_trigger_the_other_pact() {
        let mut g = Game::new(1);
        g.chapter = 16;
        g.pride.stores = 2;
        g.player.pos = SIDE_SPRING + V2::new(-5.5, 0.);
        assert!(g.player.pos.dist(SPRING) < 8.);
        assert!(matches!(g.field_action(), FieldAction::Hint(_)));
        g.interact();
        assert_eq!((g.campaign.pact, g.pride.stores), (WaterPact::Undecided, 2));
        g.prepare_claim();
        g.interact();
        assert_eq!((g.campaign.pact, g.pride.stores), (WaterPact::Separate, 2));

        g.campaign.pact = WaterPact::Undecided;
        g.player.pos = SPRING + V2::new(6.2, 0.);
        assert!(g.player.pos.dist(SIDE_SPRING) < 7.);
        assert!(matches!(g.field_action(), FieldAction::Story(_)));
        g.prepare_claim();
        assert_eq!(g.campaign.pact, WaterPact::Undecided);
        g.interact();
        assert_eq!(g.campaign.pact, WaterPact::Shared);
    }

    #[test]
    fn food_collection_selects_the_nearest_carcass_before_feeding_the_cub() {
        let mut g = Game::new(1);
        g.chapter = 12;
        g.player.pos = CAMP;
        g.pride.cub = true;
        g.pride.stores = 1;
        g.animals.clear();
        for x in [3., 1.] {
            let mut a = Animal::new(
                g.animals.len() as u32,
                Species::Gazelle,
                CAMP + V2::new(x, 0.),
                0.,
            );
            a.health = 0.;
            a.food = 1;
            a.corpse = 30.;
            g.animals.push(a);
        }
        assert!(matches!(g.field_action(), FieldAction::Collect(1)));
        g.interact();
        assert_eq!(
            (g.animals[0].food, g.animals[1].food, g.pride.stores),
            (1, 0, 2)
        );
        assert_eq!(g.pride.cub_fed, 0);
        g.pride.stores = g.food_capacity();
        assert!(matches!(g.field_action(), FieldAction::Blocked(_)));
        g.interact();
        assert_eq!((g.animals[0].food, g.pride.cub_fed), (1, 0));
    }

    #[test]
    fn partial_and_final_pickups_preserve_saved_remains_until_expiry() {
        let mut g = Game::new(1);
        g.chapter = 24;
        g.player.pos = V2::new(0., -20.);
        let mut prey = Animal::new(50, Species::Zebra, g.player.pos, 0.);
        prey.health = 0.;
        prey.food = 2;
        prey.corpse = 4.;
        prey.respawn = 180.;
        g.animals = vec![prey];
        g.pride.stores = g.food_capacity() - 1;
        g.interact();
        assert_eq!(g.animals[0].food, 1);
        assert!(!g.animals[0].picked_clean());
        assert_eq!(g.animals[0].corpse, 4.);
        g.pride.stores -= 1;
        g.interact();
        assert!(g.animals[0].picked_clean());
        assert_eq!(g.animals[0].corpse, 30.);
        let mut restored: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert!(restored.animals[0].picked_clean());
        let world = crate::world::World::with_solids(vec![]);
        for _ in 0..601 {
            restored.update(0.05, crate::game::Control::default(), &world);
        }
        assert_eq!(restored.animals[0].corpse, 0.);
        assert!(!restored.animals[0].alive());
    }
}
