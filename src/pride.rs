use crate::{
    campaign::{OPEN_NORTH, OPEN_SLOPE},
    content::{SPRING, STONES, Text, WATER},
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
            Self::Hunt => Text("Hunt together", "协同狩猎"),
            Self::Forage => Text("Stock the den", "驻猎供食"),
            Self::Guard => Text("Den guard", "营地守卫"),
            Self::Idle => Text("Unassigned", "待命"),
        }
    }
}

pub const HUNTERS: [Text; 4] = [
    Text("Sena", "塞娜"),
    Text("Nara", "纳拉"),
    Text("Imani", "伊玛妮"),
    Text("Tavi", "塔维"),
];

pub(crate) const fn home_duties() -> [Duty; 3] {
    [Duty::Forage, Duty::Forage, Duty::Idle]
}

impl Game {
    pub fn hunter_available(&self, i: usize) -> bool {
        match i {
            0 => self.pride.recruited,
            1 => self.chapter >= OPEN_SLOPE,
            2 | 3 => self.chapter >= OPEN_NORTH,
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
        self.pride.stores == 0
    }
    pub fn active_duty(&self, i: usize) -> Duty {
        if self.work_paused() || !self.hunter_available(i) {
            Duty::Idle
        } else {
            self.duty(i)
        }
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
        match i {
            0 => matches!(self.chapter, 3 | 17),
            1 => matches!(self.chapter, 9 | 11),
            _ => false,
        }
    }
    pub fn duty_choices(&self, _hunter: usize) -> impl Iterator<Item = Duty> + use<> {
        [Duty::Hunt, Duty::Forage, Duty::Guard, Duty::Idle].into_iter()
    }
    pub fn assign_duty(&mut self, hunter: usize, duty: Duty) -> bool {
        if !self.hunter_available(hunter) || !self.duty_choices(hunter).any(|d| d == duty) {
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
        (0..HUNTERS.len())
            .find(|&i| self.hunter_available(i) && self.duty_with(i, proposed) == duty)
    }

    pub fn forage_route(
        &self,
        hunter: usize,
        proposed: Option<(usize, Duty)>,
    ) -> Option<(V2, u32)> {
        if !self.hunter_available(hunter) || self.duty_with(hunter, proposed) != Duty::Forage {
            return None;
        }
        let rank = (0..hunter)
            .filter(|&i| self.hunter_available(i) && self.duty_with(i, proposed) == Duty::Forage)
            .count();
        let grassland = (
            STONES[0] + V2::new(6., -4.),
            2 * u32::from(self.territories[0]),
        );
        let east = WATER + V2::new(-12., 0.);
        let ridge = SPRING + V2::new(0., 5.);
        match self.waters() {
            0 => [grassland].get(rank).copied(),
            1 => [(east, 6), grassland].get(rank).copied(),
            _ => [
                (east, 8),
                (ridge, if self.campaign.dry_today { 2 } else { 8 }),
                grassland,
            ]
            .get(rank)
            .copied(),
        }
        .filter(|(_, meals)| *meals > 0)
    }
    pub fn cub_care(&self) -> u32 {
        u32::from(!self.work_paused() && self.duty_holder(Duty::Guard, None).is_some())
    }
    pub(crate) fn cub_needs_food(&self) -> bool {
        self.pride.cub && self.pride.cub_fed < 18
    }
    pub(crate) fn feed_cub(&mut self, meals: u32) {
        self.pride.cub_fed = (self.pride.cub_fed + meals * (1 + self.cub_care())).min(18);
    }
    pub fn forecast(&self, proposed: Option<(usize, Duty)>) -> (u32, u32) {
        let income = (0..HUNTERS.len())
            .filter_map(|i| self.forage_route(i, proposed).map(|(_, meals)| meals))
            .sum();
        (
            income,
            3 + (self.members() - 1) * 2 - u32::from(self.pride.cub),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::SaveData;

    #[test]
    fn forecast_matches_income_and_reassignment_survives_loading() {
        let mut g = Game::new(1);
        assert!(!g.assign_duty(1, Duty::Guard));
        g.chapter = OPEN_NORTH;
        g.territories = [true; 3];
        g.pride.recruited = true;
        g.pride.cub = true;
        assert_eq!(g.food_plan(), (16, 12));
        assert_eq!(g.forecast(Some((1, Duty::Guard))), (8, 12));
        assert_eq!(g.food_plan(), (16, 12));
        assert!(g.assign_duty(1, Duty::Hunt));
        assert_eq!(g.food_plan(), (8, 12));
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
            ((8, 12), Some(1), Duty::Idle)
        );
        assert_eq!(g.pride.stores, 0);
        let bytes = serde_json::to_vec(&SaveData {
            game: Some(g),
            ..SaveData::default()
        })
        .unwrap();
        let mut g = SaveData::decode(&bytes).unwrap().game.unwrap();
        g.pride.stores = 1;
        g.campaign.supply_income = 0.99999;
        g.campaign.cub_food_clock = 0.99999;
        g.update_supplies(0.05);
        assert_eq!((g.pride.stores, g.pride.cub_fed), (1, 2));
        assert_eq!(
            (g.duty(0), g.duty(1), g.duty(2)),
            (Duty::Idle, Duty::Guard, Duty::Forage)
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
        let mut g = Game::new(1);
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
        let mut g = Game::new(1);
        g.chapter = OPEN_NORTH;
        g.territories = [true; 3];
        g.pride.recruited = true;
        g.pride.cub = true;
        g.player.hunger = 60.;
        g.campaign.supply_income = 0.99999;
        g.update_supplies(0.05);
        assert_eq!(g.campaign.supply_income, 0.99999);
        assert_eq!(g.pride.stores, 0);
        assert_eq!(g.active_duty(1), Duty::Idle);
        assert_eq!(g.duty(1), Duty::Forage);

        assert_eq!(g.collect_food(1), 1);
        assert_eq!(g.active_duty(1), Duty::Forage);
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 2);
        assert!(g.campaign.supply_income < 0.01);
    }
    #[test]
    fn one_hunter_per_route_and_drought_matches_the_forecast() {
        let mut g = Game::new(1);
        g.chapter = OPEN_SLOPE;
        g.territories = [true, true, false];
        g.pride.recruited = true;
        g.pride.cub = true;
        assert_eq!(g.food_plan(), (6, 8));
        assert!(g.assign_duty(0, Duty::Forage));
        assert_eq!(g.food_plan(), (8, 8));
        g.chapter = OPEN_NORTH;
        g.territories[2] = true;
        assert!(g.assign_duty(3, Duty::Forage));
        assert_eq!(g.food_plan(), (18, 12));
        assert_eq!(g.forage_route(3, None), None);
        assert!(g.assign_duty(0, Duty::Hunt));
        assert!(g.assign_duty(3, Duty::Guard));
        g.campaign.dry_today = true;
        assert_eq!(g.food_plan(), (10, 12));
    }
}
