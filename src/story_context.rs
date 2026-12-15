//! Exploration-aware story context shared by briefings, dialogue and the journal.
use crate::{content::Text, game::Game};

impl Game {
    pub(crate) fn known_spring_brief(&self) -> Option<Text> {
        if !self.discoveries[4] {
            return None;
        }
        Some(match self.chapter {
            12 => Text(
                "You know Splitrock has water. Inspect the northern scent marks to learn which routes are safe for the whole pride.",
                "你已经找到裂石泉。先查看北岭的新气味，确认哪些通路能让全群安全往返。",
            ),
            13 if self.campaign.flagged => Text(
                "Nara recognizes Imani and Kora's scent beside the same herd's tracks. Follow her to the lookout to check their route past the painted stones to the spring you found.",
                "纳拉认出伊玛妮与科拉的气味，她们跟着同一群兽经过这里。跟她到观察处，确认这条经过彩绘岩、通向已知泉水的路。",
            ),
            13 => Text(
                "Splitrock is known, but the sisters are missing. Follow Nara along the hoofprints to find them and check their route to the spring.",
                "裂石泉的位置已经知道，姊妹却仍失散。跟纳拉辨认蹄印，接回她们，并确认通往泉岸的兽道。",
            ),
            14 if self.campaign.sisters_joined => Text(
                "The sisters are together again. Lead them from the painted stones to the spring you found.",
                "姊妹已经相认。从彩绘岩带她们去你发现的裂石泉，一起确认岸边安全。",
            ),
            15 if self.campaign.steps & 2 == 0 => Text(
                "Bring everyone to the spring you found. Drive off the hyenas blocking its bank, drink together, then leave the shallows.",
                "带全群到你发现的裂石泉，赶走堵岸的鬣狗，一起饮水后离开浅洼。",
            ),
            _ => return None,
        })
    }

    pub(crate) fn exploration_dialogue(&self, chapter: usize, line: usize) -> Option<Text> {
        if !self.discoveries[4] {
            return None;
        }
        Some(match (chapter, line) {
            (12, 4) => Text(
                "Back here. We still need a safe route to Splitrock.",
                "先退回这边。还得守住去裂石泉的通路。",
            ),
            (12, 5) => Text(
                "You know the spring. Follow Nara to check the trail around the male's scent.",
                "泉水你已经见过。跟纳拉查看绕开雄狮气味的兽道。",
            ),
            (13, 4) => Text(
                "The tracks lead toward the spring you found. The herd still uses that route.",
                "蹄印通向你发现的裂石泉。兽群还在走这条通路。",
            ),
            _ => return None,
        })
    }

    pub fn exploration_story(&self, chapter: usize, page: usize) -> Option<Text> {
        if !self.discoveries[4] {
            return None;
        }
        Some(match (chapter, page) {
            (12, 3) => Text(
                "The Ridge King would not yield. You withdrew with his scent fixed in memory. Splitrock held water; now the pride needed a safe way to reach it. Nara turned toward tracks skirting his marks. The missing sisters had passed that way.",
                "赤岩之王没有退让。你记住他的气味，和同伴退回山脊前。你见过裂石泉的水，现在要让全群能安全走到那里。纳拉转向绕开他尿迹的蹄印：失散的姊妹也从这里经过。",
            ),
            (14, 3) => Text(
                "You knew where Splitrock lay, but not whether its bank could shelter the whole pride. Nara turned toward it. Sena left space for the sisters to follow. Together you set out from the painted stones to secure the known water.",
                "裂石泉的位置你已经知道，岸边能否容下全群却还要确认。纳拉转向泉水，塞娜给两姐妹留出跟来的位置。伊玛妮与科拉迈出第一步，全群从彩绘岩出发，去守住已找到的水源。",
            ),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        campaign::Instinct, content::*, game::Control, math::V2, pride::Duty, save::SaveData,
        world::World,
    };

    #[test]
    fn exploration_is_remembered_across_dialogue_illustrations_and_reload() {
        let mut g = Game::new(1);
        g.chapter = 13;
        assert!(g.known_spring_brief().is_none());
        g.discoveries[4] = true;
        assert!(g.chapter_brief().1.1.contains("位置已经知道"));
        assert!(g.dialogue_words(13, 4).1.contains("你发现的"));
        assert!(g.exploration_story(12, 3).unwrap().1.contains("见过"));
        let save = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let loaded = SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert!(loaded.discoveries[4]);
        assert!(loaded.chapter_brief().1.1.contains("位置已经知道"));
    }

    #[test]
    fn pending_old_reserve_waits_until_after_spring_hunt_and_completed_stays_done() {
        for done in [0, 4] {
            let mut g = Game::new(1);
            g.chapter = 16;
            g.campaign.food_mission = Some(2);
            g.campaign.food_missions_done = done;
            g.pride.stores = 3;
            let save = SaveData {
                game: Some(g),
                ..Default::default()
            };
            let mut g = SaveData::decode(&serde_json::to_vec(&save).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert!(g.food_mission().is_none());
            assert_eq!(g.pride.stores, 3);
            assert_eq!(g.campaign.food_missions_done, done);
            for chapter in 16..19 {
                g.chapter = chapter;
                g.begin_food_mission();
                assert!(g.food_mission().is_none());
            }
            g.chapter = 19;
            g.begin_food_mission();
            assert_eq!(g.food_mission().is_some(), done == 0);
        }
    }

    #[test]
    fn reunion_call_needs_no_damage_and_companions_do_not_attack() {
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            let mut g = Game::new(1);
            g.chapter = 14;
            g.campaign.instinct = instinct;
            g.pride.recruited = true;
            g.campaign.nara_joined = true;
            g.pride.command = Duty::Hunt;
            g.player.pos = PAINTED_STONES;
            g.sync_story();
            let world = World::with_solids(vec![]);
            g.update_pride(0.05, &world);
            for a in g.animals.iter().filter(|a| [154, 155].contains(&a.id)) {
                assert_eq!(a.health, 72.);
            }
            g.update(
                0.05,
                Control {
                    roar: true,
                    ..Default::default()
                },
                &world,
            );
            assert!(g.campaign.sisters_joined);
            assert_eq!(g.stats.hunts, 0);
            assert!(g.campaign.mainline_hold > 0.);
            assert_eq!(g.player.health, g.player.max_health());
        }
    }

    #[test]
    fn forage_numbers_stay_equal_and_sites_follow_water() {
        let mut g = Game::new(1);
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.territories[0] = true;
        g.pride.command = Duty::Forage;
        g.pride.home_duties = [Duty::Forage, Duty::Forage, Duty::Idle];
        g.chapter = 10;
        assert_eq!(g.forecast(None).0, 8);
        assert!(g.forage_route(0, None).unwrap().0.dist(MIGRATION_HUNT) < 8.);
        g.chapter = 18;
        for (dry, income) in [(false, 18), (true, 12)] {
            g.campaign.dry_today = dry;
            assert_eq!(g.forecast(None).0, income);
            for i in 0..2 {
                assert!(g.forage_route(i, None).unwrap().0.dist(SPRING) < 16.);
            }
        }
        assert_ne!(
            g.forage_route(0, None).unwrap().0,
            g.forage_route(1, None).unwrap().0
        );
        assert!(g.forage_place(SPRING + V2::new(12., 4.)).1.contains("泉东"));
    }
}
