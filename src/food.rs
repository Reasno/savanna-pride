use crate::game::Game;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoodDay {
    pub day: u32,
    pub opening: u32,
    pub partial: bool,
    pub hunted: u32,
    pub gathered: u32,
    pub gifts: u32,
    pub player_meals: u32,
    pub pride_meals: u32,
    pub shared: u32,
    pub lost: u32,
}

#[cfg(test)]
mod tests {
    use crate::{
        content::{CAMP, RIDGE_RENDEZVOUS},
        game::Game,
        save::SaveData,
    };

    #[test]
    fn hunt_gift_and_three_kinds_of_spending_reconcile_after_reload() {
        let mut game = Game::new(1);
        game.chapter = 12;
        game.player.pos = CAMP;
        game.pride.cub = true;
        assert_eq!(game.collect_food(3), 3);
        game.story_reward(11);
        assert!(game.eat());
        game.interact();
        game.chapter = 20;
        game.player.pos = RIDGE_RENDEZVOUS;
        game.interact();

        let today = game.food_today();
        assert_eq!(
            (
                today.opening,
                today.hunted,
                today.gifts,
                today.player_meals,
                today.pride_meals,
                today.shared
            ),
            (0, 3, 5, 1, 1, 2)
        );
        assert_eq!(today.closing(), 4);
        assert_eq!(today.closing(), game.pride.stores);
        let encoded = serde_json::to_vec(&SaveData {
            game: Some(game),
            ..SaveData::default()
        })
        .unwrap();
        assert_eq!(
            SaveData::decode(&encoded)
                .unwrap()
                .game
                .unwrap()
                .food_today(),
            today
        );
    }

    #[test]
    fn a_save_without_a_ledger_starts_from_its_actual_midday_balance() {
        let mut game = Game::new(1);
        game.campaign.supply_clock = 412.;
        game.time = 411.8;
        game.pride.stores = 7;
        let mut value = serde_json::to_value(SaveData {
            game: Some(game),
            ..SaveData::default()
        })
        .unwrap();
        value["game"].as_object_mut().unwrap().remove("food_ledger");
        let mut game = SaveData::decode(&serde_json::to_vec(&value).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert!(game.food_yesterday().is_none());
        assert!(game.food_today().partial);
        assert_eq!(game.food_today().opening, 7);
        game.collect_food(2);
        assert_eq!(
            (
                game.food_today().opening,
                game.food_today().hunted,
                game.food_today().closing()
            ),
            (7, 2, 9)
        );
    }
}
impl FoodDay {
    fn new(day: u32, opening: u32, partial: bool) -> Self {
        Self {
            day,
            opening,
            partial,
            hunted: 0,
            gathered: 0,
            gifts: 0,
            player_meals: 0,
            pride_meals: 0,
            shared: 0,
            lost: 0,
        }
    }
    pub fn closing(self) -> u32 {
        self.balance().clamp(0, u32::MAX as i64) as u32
    }
    fn balance(self) -> i64 {
        [self.opening, self.hunted, self.gathered, self.gifts]
            .into_iter()
            .map(i64::from)
            .sum::<i64>()
            - [self.player_meals, self.pride_meals, self.shared, self.lost]
                .into_iter()
                .map(i64::from)
                .sum::<i64>()
    }
    fn valid(self) -> bool {
        self.day > 0
            && (0..=1021).contains(&self.balance())
            && [
                self.opening,
                self.hunted,
                self.gathered,
                self.gifts,
                self.player_meals,
                self.pride_meals,
                self.shared,
                self.lost,
            ]
            .into_iter()
            .all(|n| n <= 4096)
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct FoodLedger {
    today: Option<FoodDay>,
    previous: Option<FoodDay>,
}

pub(crate) enum FoodIn {
    Hunt,
    Forage,
    Gift,
}

pub(crate) enum FoodOut {
    Player,
    Pride,
    Share,
    Loss,
}

impl Game {
    pub fn food_today(&self) -> FoodDay {
        self.food_ledger
            .today
            .filter(|d| {
                d.day == self.day && d.valid() && d.balance() == i64::from(self.pride.stores)
            })
            .unwrap_or_else(|| {
                FoodDay::new(self.day, self.pride.stores, self.campaign.supply_clock > 0.)
            })
    }
    pub fn food_yesterday(&self) -> Option<FoodDay> {
        self.food_ledger
            .previous
            .filter(|d| d.day.checked_add(1) == Some(self.day) && d.valid())
    }
    pub(crate) fn sync_food_log(&mut self) {
        self.food_ledger.today = Some(self.food_today());
        self.food_ledger.previous = self.food_yesterday();
    }
    pub(crate) fn close_food_day(&mut self) {
        self.food_ledger.previous = Some(self.food_today());
        self.day = self.day.saturating_add(1);
        self.food_ledger.today = Some(FoodDay::new(self.day, self.pride.stores, false));
    }
    pub(crate) fn add_food(&mut self, source: FoodIn, amount: u32) -> u32 {
        let added = amount.min(self.food_space());
        if added > 0 {
            let mut today = self.food_today();
            *match source {
                FoodIn::Hunt => &mut today.hunted,
                FoodIn::Forage => &mut today.gathered,
                FoodIn::Gift => &mut today.gifts,
            } += added;
            self.pride.stores += added;
            self.food_ledger.today = Some(today);
            self.save_due = true;
        }
        added
    }
    pub(crate) fn spend_food(&mut self, reason: FoodOut, amount: u32) -> u32 {
        let used = amount.min(self.pride.stores);
        if used > 0 {
            let mut today = self.food_today();
            *match reason {
                FoodOut::Player => &mut today.player_meals,
                FoodOut::Pride => &mut today.pride_meals,
                FoodOut::Share => &mut today.shared,
                FoodOut::Loss => &mut today.lost,
            } += used;
            self.pride.stores -= used;
            self.food_ledger.today = Some(today);
            self.save_due = true;
        }
        used
    }
}
