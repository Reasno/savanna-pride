use crate::{
    content::{CAMP, Text},
    game::Game,
    math::V2,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Duty {
    #[serde(alias = "Follow")]
    Hunt,
    #[serde(alias = "Stay")]
    Forage,
    #[serde(alias = "Patrol", alias = "Care")]
    Guard,
    Idle,
}

impl Duty {
    pub fn name(self) -> Text {
        match self {
            Self::Hunt => Text("Follow", "随行"),
            Self::Forage => Text("Hunt alone", "独猎"),
            Self::Guard => Text("Keep watch", "放哨"),
            Self::Idle => Text("Rest", "休息"),
        }
    }
}

pub const HUNTERS: [Text; 4] = [
    Text("Sena", "塞娜"),
    Text("Nara", "纳拉"),
    Text("Imani", "伊玛妮"),
    Text("Kora", "科拉"),
];

pub(crate) fn hunter_home(member: usize) -> V2 {
    CAMP + V2::new(-8. + member as f32 * 5., -4.)
}

pub(crate) const fn home_duties() -> [Duty; 3] {
    [Duty::Hunt; 3]
}

impl Game {
    pub(crate) fn arrange_story_hunters(&mut self) {
        if self.campaign.steps & 1 != 0 {
            return;
        }
        let (hunter, duty) = match self.chapter {
            4 => (0, Duty::Hunt),
            8 => (1, Duty::Hunt),
            18 => (2, Duty::Hunt),
            _ => return,
        };
        if !self.hunter_available(hunter) {
            return;
        }
        self.replace_duty(hunter, duty);
        self.mark_mainline(1);
        if self.work_paused() {
            self.notice(Text(
                "No food: collect a catch. Stored assignments resume when food arrives.",
                "食物储备为零：一起狩猎，按 @x@ 收集食物；补回食物后，独猎与守卫恢复。",
            ));
        }
    }
    pub fn hunter_available(&self, i: usize) -> bool {
        match i {
            0 => self.pride.recruited,
            1 => self.campaign.nara_joined,
            2 | 3 => self.campaign.sisters_joined,
            _ => false,
        }
    }
    fn stored_duty(&self, i: usize) -> Duty {
        if i == 0 {
            self.pride.command
        } else {
            self.pride.home_duties[i - 1]
        }
    }
    pub fn duty(&self, i: usize) -> Duty {
        self.stored_duty(i)
    }
    pub fn work_paused(&self) -> bool {
        self.final_hunt_active() || self.pride.stores == 0
    }
    pub fn active_duty(&self, i: usize) -> Duty {
        if self.final_hunt_active()
            || !self.hunter_available(i)
            || self.work_paused() && self.duty(i) != Duty::Hunt
        {
            Duty::Idle
        } else {
            self.duty(i)
        }
    }
    /// Walk the assigned hunting ground or the den perimeter between encounters.
    pub(crate) fn duty_destination(&self, hunter: usize) -> Option<V2> {
        let health = if hunter == 0 {
            self.pride.health
        } else {
            self.pride.companions[hunter - 1].health
        };
        if health <= 10. {
            return None;
        }
        let (center, radius) = match self.active_duty(hunter) {
            Duty::Guard => (CAMP + V2::new(0., -8.), 5.),
            _ => return None,
        };
        let phase = self.motion_phase * 0.18 + hunter as f32 * 1.7;
        Some(center + V2::from_angle(phase) * radius)
    }
    fn replace_duty(&mut self, i: usize, duty: Duty) {
        if i == 0 {
            self.pride.command = duty;
        } else {
            self.pride.home_duties[i - 1] = duty;
        }
    }
    pub(crate) fn normalize_duties(&mut self) {
        let mut kept = false;
        for i in 0..HUNTERS.len() {
            if self.hunter_available(i) && self.stored_duty(i) == Duty::Guard {
                if kept {
                    self.replace_duty(i, Duty::Idle);
                } else {
                    kept = true;
                }
            }
        }
    }
    pub fn hunter_on_mission(&self, i: usize) -> bool {
        if self.final_hunt_active() {
            return self.hunter_available(i);
        }
        match i {
            0 => matches!(self.chapter, 4 | 6 | 7 | 14 | 15 | 18 | 20..=23) || self.spring_escort(),
            1 => {
                self.story_guide().is_some()
                    || matches!(self.chapter, 14 | 15 | 18 | 20..=23)
                    || self.spring_escort()
            }
            2 | 3 => matches!(self.chapter, 14 | 15 | 18 | 20..=23) || self.spring_escort(),
            _ => false,
        }
    }
    pub fn mission_hunt(&self, i: usize) -> bool {
        if self.solo_final_battle() {
            return false;
        }
        self.hunter_available(i)
            && (matches!(self.chapter, 14 | 15 | 18 | 20..=23) || self.spring_escort())
            || i == 0 && self.pride.recruited && self.chapter == 4
    }
    pub fn duty_choices(&self, _hunter: usize) -> impl Iterator<Item = Duty> + use<> {
        [Duty::Hunt, Duty::Forage, Duty::Guard, Duty::Idle].into_iter()
    }
    pub fn duty_delay(&self, hunter: usize, duty: Duty) -> Option<Text> {
        if !self.hunter_available(hunter) {
            Some(Text("Not recruited yet", "尚未结识"))
        } else if self.hunter_on_mission(hunter) {
            Some(Text(
                "Story action first; assignment resumes afterwards.",
                "先完成主线行动，之后按安排行动。",
            ))
        } else if self.hunter_recovering(hunter) {
            Some(Text(
                "Assignment saved; resumes after healing.",
                "安排已保存，伤好后按安排行动。",
            ))
        } else if self.pride.stores == 0 && matches!(duty, Duty::Forage | Duty::Guard) {
            Some(Text(
                "Assignment saved; collect food to resume.",
                "安排已保存，补回食物后按安排行动。",
            ))
        } else if duty == Duty::Forage && self.pride.stores >= self.food_capacity() {
            Some(Text(
                "Stores full; solo hunting resumes when space opens.",
                "库存已满，有空位后继续独猎。",
            ))
        } else {
            None
        }
    }
    pub fn assign_duty(&mut self, hunter: usize, duty: Duty) -> bool {
        if self.final_hunt_active()
            || !self.hunter_available(hunter)
            || !self.duty_choices(hunter).any(|d| d == duty)
        {
            return false;
        }
        if duty == Duty::Guard {
            for i in 0..HUNTERS.len() {
                if i != hunter && self.stored_duty(i) == duty {
                    self.replace_duty(i, Duty::Idle);
                }
            }
        }
        self.replace_duty(hunter, duty);
        self.save_due = true;
        true
    }
    fn duty_with(&self, i: usize, proposed: Option<(usize, Duty)>) -> Duty {
        proposed.filter(|(subject, _)| *subject == i).map_or_else(
            || {
                let current = self.duty(i);
                if current == Duty::Guard && proposed.is_some_and(|(_, d)| d == current) {
                    Duty::Idle
                } else {
                    current
                }
            },
            |(_, duty)| duty,
        )
    }
    pub fn duty_holder(&self, duty: Duty, proposed: Option<(usize, Duty)>) -> Option<usize> {
        (0..HUNTERS.len()).find(|&i| {
            self.hunter_available(i)
                && !self.hunter_recovering(i)
                && self.duty_with(i, proposed) == duty
        })
    }

    pub fn cub_care(&self) -> u32 {
        u32::from(!self.work_paused() && self.duty_holder(Duty::Guard, None).is_some())
    }
    pub(crate) fn cub_needs_food(&self) -> bool {
        false
    }
    pub(crate) fn feed_cub(&mut self, meals: u32) {
        self.pride.cub_fed = (self.pride.cub_fed + meals * (1 + self.cub_care())).min(18);
    }
    pub fn forecast(&self, proposed: Option<(usize, Duty)>) -> (u32, u32) {
        let _ = proposed;
        let income = 0;
        (
            income,
            3 + (self.members() - 1) * 2 + u32::from(self.pride.cub),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::SaveData;
    const OPEN_NORTH: usize = 24;
    const OPEN_SLOPE: usize = 8;

    #[test]
    fn assignment_feedback_explains_when_saved_actions_wait() {
        let mut g = recruited();
        g.pride.recruited = true;
        g.chapter = 24;
        g.pride.health = 120.;
        g.pride.stores = 8;
        for duty in [Duty::Hunt, Duty::Forage] {
            assert!(g.assign_duty(0, duty));
            assert!(g.duty_delay(0, duty).is_none());
        }
        g.pride.stores = 0;
        assert!(g.duty_delay(0, Duty::Forage).unwrap().0.contains("food"));
        assert!(g.duty_delay(0, Duty::Hunt).is_none());
        g.pride.stores = g.food_capacity();
        assert!(g.duty_delay(0, Duty::Forage).unwrap().0.contains("full"));
        g.pride.health = 2.;
        assert!(g.duty_delay(0, Duty::Hunt).unwrap().0.contains("healing"));
        g.pride.health = 120.;
        g.chapter = 14;
        assert!(g.assign_duty(0, Duty::Forage));
        assert!(g.duty_delay(0, Duty::Forage).unwrap().0.contains("Story"));
        assert_eq!(g.duty(0), Duty::Forage);
    }

    #[test]
    fn elephant_hunt_respects_assignments_before_and_after_loading() {
        for duty in [Duty::Forage, Duty::Hunt, Duty::Guard, Duty::Idle] {
            let mut g = recruited();
            g.chapter = 11;
            g.pride.recruited = true;
            g.pride.stores = 8;
            g.sync_story();
            for member in 0..4 {
                assert!(g.assign_duty(member, duty));
            }
            let bytes = serde_json::to_vec(&SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap();
            let mut g = SaveData::decode(&bytes).unwrap().game.unwrap();
            let world = crate::world::World::with_solids(vec![]);
            for member in 0..4 {
                let expected = if duty == Duty::Guard && member < 3 {
                    Duty::Idle
                } else {
                    duty
                };
                assert_eq!(g.duty(member), expected);
                assert_eq!(g.active_duty(member), expected);
                assert!(!g.hunter_on_mission(member));
                assert!(!g.mission_hunt(member));
                assert!(g.duty_delay(member, expected).is_none());
                assert_eq!(
                    g.update_worker(member, 1. / 60., &world),
                    expected != Duty::Hunt
                );
            }
        }
    }

    #[test]
    fn story_assignments_complete_without_food_or_menu_and_resume_after_a_catch() {
        for (chapter, hunter, duty, name) in
            [(4, 0, Duty::Hunt, "塞娜"), (18, 2, Duty::Hunt, "伊玛妮")]
        {
            let mut g = recruited();
            g.chapter = chapter;
            g.pride.recruited = true;
            g.territories = [true; 3];
            g.pride.stores = 0;
            g.sync_food_log();
            let ledger = g.food_today().clone();
            g.sync_story();
            assert_eq!(g.duty(hunter), duty);
            assert_eq!(g.campaign.steps & 1, 1);
            assert_eq!(g.pride.stores, 0);
            assert_eq!(g.food_today().hunted, ledger.hunted);
            assert!(g.objective().is_some());
            assert!(!g.objective_hint().1.contains("Start"));
            assert!(g.notices.iter().any(|n| n.text.1.contains("食物储备为零")));
            let world = crate::world::World::with_solids(vec![]);
            g.tick_narrative(0.05, &world);
            assert!(g.subtitle_visible(), "chapter {}", chapter + 1);
            let s = g.narrative.subtitle.as_ref().unwrap();
            let line = &crate::narrative::DIALOGUES[s.dialogue].lines[s.line];
            assert!(line.words.1.contains(name) && line.words.1.contains("打猎"));
            assert!(
                g.dialogue_words(s.dialogue, s.line)
                    .1
                    .contains("营地已经没有剩肉")
            );
            let bytes = serde_json::to_vec(&SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap();
            let mut g = SaveData::decode(&bytes).unwrap().game.unwrap();
            assert_eq!(g.duty(hunter), duty);
            assert_eq!(
                g.active_duty(hunter),
                if duty == Duty::Hunt { duty } else { Duty::Idle }
            );
            assert_eq!(g.collect_food(1), 1);
            assert_eq!(g.active_duty(hunter), duty);
            assert!(!g.dialogue_words(chapter, 0).1.contains("食物储备为零"));
            assert!(g.assign_duty(hunter, Duty::Idle));
            g.sync_story();
            assert_eq!(
                g.duty(hunter),
                Duty::Idle,
                "do not overwrite a later player decision"
            );
        }
    }

    #[test]
    fn unfinished_saved_assignments_are_arranged_once() {
        for (chapter, hunter, duty) in [(4, 0, Duty::Hunt), (8, 1, Duty::Hunt), (18, 2, Duty::Hunt)]
        {
            let mut g = recruited();
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            g.replace_duty(hunter, Duty::Idle);
            g.campaign.steps = 6;
            let data = SaveData {
                game: Some(g),
                ..Default::default()
            };
            let mut g = SaveData::decode(&serde_json::to_vec(&data).unwrap())
                .unwrap()
                .game
                .unwrap();
            if chapter == 8 {
                assert_eq!(g.campaign.steps, 6);
                assert!(!g.hunter_available(hunter));
                assert_eq!(g.active_duty(hunter), Duty::Idle);
                g.player.pos = crate::content::NARA_SHADE;
                assert!(g.story_interact());
                assert_eq!(g.campaign.steps, 15);
            } else {
                assert_eq!(g.campaign.steps, 7);
            }
            assert_eq!(g.duty(hunter), duty);
            let count = g.notices.len();
            g.sync_story();
            assert_eq!(g.notices.len(), count);
        }
    }

    fn recruited() -> Game {
        let mut g = Game::new(1);
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g
    }

    #[test]
    fn empty_stores_do_not_stop_healthy_hunters_following() {
        let mut g = recruited();
        g.chapter = 24;
        g.pride.recruited = true;
        g.pride.stores = 0;
        g.pride.command = Duty::Hunt;
        g.pride.home_duties = [Duty::Hunt; 3];
        g.animals.clear();
        g.player.pos = V2::new(0., -25.);
        let before = [
            g.pride.pos,
            g.pride.companions[0].pos,
            g.pride.companions[1].pos,
            g.pride.companions[2].pos,
        ];
        let world = crate::world::World::new();
        for _ in 0..400 {
            world.begin_navigation_frame();
            g.update_pride(0.05, &world);
        }
        let after = [
            g.pride.pos,
            g.pride.companions[0].pos,
            g.pride.companions[1].pos,
            g.pride.companions[2].pos,
        ];
        for i in 0..4 {
            assert_eq!(g.active_duty(i), Duty::Hunt);
            assert!(
                after[i].dist(g.player.pos) < 7.,
                "hunter {i}: {:?}",
                after[i]
            );
            assert!(after[i].dist(before[i]) > 10.);
        }
        assert_eq!(g.pride.stores, 0);
    }

    #[test]
    fn den_workers_walk_their_assigned_sites_without_creating_food() {
        let mut g = recruited();
        g.chapter = 24;
        g.pride.recruited = true;
        g.pride.stores = 24;
        g.pride.command = Duty::Forage;
        g.pride.home_duties = [Duty::Forage, Duty::Guard, Duty::Idle];
        g.animals.clear();
        let world = crate::world::World::new();
        let income = g.forecast(None);
        for _ in 0..1200 {
            g.motion_phase += 0.05;
            world.begin_navigation_frame();
            g.update_pride(0.05, &world);
        }
        assert!(g.pride.pos.dist(CAMP) < 12.);
        assert!(g.pride.companions[0].pos.dist(CAMP) < 12.);
        let before = [
            g.pride.pos,
            g.pride.companions[0].pos,
            g.pride.companions[1].pos,
        ];
        for _ in 0..160 {
            g.motion_phase += 0.05;
            world.begin_navigation_frame();
            g.update_pride(0.05, &world);
        }
        let after = [
            g.pride.pos,
            g.pride.companions[0].pos,
            g.pride.companions[1].pos,
        ];
        assert_eq!(before[0], after[0]);
        assert_eq!(before[1], after[1]);
        assert!(before[2].dist(after[2]) > 1.);
        assert_eq!(g.pride.stores, 24);
        assert_eq!(g.forecast(None), income);
    }

    #[test]
    fn forecast_matches_income_and_reassignment_survives_loading() {
        let mut g = recruited();
        assert!(!Game::new(1).assign_duty(1, Duty::Guard));
        g.chapter = OPEN_NORTH;
        g.territories = [true; 3];
        g.pride.recruited = true;
        g.pride.cub = true;
        assert_eq!(g.food_plan(), (0, 12));
        assert_eq!(g.forecast(Some((1, Duty::Guard))), (0, 12));
        assert_eq!(g.food_plan(), (0, 12));
        assert!(g.assign_duty(1, Duty::Hunt));
        assert_eq!(g.food_plan(), (0, 12));
        assert!(g.assign_duty(3, Duty::Guard));
        assert!(g.assign_duty(1, Duty::Guard));
        assert_eq!(g.duty(3), Duty::Idle);
        assert!(g.assign_duty(0, Duty::Idle));
        assert_eq!(
            (
                g.food_plan(),
                g.duty_holder(Duty::Guard, None),
                g.active_duty(0)
            ),
            ((0, 12), Some(1), Duty::Idle)
        );
        assert_eq!(g.pride.stores, 0);
        let bytes = serde_json::to_vec(&SaveData {
            game: Some(g),
            ..SaveData::default()
        })
        .unwrap();
        let mut g = SaveData::decode(&bytes).unwrap().game.unwrap();
        g.pride.stores = 1;
        g.campaign.cub_food_clock = 0.99999;
        g.update_supplies(0.05);
        assert_eq!((g.pride.stores, g.pride.cub_fed), (0, 2));
        assert_eq!(
            (g.duty(0), g.duty(1), g.duty(2)),
            (Duty::Idle, Duty::Guard, Duty::Hunt)
        );
    }
    #[test]
    fn guard_doubles_growth_without_increasing_the_meal_cost() {
        let mut g = Game::new(1);
        g.pride.recruited = true;
        g.pride.cub = true;
        g.pride.stores = 3;
        g.campaign.cub_food_clock = 1.;
        let mut unguarded = g.clone();
        unguarded.update_supplies(0.);
        assert_eq!((unguarded.pride.stores, unguarded.pride.cub_fed), (2, 1));

        assert!(g.assign_duty(0, Duty::Guard));
        g.update_supplies(0.);
        assert_eq!((g.pride.stores, g.pride.cub_fed), (2, 2));
        g.pride.cub_fed = 17;
        g.campaign.cub_food_clock = 1.;
        g.update_supplies(0.);
        assert_eq!((g.pride.stores, g.pride.cub_fed), (1, 18));
        assert_eq!(g.active_duty(0), Duty::Guard);
        g.pride.stores = 0;
        assert_eq!(g.cub_care(), 0);
        assert_eq!(g.active_duty(0), Duty::Idle);
        assert_eq!(g.duty(0), Duty::Guard);
        g.pride.stores = 1;
        assert_eq!(g.active_duty(0), Duty::Guard);
    }
    #[test]
    fn saved_care_becomes_a_single_guard_and_serializes_as_guard() {
        let mut g = recruited();
        g.chapter = OPEN_NORTH;
        g.pride.recruited = true;
        g.pride.cub = true;
        g.pride.stores = 2;
        let mut saved = serde_json::to_value(SaveData {
            game: Some(g),
            ..SaveData::default()
        })
        .unwrap();
        saved["game"]["pride"]["command"] = serde_json::json!("Care");
        saved["game"]["pride"]["home_duties"][0] = serde_json::json!("Guard");
        let decoded = SaveData::decode(&serde_json::to_vec(&saved).unwrap()).unwrap();
        let g = decoded.game.as_ref().unwrap();
        assert_eq!(g.duty(0), Duty::Guard);
        assert_eq!(g.duty(1), Duty::Idle);
        assert_eq!(g.cub_care(), 1);
        assert_eq!(
            g.duty_choices(0).collect::<Vec<_>>(),
            [Duty::Hunt, Duty::Forage, Duty::Guard, Duty::Idle]
        );
        let encoded = serde_json::to_value(&decoded).unwrap();
        assert_eq!(encoded["game"]["pride"]["command"], "Guard");
        assert!(
            !serde_json::to_string(&encoded)
                .unwrap()
                .contains("\"Care\"")
        );
    }
    #[test]
    fn empty_stores_pause_harvest_without_losing_the_assignment_or_progress() {
        let mut g = recruited();
        g.chapter = OPEN_NORTH;
        g.territories = [true; 3];
        g.pride.recruited = true;
        g.pride.cub = true;
        g.player.hunger = 60.;
        g.assign_duty(1, Duty::Forage);
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 0);
        assert_eq!(g.active_duty(1), Duty::Idle);
        assert_eq!(g.duty(1), Duty::Forage);

        assert_eq!(g.collect_food(1), 1);
        assert_eq!(g.active_duty(1), Duty::Forage);
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 1);
    }
    #[test]
    fn one_hunter_per_route_and_drought_matches_the_forecast() {
        let mut g = recruited();
        g.campaign.sisters_joined = false;
        g.chapter = OPEN_SLOPE;
        g.territories = [true, true, false];
        g.pride.recruited = true;
        g.pride.cub = true;
        assert_eq!(g.food_plan(), (0, 8));
        assert!(g.assign_duty(0, Duty::Forage));
        assert_eq!(g.food_plan(), (0, 8));
        g.chapter = OPEN_NORTH;
        g.campaign.sisters_joined = true;
        g.territories[2] = true;
        assert!(g.assign_duty(3, Duty::Forage));
        assert_eq!(g.food_plan(), (0, 12));
        assert!(g.assign_duty(0, Duty::Hunt));
        assert!(g.assign_duty(3, Duty::Guard));
        assert_eq!(g.food_plan(), (0, 12));
    }
}
