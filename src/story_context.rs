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
                "Nara has inspected fresh hoofprints. Follow her to the lookout to check the trail past the painted stones to the spring you found.",
                "纳拉已经辨认新鲜蹄印。跟她到观察处，确认这条经过彩绘岩、通向已知泉水的路。",
            ),
            13 => Text(
                "Splitrock's location is known. Follow Nara along the hoofprints to check a safe route for the whole pride.",
                "裂石泉的位置已经知道。跟纳拉辨认蹄印，确认能让全群安全前往泉岸的兽道。",
            ),
            14 if self.campaign.sisters_joined => Text(
                "The Thorn pride blocks the painted stones. Drive off its three lionesses, then lead your companions to the spring you found.",
                "荆棘狮群挡住彩绘岩。击退三头雌狮，再带同伴前往你发现的裂石泉。",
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
                "The Ridge King would not yield. You withdrew with his scent fixed in memory. Splitrock held water; now the pride needed a safe way to reach it. Nara turned toward hoofprints skirting his marks. The whole pride followed her.",
                "赤岩之王没有退让。你记住他的气味，和同伴退回山脊前。你见过裂石泉的水，现在要让全群能安全走到那里。纳拉转向绕开他尿迹的蹄印，全群跟上她。",
            ),
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        campaign::Instinct, content::*, game::Control, pride::Duty, save::SaveData, world::World,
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
            assert_eq!(g.campaign.food_missions_done, done | 4);
            for chapter in 16..19 {
                g.chapter = chapter;
                g.begin_food_mission();
                assert!(g.food_mission().is_none());
            }
            g.chapter = 19;
            g.begin_food_mission();
            assert!(g.food_mission().is_none());
        }
    }

    #[test]
    fn reunion_call_needs_no_damage_and_companions_do_not_attack() {
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            let mut g = Game::new(1);
            g.chapter = 10;
            g.campaign.instinct = instinct;
            g.pride.recruited = true;
            g.campaign.nara_joined = true;
            g.pride.command = Duty::Hunt;
            g.animals.retain(|a| [154, 155].contains(&a.id));
            g.player.pos = NACRE_FORD;
            g.sync_story();
            let world = World::with_solids(vec![]);
            assert!(
                g.animals
                    .iter()
                    .filter(|a| [154, 155].contains(&a.id))
                    .all(|a| a.pos.dist(g.player.pos) > 66.)
            );
            for _ in 0..3600 {
                g.update_animals(0.05, &world);
                if g.animals
                    .iter()
                    .filter(|a| [154, 155].contains(&a.id))
                    .all(|a| a.arrival.is_none())
                {
                    break;
                }
            }
            g.update_pride(0.05, &world);
            for a in g.animals.iter().filter(|a| [154, 155].contains(&a.id)) {
                assert_eq!(a.health, 72.);
            }
            let health = g.player.health;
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
            assert_eq!(g.player.health, health);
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
        assert_eq!(g.forecast(None).0, 0);
        g.chapter = 18;
        assert_eq!(g.forecast(None).0, 0);
    }
}
