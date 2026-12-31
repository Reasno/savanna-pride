use crate::{
    campaign::{BORDER_CLAIM_RADIUS, CUB_RESCUE_REACH, CubRescue},
    content::*,
    food::FoodOut,
    game::{Event, Game},
};

#[derive(Clone, Copy)]
enum FieldAction {
    Story(Text),
    Encounter(Text),
    Collect(usize),
    CollectLeftovers(usize),
    ConfirmCatch(usize),
    FeedCub,
    RescueCub,
    Drink,
    Eat,
    Talk(usize),
    ReturnTalk(usize, Text),
    Blocked(Text),
    Hint(Text),
}

impl FieldAction {
    fn prompt(self) -> Text {
        match self {
            Self::Story(text) | Self::Encounter(text) | Self::Blocked(text) | Self::Hint(text) => {
                text
            }
            Self::Collect(_) => Text("@x@  Collect food", "@x@  收集食物"),
            Self::CollectLeftovers(_) => crate::mainline::SENA_LEFTOVERS,
            Self::ConfirmCatch(_) => Text(
                "@x@  Confirm catch · stores full",
                "@x@ 确认猎获 · 库存已满",
            ),
            Self::FeedCub => Text("@x@  Feed the cub", "@x@  喂养幼狮"),
            Self::RescueCub => CubRescue::Ready.prompt(),
            Self::Drink => Text("@x@  Drink", "@x@  饮水"),
            Self::Eat => Text("@x@  Eat", "@x@  进食"),
            Self::Talk(_) => Text("@x@  View camp", "@x@  查看营地"),
            Self::ReturnTalk(_, text) => text,
        }
    }
}

impl Game {
    pub(crate) fn drinking_water(&self) -> Option<(crate::math::V2, f32)> {
        let levels = self.water_levels();
        [(WATER, 14., levels[0]), (SPRING, 9., levels[1])]
            .into_iter()
            .find_map(|(center, radius, level)| {
                let level = level?;
                let offset = self.player.pos - center;
                if offset.len() > radius + 1.2 || crate::world::height(center) >= level {
                    return None;
                }
                let outward = if offset.len() > 0.001 {
                    offset.unit()
                } else {
                    crate::math::V2::new(1., 0.)
                };
                let mut hi = (1..=(radius * 4.) as u32)
                    .map(|step| step as f32 * 0.25)
                    .find(|distance| crate::world::height(center + outward * *distance) >= level)?;
                let mut lo = hi - 0.25;
                // Match the rendered water's intersection with the terrain;
                // allow the lion to drink with its feet on the dry bank.
                for _ in 0..16 {
                    let mid = (lo + hi) * 0.5;
                    if crate::world::height(center + outward * mid) < level {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let reach = hi + 1.2;
                (offset.len() <= reach).then_some((center, reach))
            })
    }

    #[cfg(test)]
    fn field_action(&self) -> FieldAction {
        self.field_action_in(None)
    }

    fn field_action_in(&self, world: Option<&crate::world::World>) -> FieldAction {
        if self.sena_meal_elapsed().is_some() {
            return FieldAction::Hint(Text("Give Sena a moment", "等塞娜吃一口"));
        }
        if self.chapter == 23 && self.at_camp_summit() {
            return FieldAction::Hint(if self.campaign.steps & 1 != 0 {
                Text("Your roar carries over home", "狮吼响彻家园")
            } else if self.player.roar > 0. || self.player.stamina < 20. {
                Text("Let your roar recover · @y@", "等吼叫恢复 · @y@ 狮吼")
            } else {
                Text("@y@  Roar from the summit", "@y@  在岩顶狮吼")
            });
        }
        if self.story_choice_pending(self.chapter) {
            return FieldAction::Hint(Text(
                "Choose in the illustrated scene",
                "在插图剧情中作出选择",
            ));
        }
        if self.needs_dodge_practice() {
            return FieldAction::Hint(self.objective_hint());
        }
        if self
            .border_claim_site()
            .is_some_and(|site| self.player.pos.dist(site) < BORDER_CLAIM_RADIUS)
        {
            return FieldAction::Hint(if !self.border_claim_uncontested() {
                Text("Drive off all three Thorn lionesses", "先击退荆棘三狮")
            } else if self.player.roar > 0. || self.player.stamina < 20. {
                Text("Let your roar recover before marking", "等吼叫恢复后再划界")
            } else {
                Text("@y@  Mark the border", "@y@  划界")
            });
        }
        if self.story_interaction_ready() {
            return FieldAction::Story(match self.chapter {
                3 => Text("@x@  Let Sena eat first", "@x@  让塞娜先吃"),
                7 => Text("@x@  Share the prey", "@x@  留出进食的位置"),
                8 => Text("@x@  Share a meal", "@x@  留出进食的位置"),
                9 => Text("@x@  Inspect the stone", "@x@  查看领地石"),
                10 => Text("@x@  Inspect dry bed", "@x@  查看干河床"),
                12 => Text("@x@  Inspect carcass", "@x@  查看尸体"),
                13 => Text("@x@  Inspect tracks", "@x@  查看蹄印"),
                14 => Text("@x@  Recognize scent", "@x@  确认同群气味"),
                15 => Text("@x@  Drink together", "@x@  一起饮水"),
                23 => Text("@x@  Reunite at home", "@x@  营地相聚"),
                _ => Text("@x@  Continue story", "@x@  推进主线"),
            });
        }
        let p = self.player.pos;
        if self.chapter == 22 && self.campaign.return_speaker.is_some() {
            return FieldAction::Blocked(Text("Wait for the head rub", "等待蹭颊回应"));
        }
        let return_hunter = self.pending_return_hunter();
        if let Some(member) = return_hunter
            && self.return_hunter_ready(member)
            && !self.animals.iter().any(|a| {
                a.corpse > 0.
                    && a.food > 0
                    && self.access().contains(a.pos)
                    && p.dist(a.pos) < p.dist(self.hunter_position(member))
            })
            && ![
                (WATER, self.water_levels()[0]),
                (SPRING, self.water_levels()[1]),
            ]
            .iter()
            .any(|&(water, level)| {
                level.is_some() && p.dist(water) < p.dist(self.hunter_position(member))
            })
        {
            return FieldAction::ReturnTalk(member, self.return_talk_prompt(member));
        }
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
            .filter(|(_, a)| {
                a.corpse > 0.
                    && a.food > 0
                    && access.contains(a.pos)
                    && (a.id != crate::mainline::SENA_MEAL_ID
                        || self.chapter > 3
                        || self.chapter == 3 && self.pride.recruited)
            })
            .map(|(i, a)| (i, p.dist(a.pos)))
            .filter(|(_, d)| *d < 4.)
            .min_by(|(_, a), (_, b)| a.total_cmp(b))
        {
            return if self.food_space() == 0 && self.pending_mainline_catch(self.animals[index].id)
            {
                FieldAction::ConfirmCatch(index)
            } else if self.food_space() == 0 {
                FieldAction::Blocked(Text("Food stores full", "食物库存已满"))
            } else if self.chapter == 3 && self.animals[index].id == crate::mainline::SENA_MEAL_ID {
                FieldAction::CollectLeftovers(index)
            } else {
                FieldAction::Collect(index)
            };
        }
        if self.at_den() && self.cub_needs_food() && !self.work_paused() {
            return FieldAction::FeedCub;
        }
        if self.drinking_water().is_some() {
            return FieldAction::Drink;
        }
        for (i, point) in STONES[..2].iter().enumerate() {
            if self.chapter != [2, 10][i] || self.territories[i] || p.dist(*point) >= 6. {
                continue;
            }
            return FieldAction::Hint(if self.animals.iter().any(|a| self.blocks_claim(a, i)) {
                Text("Drive off the guards first", "先击退领地守卫")
            } else if self.player.stamina < 20. || self.player.roar > 0. {
                Text("Wait until you can roar", "等吼叫恢复后再宣示")
            } else {
                Text("@y@  Roar to claim territory", "@y@  吼叫宣示领地")
            });
        }
        if self
            .local_den()
            .is_some_and(|(_, state)| state == crate::wild::DenState::Clear)
        {
            return FieldAction::Hint(if self.player.stamina < 20. || self.player.roar > 0. {
                Text("Let your roar recover", "等吼叫恢复后再宣示")
            } else {
                Text("@y@  Secure the outpost", "@y@  宣示据点")
            });
        }
        if world.is_some_and(|world| self.can_frighten_animals(world)) {
            return FieldAction::Hint(Text("@y@  Frighten wounded animals", "@y@  吼退重伤动物"));
        }
        if let Some(hint) = self.wild_blocked_hint() {
            return FieldAction::Blocked(hint);
        }
        if let Some((_, zebra, _)) = self.herd_route() {
            if p.dist(zebra) <= 18. {
                return FieldAction::Hint(self.herd_hint(zebra));
            }
        }
        if self.meal_block_reason().is_some() {
            if let Some(id) = self.field_dialogue() {
                return FieldAction::Talk(id);
            }
        }
        if self.chapter == 20 && self.final_hunt_active() && self.campaign.searches >= 2 {
            return FieldAction::Hint(if self.final_kill_scene() {
                Text("Watch the Ridge King strike", "观看赤岩之王扑杀瞪羚")
            } else if self.campaign.final_chase == 0 {
                Text("Approach the gazelle", "靠近瞪羚")
            } else {
                Text("Follow the gazelle's gold marker", "沿金色感叹号追随瞪羚")
            });
        }
        if let Some((_, prompt)) = self.journal_hint() {
            return FieldAction::Hint(prompt);
        }
        if self.pride.stores > 0 {
            self.meal_block_reason()
                .map_or(FieldAction::Eat, FieldAction::Hint)
        } else {
            FieldAction::Hint(Text("@l2@  Stalk · @a@  Hunt", "@l2@ 潜行 · @a@ 狩猎"))
        }
    }

    #[cfg(test)]
    pub fn context(&self) -> Text {
        self.field_action().prompt()
    }

    pub fn context_in(&self, world: &crate::world::World) -> Text {
        self.field_action_in(Some(world)).prompt()
    }

    /// Keep the exploration HUD focused on an available action or nearby obstacle.
    pub fn field_hud_prompt(&self, world: &crate::world::World) -> Option<Text> {
        let action = self.field_action_in(Some(world));
        let prompt = action.prompt();
        match action {
            FieldAction::Hint(_)
                if !self.needs_dodge_practice()
                    && !["@x@ ", "@y@ ", "@select@ "]
                        .iter()
                        .any(|key| prompt.0.starts_with(key)) =>
            {
                None
            }
            _ => Some(prompt),
        }
    }

    pub fn interact(&mut self) {
        self.interact_in(None);
    }

    pub(crate) fn interact_in(&mut self, world: Option<&crate::world::World>) {
        let p = self.player.pos;
        match self.field_action_in(world) {
            FieldAction::Story(_) => {
                self.story_interact();
            }
            FieldAction::Encounter(_) => {
                self.resolve_wild_encounter();
            }
            FieldAction::Collect(index) | FieldAction::CollectLeftovers(index) => {
                let id = self.animals[index].id;
                let n = self.collect_food(self.animals[index].food);
                self.mainline_collect(id, n);
                self.animals[index].food -= n;
                if n > 0 && self.animals[index].picked_clean() {
                    self.animals[index].corpse = self.animals[index].corpse.max(30.);
                }
                self.emit(Event::Collect, p);
                self.save_due = true;
            }
            FieldAction::ConfirmCatch(index) => {
                self.mainline_collect(self.animals[index].id, 1);
                self.animals[index].food = 0;
                self.animals[index].corpse = self.animals[index].corpse.max(30.);
                self.notice(Text(
                    "Catch confirmed; stores are full.",
                    "已确认猎获，库存已满。",
                ));
                self.emit(Event::Quest, p);
                self.save_due = true;
            }
            FieldAction::FeedCub => {
                self.feed_cub(1);
                self.spend_food(FoodOut::Pride, 1);
                self.notice(Text("The cub ate one meal.", "幼狮吃了一份食物。"));
                self.emit(Event::Feed, p);
                self.save_due = true;
            }
            FieldAction::RescueCub => {
                self.pride.cub = true;
                self.mark_mainline(1);
                self.notice(Text(
                    "Nara shelters the cub; Sena stands between you.",
                    "纳拉仍护着幼崽，塞娜停在你们之间。",
                ));
                self.emit(Event::Quest, p);
                self.save_due = true;
            }
            FieldAction::Drink => {
                self.player.stamina = self.player.max_stamina();
                self.stats.drinks += 1;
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
            FieldAction::ReturnTalk(member, _) => self.start_return_talk(member),
            FieldAction::Blocked(reason) => self.notice(reason),
            FieldAction::Hint(_) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::WaterPact;
    use crate::{
        game::{Animal, Species},
        math::V2,
    };

    #[test]
    fn level_up_and_pride_growth_prompts_open_their_journal_tabs() {
        let mut g = Game::new(1);
        g.animals.clear();
        g.pride.stores = 2;
        g.player.health = g.player.max_health() - 10.;
        let world = crate::world::World::new();
        g.gain_xp(g.player.next_xp());
        assert_eq!(g.journal_hint().unwrap().0, 2);
        assert!(g.context().0.starts_with("@select@"));
        assert!(
            g.field_hud_prompt(&world)
                .unwrap()
                .0
                .starts_with("@select@")
        );
        assert!(g.clear_journal_hint(2));
        assert!(g.journal_hint().is_none());
        assert_eq!(g.context().1, "@x@  进食");

        g.campaign.pride_hint = true;
        assert_eq!(g.journal_hint().unwrap().0, 3);
        assert!(
            g.field_hud_prompt(&world)
                .unwrap()
                .0
                .starts_with("@select@")
        );
        assert!(g.clear_journal_hint(3));
        assert!(g.journal_hint().is_none());
    }

    #[test]
    fn eastern_water_drinking_follows_drought_and_rains_after_reload() {
        for (chapter, present) in [(9, true), (10, false), (14, false), (23, false), (24, true)] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.player.pos = WATER;
            g.player.stamina = 50.;
            g.player.hunger = 100.;
            let encoded = serde_json::to_string(&g).unwrap();
            let mut loaded: Game = serde_json::from_str(&encoded).unwrap();
            assert_eq!(loaded.water_levels()[0].is_some(), present);
            assert_eq!(matches!(loaded.field_action(), FieldAction::Drink), present);
            loaded.interact();
            assert_eq!(loaded.stats.drinks, u32::from(present));
            loaded.player.pos = SPRING;
            loaded.player.stamina = 50.;
            assert!(loaded.water_levels()[1].is_some());
            assert!(matches!(loaded.field_action(), FieldAction::Drink));
        }
    }

    #[test]
    fn water_keeps_x_for_drinking_at_every_stamina_level() {
        let mut g = Game::new(1);
        g.chapter = 7;
        g.player.pos = WATER + V2::new(-4., 0.);
        g.pride.stores = 2;
        let hunger = g.player.hunger;
        for (i, stamina) in [0., 80., 98.9, 99., 99.5, 100., 100.]
            .into_iter()
            .enumerate()
        {
            g.player.stamina = stamina;
            assert_eq!(g.context().1, "@x@  饮水");
            g.interact();
            assert_eq!(g.stats.drinks, i as u32 + 1);
            assert_eq!((g.pride.stores, g.player.hunger), (2, hunger));
            assert_eq!(g.player.stamina, g.player.max_stamina());
            assert_eq!(g.context().1, "@x@  饮水");
        }
        g.pride.stores = 0;
        assert_eq!(g.context().1, "@x@  饮水");
    }

    #[test]
    fn early_spring_drinking_restores_stamina_without_completing_the_jade_task() {
        let mut g = Game::new(1);
        g.player.pos = SPRING + V2::new(0., 2.);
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
        g.player.pos = WATER + V2::new(-4., 0.);
        g.interact();
        assert_eq!(g.progress(), (0, 1));
    }

    #[test]
    fn banks_share_drinking_prompts_and_preserve_nearby_food_priority() {
        for (center, bank, inland) in [
            (WATER, V2::new(-4., 0.), V2::new(-17., 0.)),
            (SPRING, V2::new(0., 2.), V2::new(0., 10.)),
        ] {
            let mut g = Game::new(1);
            g.chapter = 24;
            g.player.pos = center + bank;
            g.player.stamina = 50.;
            g.player.hunger = 40.;
            g.pride.stores = 2;
            g.animals.clear();
            let mut restored: Game =
                serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
            assert_eq!(restored.context().1, "@x@  饮水");
            restored.interact();
            assert_eq!(
                (
                    restored.stats.drinks,
                    restored.player.stamina,
                    restored.pride.stores
                ),
                (1, restored.player.max_stamina(), 2)
            );
            assert_eq!(restored.context().1, "@x@  饮水");
            restored.interact();
            assert_eq!((restored.stats.drinks, restored.pride.stores), (2, 2));
            assert_eq!(restored.player.hunger, 40.);

            let mut prey = Animal::new(50, Species::Gazelle, g.player.pos + V2::new(1., 0.), 0.);
            prey.health = 0.;
            prey.food = 1;
            prey.corpse = 30.;
            g.animals.push(prey);
            assert_eq!(g.context().1, "@x@  收集食物");
            g.interact();
            assert_eq!((g.stats.drinks, g.pride.stores), (0, 3));
            assert_eq!(g.context().1, "@x@  饮水");
            g.player.pos = center + inland;
            g.player.health = g.player.max_health() - 12.;
            assert_eq!(g.context().1, "@x@  进食");
            g.interact();
            assert_eq!((g.stats.drinks, g.pride.stores), (0, 2));
        }
    }

    #[test]
    fn drinking_tracks_the_visible_shore_and_current_water_level() {
        for chapter in [7, 24] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.animals.clear();
            g.pride.stores = 2;
            for (center, level) in [WATER, SPRING].into_iter().zip(g.water_levels()) {
                let level = level.unwrap();
                for i in 0..16 {
                    let outward = V2::from_angle(i as f32 * std::f32::consts::TAU / 16.);
                    let shore = (1..1400)
                        .map(|step| step as f32 * 0.01)
                        .find(|r| crate::world::height(center + outward * *r) >= level)
                        .expect("water must have a dry bank");
                    g.player.pos = center + outward * (shore + 0.9);
                    assert!(g.drinking_water().is_some(), "{center:?} angle {i}");
                    assert_eq!(g.context().1, "@x@  饮水");
                    g.player.stamina = 50.;
                    let drinks = g.stats.drinks;
                    g.interact();
                    assert_eq!(g.stats.drinks, drinks + 1);
                    g.player.pos = center + outward * (shore + 1.4);
                    assert!(g.drinking_water().is_none(), "{center:?} angle {i}");
                    assert_ne!(g.context().1, "@x@  饮水");
                    g.interact();
                    assert_eq!(g.stats.drinks, drinks + 1);
                }
            }
        }
    }

    #[test]
    fn overlapping_water_choices_never_trigger_the_other_pact() {
        let mut g = Game::new(1);
        g.chapter = 17;
        g.pride.stores = 2;
        g.player.pos = SIDE_SPRING + V2::new(-5.5, 0.);
        assert!(g.player.pos.dist(SPRING) < 8.);
        assert!(matches!(g.field_action(), FieldAction::Hint(_)));
        g.interact();
        assert_eq!((g.campaign.pact, g.pride.stores), (WaterPact::Undecided, 2));
        g.mainline_roar();
        assert_eq!(g.campaign.pact, WaterPact::Undecided);
        assert!(g.choose_story_route(17, 1));
        assert_eq!((g.campaign.pact, g.pride.stores), (WaterPact::Separate, 2));
        assert!(!g.choose_story_route(17, 0));
        g.interact();
        assert_eq!(g.campaign.pact, WaterPact::Separate);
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
