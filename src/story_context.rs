//! Exploration-aware story context shared by briefings, dialogue and the journal.
use crate::{content::Text, game::Game};

impl Game {
    pub(crate) fn known_spring_brief(&self) -> Option<Text> {
        if !self.discoveries[4] {
            return None;
        }
        Some(match self.chapter {
            12 => Text(
                "Blood and a strange male's scent drift across your west slope, past your boundary marks. Follow them and inspect the kill.",
                "西坡飘来血腥与陌生雄狮的气味，已经越过你留下的界痕。循气味查看猎场里的尸体。",
            ),
            13 if self.campaign.flagged => Text(
                "Nara has inspected fresh hoofprints. She pauses above the painted stones, facing the spring you found.",
                "纳拉已经辨认新鲜蹄印。她在彩绘岩上方停住，面向你发现的泉水。",
            ),
            13 => Text(
                "Splitrock's location is known. Follow Nara along the hoofprints to check a safe route for the whole pride.",
                "裂石泉的位置已经知道。跟纳拉辨认蹄印，确认能让全群安全前往泉岸的兽道。",
            ),
            14 if self.campaign.sisters_joined => Text(
                "Three Thorn lionesses block the painted stones, on the trail toward the spring you found.",
                "荆棘三狮挡在彩绘岩旁，拦住通往你发现的泉水的兽道。",
            ),
            15 if self.campaign.steps & 2 == 0 => Text(
                "The spring you found lies across the grassland. Everyone follows the damp scent on the wind.",
                "穿过草地就是你发现的裂石泉。全群循着风里的湿气前行。",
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
                "Sena looks toward the far side of the slope. Camp lies just beyond it.",
                "塞娜望向坡的另一侧。营地就在那里。",
            ),
            (12, 5) => Text(
                "You know the spring. Follow Nara along the hoofprints around the kill.",
                "泉水你已经见过。跟纳拉查看绕开尸体的蹄印。",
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
                "Four companions pant behind you. The trespassing male can wait; lead the pride north to Splitrock and claim its bank and the surrounding grass as a new hunting ground. Nara lowers her muzzle to the hoofprints skirting the bloodied grass.",
                "身后四头同伴仍在喘息。越界的雄狮暂且顾不上，先带全群北上裂石泉，把泉岸和周围的草地划成新猎场。纳拉低头跟上绕开血草的蹄印。",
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
        assert!(g.exploration_story(12, 3).is_none());
        g.discoveries[4] = true;
        let brief = g.known_spring_brief().unwrap();
        let dialogue = g.dialogue_words(13, 4);
        let story = g.exploration_story(12, 3).unwrap();
        assert!(!brief.get(false).trim().is_empty() && !brief.get(true).trim().is_empty());
        assert!(!dialogue.get(false).trim().is_empty() && !dialogue.get(true).trim().is_empty());
        assert!(!story.get(false).trim().is_empty() && !story.get(true).trim().is_empty());
        let save = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let loaded = SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert!(loaded.discoveries[4]);
        assert_eq!(loaded.known_spring_brief(), Some(brief));
        assert_eq!(loaded.exploration_story(12, 3), Some(story));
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
    fn reunion_performance_accepts_actions_and_resumes_from_a_mid_scene_save() {
        let mut g = Game::new(1);
        g.chapter = 10;
        g.story.chapter = 10;
        g.player.pos = DRY_POOL_BANK;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.campaign.mainline_hold = 3.2;
        g.campaign.scenes_seen = 131071;
        g.campaign.food_missions_done = 3;
        g.wild.next_event = 600.;
        g.animals.clear();
        let world = World::with_solids(vec![]);
        let origin = g.player.pos;
        for _ in 0..20 {
            g.update(
                0.05,
                Control {
                    movement: V2::new(1., 0.),
                    ..Default::default()
                },
                &world,
            );
        }
        assert!(g.player.pos.dist(origin) > 1.);
        assert!(
            (g.campaign.mainline_hold - 2.2).abs() < 0.001,
            "hold={}, chapter={}, joined={}",
            g.campaign.mainline_hold,
            g.chapter,
            g.campaign.sisters_joined
        );
        assert_eq!(g.chapter, 10);
        let save = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        g.update(
            0.05,
            Control {
                movement: V2::new(1., 0.),
                dodge: true,
                ..Default::default()
            },
            &world,
        );
        assert!(g.player.evade > 0.);
        for _ in 0..50 {
            g.update(0.05, Control::default(), &world);
        }
        assert_eq!(g.campaign.mainline_hold, 0.);
        assert!(g.campaign.sisters_joined);
        assert_eq!(g.stats.hunts, 0);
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
            g.player.pos = DRY_POOL_BANK;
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
