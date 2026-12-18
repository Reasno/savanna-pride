//! Non-combat actors and conditional field lines from the screenplay.
use crate::{
    campaign::{Instinct, WaterPact},
    content::*,
    game::Game,
    math::V2,
    world::{Navigation, World},
};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub speaker: Text,
    pub words: Text,
    pub gate: u8,
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn field_narration_omits_repeated_tutorials_and_unseen_finale_outcomes() {
        let mut g = Game::new(1);
        g.chapter = 20;
        g.campaign.searches = 0;
        assert_eq!(g.next_dialogue_line(20, 0), None);
        g.chapter = 22;
        assert_eq!(g.next_dialogue_line(22, 0), None);
        g.chapter = 0;
        g.campaign.steps = 3;
        assert_eq!(g.next_dialogue_line(0, 3), Some(7));
        assert!(!CHAPTERS[20].description.1.contains("瞪羚"));
        assert!(!CHAPTERS[20].description.1.contains("赤岩"));
    }

    #[test]
    fn ford_victory_dialogue_does_not_wait_for_southern_reed_guards() {
        let mut g = Game::new(1);
        g.chapter = 14;
        g.sync_story();
        g.update_wild(0.05, &World::new());
        assert!(!g.dialogue_action_ready(14, 4));
        for a in &mut g.animals {
            if crate::campaign::FORD_GUARDS.contains(&a.id) {
                a.health = 0.;
            }
        }
        assert_eq!(g.rival_alive(1), 3);
        assert!(g.dialogue_action_ready(14, 4));
    }
    #[test]
    fn hunting_briefs_and_subtitles_reveal_each_site_only_after_searching() {
        let mut g = Game::new(1);
        g.chapter = 20;
        g.campaign.food_stolen = true;
        for stage in 0..4 {
            g.campaign.searches = stage;
            let brief = g.chapter_brief().1;
            for zh in [true, false] {
                let words = brief.get(zh);
                for spoiler in [
                    "赤岩之王",
                    "Ridge King",
                    "幼狮",
                    "cub",
                    "最后一只",
                    "last gazelle",
                ] {
                    assert!(!words.contains(spoiler), "{stage}: {words}");
                }
                if stage == 0 {
                    for spoiler in [
                        "东岸",
                        "泉边",
                        "瞪羚",
                        "east",
                        "spring",
                        "gazelle",
                        "没有新的",
                        "No fresh",
                    ] {
                        assert!(!words.contains(spoiler), "{words}");
                    }
                }
            }
            assert_eq!(g.dialogue_action_ready(20, 0), stage >= 1);
            assert_eq!(g.dialogue_action_ready(20, 1), stage >= 2);
            assert_eq!(g.dialogue_action_ready(20, 2), stage >= 3);
        }
        let save = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let loaded = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(loaded.campaign.searches, 3);
        assert!(loaded.chapter_brief().1.1.contains("瞪羚"));
    }

    #[test]
    fn spring_ambush_never_identifies_the_thorn_pride() {
        let mut g = Game::new(1);
        g.chapter = 16;
        for zh in [true, false] {
            let words = g.chapter_brief().1.get(zh);
            assert!(
                !words.contains("荆棘") && !words.contains("Thorn"),
                "{words}"
            );
        }
        assert!(!g.dialogue_action_ready(16, 1));
        assert!(!g.dialogue_action_ready(16, 2));
        g.campaign.steps |= 1;
        assert!(g.dialogue_action_ready(16, 1));
        assert!(g.dialogue_action_ready(16, 2));
        for steps in [0, 1, 5, 13] {
            g.campaign.steps = steps;
            for line in 0..9 {
                for zh in [true, false] {
                    let words = g.dialogue_words(16, line).get(zh);
                    assert!(!words.contains("荆棘") && !words.contains("Thorn"));
                    assert!(!words.contains("蹄印") && !words.contains("hoofprints"));
                }
            }
        }
    }

    #[test]
    fn battle_brief_does_not_explain_unseen_branch_reinforcements() {
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            for instinct in [Instinct::Restraint, Instinct::Threat] {
                let mut g = Game::new(1);
                g.chapter = 21;
                g.campaign.pact = pact;
                g.campaign.instinct = instinct;
                for zh in [true, false] {
                    let words = g.chapter_brief().1.get(zh);
                    for spoiler in [
                        "幼狮", "cub", "荆棘", "Thorn", "共饮", "shared", "独占", "claimed",
                    ] {
                        assert!(!words.contains(spoiler), "{words}");
                    }
                }
                assert!(!g.dialogue_words(21, 0).1.contains("荆棘"));
                let mut guard =
                    crate::game::Animal::new(170, crate::game::Species::Nomad, g.player.pos, 0.);
                guard.arrival = Some(g.player.pos);
                g.animals.push(guard);
                assert!(!g.dialogue_words(21, 0).1.contains("荆棘"));
                g.animals.last_mut().unwrap().arrival = None;
                assert!(g.dialogue_words(21, 0).1.contains("荆棘"));
            }
        }
    }

    #[test]
    fn opening_briefs_describe_the_current_scene_without_a_future_checklist() {
        for chapter in 0..24 {
            let mut g = Game::new(1);
            g.chapter = chapter;
            let words = g.chapter_brief().1;
            for zh in [true, false] {
                let words = words.get(zh);
                for outline in [
                    "固定位置",
                    "按加入时间",
                    "幼狮存活时",
                    "幼狮死亡时",
                    "先与科拉，再",
                    "Your journey ends",
                    "fixed waiting",
                    "If the cub lives",
                    "If the cub died",
                    "reverse joining",
                    "then claim the second",
                ] {
                    assert!(!words.contains(outline), "{chapter}: {words}");
                }
            }
        }
    }

    #[test]
    fn the_shallows_trip_reveals_the_sisters_only_after_recognition() {
        let mut g = Game::new(1);
        g.chapter = 10;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.sync_story();
        g.player.pos = crate::content::WEST_BOUNDARY;
        for zh in [false, true] {
            let (title, brief) = g.chapter_brief();
            let hint = g.objective_hint();
            for text in [title, brief, hint] {
                let words = text.get(zh);
                for spoiler in [
                    "Imani",
                    "Kora",
                    "sisters",
                    "recogniz",
                    "伊玛妮",
                    "科拉",
                    "姐妹",
                    "相认",
                ] {
                    assert!(!words.contains(spoiler), "{words}");
                }
            }
        }
        g.player.pos = crate::content::DRY_POOL_BANK;
        assert!(g.dialogue_in_range(10, 0));
        assert!(!g.dialogue_action_ready(10, 2));
        g.campaign.sisters_joined = true;
        assert!(g.dialogue_action_ready(10, 2));
        assert!(g.dialogue_words(10, 2).1.contains("伊玛妮"));
    }
    #[test]
    fn field_animals_appear_in_their_chapters_and_keep_saved_positions() {
        for chapter in 0..=24 {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.campaign.outline = 1;
            g.campaign.sisters_joined = chapter >= 11;
            g.sync_story();
            let wildlife = serde_json::to_vec(&g.animals).unwrap();
            let actors = g.field_actors();
            for (role, first_chapter) in [
                (FieldRole::Sena, 2),
                (FieldRole::Nara, 6),
                (FieldRole::Imani, 11),
                (FieldRole::Kora, 11),
            ] {
                assert_eq!(
                    g.field_role_unlocked(role),
                    chapter >= first_chapter,
                    "chapter {chapter}, {role:?}"
                );
            }
            assert_eq!(
                actors.iter().filter(|a| a.role == FieldRole::Cub).count(),
                usize::from(chapter >= 6 && chapter != 15),
                "chapter {chapter}"
            );
            let saved = crate::save::SaveData {
                game: Some(g.clone()),
                ..Default::default()
            };
            let restored = crate::save::SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert_eq!(
                serde_json::to_vec(&restored.field_actors()).unwrap(),
                serde_json::to_vec(&actors).unwrap(),
                "reload chapter {chapter}"
            );
            assert_eq!(serde_json::to_vec(&g.animals).unwrap(), wildlife);
        }
        let mut g = Game::new(1);
        let positions: Vec<_> = g.narrative.actors.iter().map(|a| a.pos).collect();
        assert!(g.field_actors().is_empty());
        g.chapter = 6;
        assert_eq!(
            g.field_actors()
                .iter()
                .filter(|a| a.role == FieldRole::Cub)
                .map(|a| a.pos)
                .collect::<Vec<_>>(),
            positions
        );
    }
    #[test]
    fn naras_cub_uses_her_camp_site_and_never_follows_sena() {
        let mut g = Game::new(1);
        g.chapter = 9;
        g.pride.recruited = true;
        g.pride.cub = true;
        g.campaign.nara_joined = true;
        let camp_site = crate::pride::hunter_home(1) + V2::new(1.4, -1.);
        let targets = g.field_targets();
        let cub = targets
            .iter()
            .filter(|a| a.role == FieldRole::Cub)
            .next()
            .unwrap();
        assert_eq!(cub.pos, camp_site);
        g.pride.pos = WATER;
        g.player.pos = LOOKOUT;
        let targets = g.field_targets();
        assert_eq!(
            targets
                .iter()
                .filter(|a| a.role == FieldRole::Cub)
                .next()
                .unwrap()
                .pos,
            camp_site
        );
        g.pride.cub = false;
        assert_eq!(
            g.field_targets()
                .iter()
                .filter(|a| a.role == FieldRole::Cub)
                .next()
                .unwrap()
                .pos,
            CUB + V2::new(1.4, -1.)
        );
        g.campaign.instinct = Instinct::Threat;
        assert_eq!(
            g.field_actors()
                .iter()
                .filter(|a| a.role == FieldRole::Cub)
                .count(),
            0
        );
    }
    #[test]
    fn shared_bank_ally_walks_in_and_remains_at_water_after_reload() {
        let mut g = Game::new(1);
        let world = World::new();
        g.chapter = 17;
        g.player.pos = SPRING_BANK;
        g.campaign.pact = WaterPact::Separate;
        g.move_field_actors(0.05, &world);
        assert!(g.narrative.thorn_ally.is_none());
        g.campaign.pact = WaterPact::Shared;
        g.move_field_actors(0.05, &world);
        let mut prev = g.narrative.thorn_ally.as_ref().unwrap().pos;
        assert!(prev.dist(g.player.pos) > 60.);
        for _ in 0..1400 {
            g.move_field_actors(0.05, &world);
            let pos = g.narrative.thorn_ally.as_ref().unwrap().pos;
            assert!(prev.dist(pos) < 0.23);
            prev = pos;
            if pos.dist(SPRING) < 8. {
                break;
            }
        }
        assert!(prev.dist(SPRING) < 8., "{prev:?}");
        let restored: Narrative =
            serde_json::from_slice(&serde_json::to_vec(&g.narrative).unwrap()).unwrap();
        assert_eq!(restored.thorn_ally.unwrap().pos, prev);
    }
    #[test]
    fn saved_water_family_keeps_only_naras_cub() {
        let mut g = Game::new(1);
        g.chapter = 15;
        g.pride.cub = true;
        let cub = g.narrative.actors[0].clone();
        let mut keeper = cub.clone();
        keeper.role = FieldRole::Keeper;
        g.narrative.actors = vec![keeper, cub.clone(), cub.clone(), cub.clone()];
        let saved = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let restored = crate::save::SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(restored.narrative.actors.len(), 1);
        assert!(
            restored
                .field_actors()
                .iter()
                .all(|a| a.role != FieldRole::Keeper)
        );
        assert_eq!(
            restored
                .field_actors()
                .iter()
                .filter(|a| a.role == FieldRole::Cub)
                .count(),
            1
        );
    }
    #[test]
    fn water_reactions_wait_for_the_approach_in_both_instinct_branches() {
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            let mut g = Game::new(1);
            g.chapter = 15;
            g.campaign.instinct = instinct;
            g.animals.clear();
            assert_eq!(g.next_dialogue_line(15, 4), None);
            g.campaign.steps = 2;
            assert!(g.dialogue_action_ready(15, 4));
            assert_eq!(g.next_dialogue_line(15, 4), None);
            assert!(g.dialogue_words(15, 5).1.contains("狮群"));
        }
    }
    #[test]
    fn hidden_narration_keeps_its_place_until_it_can_be_read() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.animals.clear();
        g.player.pos = CAMP;
        g.tick_narrative(0.05, &world);
        let first = g.narrative.subtitle.clone().unwrap();
        g.narrative.presentation_paused = true;
        g.tick_narrative(20., &world);
        assert_eq!(
            g.narrative.subtitle.as_ref().unwrap().remaining,
            first.remaining
        );
        assert_eq!(g.narrative.next_line, 0);
        g.narrative.presentation_paused = false;
        g.tick_narrative(first.remaining + 0.1, &world);
        assert_eq!(g.narrative.next_line, 1);
        assert_eq!(g.narrative.subtitle.as_ref().unwrap().line, 1);
    }
    #[test]
    fn combat_cues_pause_field_lines_without_marking_them_read() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 3;
        g.player.pos = LOOKOUT;
        g.animals.clear();
        g.tick_narrative(0.05, &world);
        let remaining = g.narrative.subtitle.as_ref().unwrap().remaining;
        let mut enemy = crate::game::Animal::new(
            201,
            crate::game::Species::Nomad,
            LOOKOUT + V2::new(0., -4.7),
            0.,
        );
        enemy.alert = 5.;
        enemy.windup = 0.48;
        g.animals.push(enemy);
        assert!(g.combat_hint(&world).is_some());
        g.tick_narrative(20., &world);
        assert_eq!(g.narrative.subtitle.as_ref().unwrap().remaining, remaining);
        assert_eq!(g.narrative.spoken, 0);
        g.animals.clear();
        g.tick_narrative(1., &world);
        assert_eq!(
            g.narrative.subtitle.as_ref().unwrap().remaining,
            remaining - 1.
        );
    }
    #[test]
    fn chapter_briefs_follow_completed_actions_and_the_saved_water_choice() {
        let mut g = Game::new(1);
        g.chapter = 2;
        let arrival = g.chapter_brief();
        g.campaign.steps = 1;
        let marked = g.chapter_brief();
        assert_ne!(arrival.1, marked.1);
        assert!(marked.1.0.contains("Stay on your side"));
        g.chapter = 17;
        g.campaign.steps = 0;
        g.campaign.pact = WaterPact::Undecided;
        let choice = g.chapter_brief();
        g.campaign.pact = WaterPact::Shared;
        let shared = g.chapter_brief();
        assert_ne!(choice, shared);
        g.campaign.pact = WaterPact::Separate;
        let separate = g.chapter_brief();
        assert_ne!(shared, separate);
        let data = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let saved = crate::save::SaveData::decode(&serde_json::to_vec(&data).unwrap()).unwrap();
        assert_eq!(saved.game.unwrap().chapter_brief(), separate);
    }
    #[test]
    fn dialogue_waits_for_the_actions_and_filters_instinct_and_pact() {
        let mut g = Game::new(1);
        assert_eq!(g.next_dialogue_line(0, 5), None);
        g.campaign.steps = 1;
        assert_eq!(g.next_dialogue_line(0, 5), None);
        assert_eq!(g.next_dialogue_line(0, 7), None);
        g.campaign.steps = 3;
        assert_eq!(g.next_dialogue_line(0, 5), Some(7));
        g.chapter = 1;
        g.campaign.steps = 5;
        assert_eq!(g.next_dialogue_line(1, 6), None);
        g.campaign.steps = 7;
        assert!(g.dialogue_action_ready(1, 6));
        assert_eq!(g.next_dialogue_line(1, 6), None);
        g.chapter = 6;
        g.campaign.steps = 1;
        assert_eq!(g.next_dialogue_line(6, 4), None);
        g.campaign.instinct = Instinct::Threat;
        let i = g.next_dialogue_line(6, 4).unwrap();
        assert_eq!(DIALOGUES[6].lines[i].gate, 2);
        g.chapter = 17;
        g.campaign.steps = 0;
        g.campaign.pact = WaterPact::Shared;
        assert_eq!(g.next_dialogue_line(17, 3), None);
        g.campaign.steps = 4;
        assert_eq!(g.next_dialogue_line(17, 3), Some(3));
        assert_eq!(g.next_dialogue_line(17, 9), None);
        assert_eq!(g.next_dialogue_line(17, 10), None);
    }
    #[test]
    fn field_lines_wait_for_the_site_and_pause_when_the_player_leaves() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 3;
        g.sync_story();
        g.player.pos = CAMP;
        g.tick_narrative(0.05, &world);
        assert!(g.narrative.subtitle.is_none());
        g.player.pos = LOOKOUT;
        g.tick_narrative(0.05, &world);
        assert_eq!(g.narrative.subtitle.as_ref().unwrap().line, 0);
        g.tick_narrative(1., &world);
        let remaining = g.narrative.subtitle.as_ref().unwrap().remaining;
        g.player.pos = CAMP;
        g.tick_narrative(10., &world);
        assert!(!g.subtitle_visible());
        assert_eq!(g.narrative.subtitle.as_ref().unwrap().remaining, remaining);
        let saved = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        g.player.pos = LOOKOUT;
        g.tick_narrative(remaining + 0.1, &world);
        assert_eq!(g.narrative.subtitle.as_ref().unwrap().line, 1);
        assert_eq!(g.narrative.next_line, 1);
    }
    #[test]
    fn blocked_lines_do_not_allow_later_speakers_to_overtake() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 8;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.sync_story();
        g.player.pos = NARA_SHADE;
        g.pride.pos = NARA_SHADE + V2::new(-3., 2.);
        g.pride.companions[0].pos = NARA_SHADE + V2::new(3., 2.);
        g.tick_narrative(0.05, &world);
        for _ in 0..4 {
            g.tick_narrative(4.1, &world);
        }
        assert_eq!(g.narrative.next_line, 4);
        assert!(g.narrative.subtitle.is_none());
        assert_eq!(g.next_dialogue_line(8, 4), None);
        g.campaign.steps = 6;
        g.tick_narrative(0.05, &world);
        assert_eq!(g.narrative.subtitle.as_ref().unwrap().line, 4);
    }
    #[test]
    fn character_speech_waits_for_the_character_and_completed_modal_lines_stay_read() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 3;
        g.sync_story();
        g.player.pos = LOOKOUT;
        g.pride.pos = CAMP;
        g.tick_narrative(0.05, &world);
        g.tick_narrative(4.1, &world);
        assert_eq!(g.narrative.next_line, 1);
        assert!(
            g.narrative.subtitle.is_none(),
            "Sena is out of speaking range"
        );
        g.pride.pos = LOOKOUT;
        g.tick_narrative(0.05, &world);
        assert_eq!(g.narrative.subtitle.as_ref().unwrap().line, 1);
        g.narrative.subtitle = None;
        g.complete_dialogue_line(3, 1);
        g.complete_dialogue_line(3, 2);
        g.tick_narrative(4.1, &world);
        assert!(g.narrative.subtitle.is_none(), "recruitment line must wait");
        g.pride.recruited = true;
        g.tick_narrative(0.05, &world);
        assert_eq!(g.narrative.subtitle.as_ref().unwrap().line, 3);
    }
    #[test]
    fn scene_dialogue_waits_for_arrival_after_global_assignment_narration() {
        let world = World::with_solids(vec![]);
        for chapter in 0..24 {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.sync_story();
            g.player.pos = V2::new(-75., 58.);
            g.campaign.steps = 15;
            g.campaign.instinct = Instinct::Threat;
            g.campaign.pact = WaterPact::Shared;
            g.campaign.raid_started = true;
            g.campaign.raid_done = true;
            g.tick_narrative(0.05, &world);
            if chapter == 22 {
                assert!(g.finding_own_way());
                assert!(g.narrative.subtitle.is_none());
                continue;
            }
            if matches!(chapter, 4 | 18) {
                assert_eq!(g.narrative.subtitle.as_ref().unwrap().line, 0);
                g.tick_narrative(4.1, &world);
                assert_eq!(g.narrative.next_line, 1);
            }
            assert!(g.narrative.subtitle.is_none(), "chapter {}", chapter + 1);
            assert_eq!(
                g.narrative.next_line,
                if chapter == 19 {
                    5
                } else {
                    usize::from(matches!(chapter, 4 | 18))
                }
            );
        }
    }
    #[test]
    fn legacy_completed_lines_and_pending_choices_preserve_the_frontier() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 3;
        g.sync_story();
        g.player.pos = LOOKOUT;
        g.narrative.spoken_chapter = 3;
        g.narrative.spoken = 6;
        g.tick_narrative(0.05, &world);
        assert_eq!(g.narrative.next_line, 3);
        assert!(g.narrative.subtitle.is_none());
        g.chapter = 6;
        g.sync_story();
        g.narrative_chapter(false);
        g.campaign.steps = 1;
        g.player.pos = CUB;
        g.narrative.next_line = 4;
        g.tick_narrative(0.05, &world);
        assert!(g.narrative.subtitle.is_none());
        g.campaign.instinct = Instinct::Threat;
        g.tick_narrative(0.05, &world);
        let subtitle = g.narrative.subtitle.as_ref().unwrap();
        assert_eq!(DIALOGUES[6].lines[subtitle.line].gate, 2);
    }
}
pub struct Dialogue {
    pub title: Text,
    pub lines: &'static [Line],
}
include!(concat!(env!("OUT_DIR"), "/dialogues.rs"));
pub const LANDMARK_LORE: [Text; 6] = [
    Text(
        "Old tracks lead to the dry river.",
        "树下的旧卧处，离开的脚印伸向干河。阴影能留住体力，留不住空腹。",
    ),
    Text(
        "Water gathers north of this crossing. Hooves approach when the bank is quiet; a lion standing over the water keeps them away.",
        "同一段河湾，北侧积水，南侧是兽群过河的浅滩。守在水边，蹄声便远；退回草丛，兽群才肯靠近。",
    ),
    Text(
        "The Thorn pride followed the herd trail from the painted stones to Splitrock. Now starving, they guard the southern approach to water.",
        "荆棘狮群从彩绘岩沿兽径追到裂石泉，如今饥饿瘦弱，守着南侧饮水通路。",
    ),
    Text(
        "Rest beside the painted stones.",
        "爪沟间叠着旧气味。新水痕伸向裂石泉，岩壁让身体稍歇。",
    ),
    Text(
        "Wait in the grass beside the water.",
        "泉岸越安静，低头饮水的猎物越近。伏击的位置，在岸边草丛。",
    ),
    Text(
        "Follow the scent along the ridge.",
        "岩壁前有通路，山体外缘没有捷径。风里的气味，比暮色的轮廓更清楚。",
    ),
];
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Narrative {
    #[serde(default = "initial_field_actors")]
    pub actors: Vec<FieldActor>,
    pub learned: u64,
    pub crisis_started: bool,
    pub crisis_resolved: bool,
    pub spoken: u64,
    pub spoken_chapter: usize,
    pub next_line: usize,
    pub water_scene: Option<f32>,
    pub spring_herd_released: bool,
    pub thorn_ally: Option<FieldActor>,
    pub spring_standoff_herd_staged: bool,
    pub scout: Option<FieldScout>,
    pub subtitle: Option<Subtitle>,
    #[serde(skip)]
    pub requested: Option<usize>,
    #[serde(skip)]
    pub bark_cooldown: f32,
    #[serde(skip)]
    pub presentation_paused: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldScout {
    pub chapter: usize,
    pub pos: V2,
    pub yaw: f32,
    pub speed: f32,
    pub phase: f32,
    #[serde(skip)]
    pub navigation: Navigation,
}
pub const WATER_OUTLET: V2 = SPRING_BANK;
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FieldRole {
    Sena,
    Nara,
    Imani,
    Kora,
    Cub,
    Keeper,
    Stranger,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldActor {
    pub role: FieldRole,
    pub pos: V2,
    pub yaw: f32,
    pub speed: f32,
    pub phase: f32,
    pub scrape: bool,
    #[serde(skip)]
    pub navigation: Navigation,
}
pub(crate) fn initial_field_actors() -> Vec<FieldActor> {
    [(FieldRole::Cub, CUB + V2::new(1.4, -1.))]
        .into_iter()
        .map(|(role, pos)| FieldActor {
            role,
            pos,
            yaw: 0.,
            speed: 0.,
            phase: 0.,
            scrape: false,
            navigation: Navigation::default(),
        })
        .collect()
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Subtitle {
    pub dialogue: usize,
    pub line: usize,
    pub remaining: f32,
}
impl Narrative {
    pub fn remembers(&self, id: usize) -> bool {
        id < DIALOGUES.len() && self.learned & (1 << id) != 0
    }
}
impl Game {
    pub fn dialogue_words(&self, id: usize, line: usize) -> Text {
        if id == 12 && line == 1 {
            return if self.intruder_kill_species() == crate::game::Species::Elephant {
                Text(
                    "An elephant. The male's scent is on its wounds, too.",
                    "大象。伤口上也有那头雄狮的气味。",
                )
            } else {
                Text(
                    "A giraffe. The male's scent is on its wounds, too.",
                    "长颈鹿。伤口上也有那头雄狮的气味。",
                )
            };
        }
        if id == 21
            && line == 0
            && self.animals.iter().any(|a| {
                crate::final_hunt::THORN_REINFORCEMENTS.contains(&a.id)
                    && a.active()
                    && a.arrival.is_none()
                    && a.pos.dist(self.player.pos) < 18.
            })
        {
            return Text(
                "Thorn lionesses emerge beside the rocks, growling toward you.",
                "荆棘雌狮从岩石旁走出，向你发出低吼。",
            );
        }
        if id == 11 && self.hunt_species() == crate::game::Species::Giraffe {
            match line {
                1 => {
                    return Text(
                        "A giraffe grazes beneath the trees, its long legs planted in the dust.",
                        "长颈鹿在树下取食，长腿立在尘土中。",
                    );
                }
                2 => {
                    return Text(
                        "Sena approaches the giraffe's flank first.",
                        "塞娜先逼近长颈鹿侧面。",
                    );
                }
                5 => {
                    return Text(
                        "It is about to kick. Press B to evade.",
                        "它要踢击了。按 B 闪开。",
                    );
                }
                7 => {
                    return Text(
                        "The giraffe falls, leaving six portions.",
                        "长颈鹿倒下，留下六份食物。",
                    );
                }
                _ => {}
            }
        }
        if let Some(words) = self.instinct_dialogue(id, line) {
            return words;
        }
        if let Some(words) = self.exploration_dialogue(id, line) {
            return words;
        }
        if line == 0 && id == self.chapter && self.pride.stores == 0 {
            match id {
                4 => {
                    return Text(
                        "Sena crouches beside the trail. There is no meat left at camp.",
                        "塞娜伏在兽道旁。营地已经没有剩肉。",
                    );
                }
                18 => {
                    return Text(
                        "Imani follows you into the grass. There is no meat left at camp.",
                        "伊玛妮跟你走进草丛。营地已经没有剩肉。",
                    );
                }
                _ => {}
            }
        }
        DIALOGUES[id].lines[line].words
    }
    pub fn water_recovery(&self) -> f32 {
        if self.chapter >= 19 { 1. } else { 0. }
    }
    pub fn water_scene_active(&self) -> bool {
        false
    }
    pub fn dialogue_line_allowed(&self, line: &Line) -> bool {
        match line.gate {
            1 => self.campaign.instinct == Instinct::Restraint,
            2 => self.campaign.instinct == Instinct::Threat,
            3 => self.campaign.pact == WaterPact::Shared,
            4 => self.campaign.pact == WaterPact::Separate,
            5 => self.boss_dead,
            6 => self.campaign.raid_done && self.campaign.raid_loss == 0,
            7 => self.campaign.raid_done && self.campaign.raid_loss > 0,
            _ => true,
        }
    }
    pub fn next_dialogue_line(&self, id: usize, from: usize) -> Option<usize> {
        for (i, line) in DIALOGUES.get(id)?.lines.iter().enumerate().skip(from) {
            // Field speech complements the objective and scene captions.
            // Keep dialogue indices stable for saved reading progress.
            if id == self.chapter && Self::redundant_field_narration(id, i, line) {
                continue;
            }
            if !self.dialogue_line_allowed(line) {
                let pending = match line.gate {
                    1 | 2 => self.campaign.instinct == Instinct::Undecided,
                    3 | 4 => self.campaign.pact == WaterPact::Undecided,
                    5 => !self.boss_dead,
                    6 | 7 => !self.campaign.raid_done,
                    _ => false,
                };
                if pending {
                    return None;
                }
                continue;
            }
            return self.dialogue_action_ready(id, i).then_some(i);
        }
        None
    }
    fn redundant_field_narration(chapter: usize, index: usize, line: &Line) -> bool {
        line.speaker.1 == "旁白"
            && matches!(
                (chapter, index),
                (0, 3..=6)
                    | (1, 4..=6)
                    | (2, _)
                    | (3, 5..=8)
                    | (4, 3..=4 | 7..=9)
                    | (5, 2..=7)
                    | (7, 1 | 9..)
                    | (8, 5..=7)
                    | (9, 0 | 5)
                    | (10, 4..=6)
                    | (11, 2..=6 | 8..)
                    | (12, 2 | 5)
                    | (13, 2 | 4..)
                    | (14, 1..=2 | 6..)
                    | (15, 2 | 4..)
                    | (16, 1..=2 | 4..=5 | 8)
                    | (17, 0..=2 | 4..=9 | 12..)
                    | (18, 1 | 4..)
                    | (19, 2..)
                    | (20, _)
                    | (21, 1..)
                    | (22, _)
                    | (23, 0 | 5..)
            )
    }
    pub fn complete_dialogue_line(&mut self, id: usize, line: usize) {
        if id == self.chapter && self.narrative.spoken_chapter == self.chapter {
            self.narrative.spoken |= 1 << line;
            self.narrative.next_line = self.narrative.next_line.max(line + 1);
            self.save_due = true;
        }
    }
    fn dialogue_site(&self, line: usize) -> Option<V2> {
        let animal = |id| self.animals.iter().find(|a| a.id == id).map(|a| a.pos);
        Some(match self.chapter {
            0 if line < 2 => CAMP,
            0 => animal(0)?,
            1 => WATER + V2::new(-18., 8.),
            2 => WATER + V2::new(-12., 0.),
            3 if line >= 8 => CAMP,
            3 => LOOKOUT,
            4 => animal(crate::campaign::AMBUSH_ID)?,
            5 => CAMP,
            6 if line == 0 => CUB_TRACK,
            6 => CUB,
            7 if line < 2 => self.campaign.guide,
            7 => PAINTED_STONES,
            8 => NARA_SHADE,
            9 => WEST_BOUNDARY,
            10 => DRY_POOL_BANK,
            11 => animal(crate::campaign::HERD_ID)?,
            12 => crate::west_threat::WEST_THREAT,
            13 => self.campaign.guide,
            14 => PAINTED_STONES,
            16 if line == 0 => SPRING_BANK,
            16 if line < 6 => SIDE_SPRING,
            16 => self.player.pos,
            17 if self.campaign.pact == WaterPact::Separate && line >= 10 => STONES[2],
            17 => SPRING,
            18 => animal(crate::campaign::AMBUSH_ID)?,
            19 if line < 5 => SPRING_BANK,
            19 => CAMP,
            15 => SPRING_BANK,
            20 => self.objective_pos(),
            21 => self.boss_clue(),
            22 if self.finding_own_way() => self.player.pos,
            22 => self.campaign.guide,
            23 if line < 2 && !self.finding_own_way() => self.campaign.guide,
            23 => CAMP,
            _ => return None,
        })
    }
    fn dialogue_in_range(&self, id: usize, line: usize) -> bool {
        if id != self.chapter || self.retreat.is_some() || self.food_mission().is_some() {
            return false;
        }
        if matches!(id, 4 | 18) && line == 0 {
            return self.campaign.steps & 1 != 0;
        }
        let Some(_row) = DIALOGUES.get(id).and_then(|d| d.lines.get(line)) else {
            return false;
        };
        if !self
            .dialogue_site(line)
            .is_some_and(|p| p.dist(self.player.pos) <= 18.)
        {
            return false;
        }
        let role = match self.dialogue_speaker(id, line).1 {
            "塞娜" => FieldRole::Sena,
            "纳拉" => FieldRole::Nara,
            "伊玛妮" => FieldRole::Imani,
            "科拉" => FieldRole::Kora,
            "赤岩之王" => {
                return self.animals.iter().any(|a| {
                    a.id == 40 && self.ridge_king_visible() && a.pos.dist(self.player.pos) <= 18.
                });
            }
            _ => return true,
        };
        let staged = self.field_actors().into_iter().find(|a| a.role == role);
        let position = staged.map(|a| a.pos).or_else(|| match role {
            FieldRole::Sena if self.pride.recruited || self.chapter == 3 => Some(self.pride.pos),
            FieldRole::Nara if self.hunter_available(1) => Some(self.pride.companions[0].pos),
            FieldRole::Imani if self.hunter_available(2) => Some(self.pride.companions[1].pos),
            FieldRole::Kora if self.hunter_available(3) => Some(self.pride.companions[2].pos),
            _ => None,
        });
        position.is_some_and(|p| p.dist(self.player.pos) <= 12.)
    }
    pub fn subtitle_visible(&self) -> bool {
        self.narrative.subtitle.as_ref().is_some_and(|s| {
            self.dialogue_in_range(s.dialogue, s.line)
                && !Self::redundant_field_narration(
                    s.dialogue,
                    s.line,
                    &DIALOGUES[s.dialogue].lines[s.line],
                )
                && self.dialogue_line_allowed(&DIALOGUES[s.dialogue].lines[s.line])
        })
    }
    fn dialogue_action_ready(&self, chapter: usize, line: usize) -> bool {
        if chapter == 22 && (7..=10).contains(&line) {
            return false;
        }
        if chapter < self.chapter {
            return true;
        }
        if chapter != self.chapter {
            return false;
        }
        let steps = self.campaign.steps;
        match (chapter, line) {
            (0, 5..=6) => steps & 1 != 0,
            (0, 7..) => steps & 2 != 0,
            (1, 0..=4) => steps & 1 != 0,
            (1, 5) => steps & 2 != 0,
            (1, 6..) => steps & 7 == 7,
            (2, 1..=2) => steps & 1 != 0,
            (2, 3..) => steps & 2 != 0,
            (3, 3..=7) => self.pride.recruited,
            (3, 8..) => steps & 4 != 0 && self.at_den(),
            (4, 1..=4) => steps & 1 != 0,
            (4, 5..=8) => steps & 4 != 0,
            (4, 9..) => steps & 8 != 0,
            (5, 0..=2) => self.campaign.raid_started && steps & 16 == 0,
            (5, _) => self.campaign.raid_started && steps & 16 != 0,
            (6, 2..=3) => steps & 1 != 0,
            (6, 4..) => self.campaign.instinct != Instinct::Undecided,
            (7, 10..) => steps & 2 != 0,
            (7, 3..) => self.campaign.guide.dist(PAINTED_STONES) < 12.,
            (8, 6..) => steps & 8 != 0,
            (8, 4..) => steps & 6 == 6,
            (9, 1..=3) => steps & 1 != 0,
            (9, 4..) => steps & 2 != 0,
            (10, 2..=4) => self.campaign.sisters_joined,
            (10, 5..) => self.campaign.sisters_joined && self.campaign.food_missions_done & 4 != 0,
            (11, 7..) => steps & 1 != 0,
            (12, 1..=2) => steps & 2 != 0,
            (12, 3..) => steps & 1 != 0,
            (13, 1..) => self.campaign.flagged,
            (14, 3..) => self.mainline_enemies_clear(&crate::campaign::FORD_GUARDS),
            (16, 1..=5) => steps & 1 != 0,
            (16, 6..=7) => steps & 4 != 0,
            (16, 8..) => steps & 8 != 0,
            (17, 3 | 9 | 16) => steps & 4 != 0,
            (17, _) => true,
            (18, 7..) => steps & 4 != 0,
            (19, 1..=4) => false, // The standoff and decision are part of the illustrated scene.
            (19, 7..) => self.campaign.food_stolen,
            (19, 5..) => steps & 1 != 0 && self.campaign.raid_started,
            (15, 4..=5) => steps & 2 != 0 && self.mainline_enemies_clear(&[140, 141]),
            (15, 6..) => steps & 4 != 0,
            (20, 0) => self.campaign.searches >= 1,
            (20, 1) => self.campaign.searches >= 2,
            (20, 2) => self.campaign.searches >= 3,
            (20, 3..=6) => self.campaign.searches >= 3,
            (20, 7..) => self.campaign.final_chase == 3,
            (23, 2..) => self.campaign.flagged,
            _ => true,
        }
    }
    fn field_role_unlocked(&self, role: FieldRole) -> bool {
        if self.solo_final_battle()
            && matches!(
                role,
                FieldRole::Sena | FieldRole::Nara | FieldRole::Imani | FieldRole::Kora
            )
        {
            return false;
        }
        match role {
            FieldRole::Keeper => false,
            FieldRole::Cub => {
                (self.chapter >= 6 || self.pride.cub)
                    && !self.cub_killed()
                    && (self.chapter != 15 || self.pride.cub)
            }
            FieldRole::Sena => self.chapter >= 2 || self.pride.recruited,
            FieldRole::Nara => self.chapter >= 6 || self.hunter_available(1),
            FieldRole::Imani | FieldRole::Kora => self.hunter_available(2),
            FieldRole::Stranger => true,
        }
    }
    /// Field actors have no health or combat collision.
    pub fn field_actors(&self) -> Vec<FieldActor> {
        let mut actors: Vec<_> = self
            .nara_cub_actor()
            .into_iter()
            .filter(|a| self.field_role_unlocked(a.role))
            .collect();
        for mut a in self
            .field_targets()
            .into_iter()
            .filter(|a| a.role != FieldRole::Cub && a.role != FieldRole::Keeper)
            .filter(|a| self.field_role_unlocked(a.role))
        {
            let (pos, yaw, speed, phase) = match a.role {
                FieldRole::Sena => (
                    self.pride.pos,
                    self.pride.yaw,
                    self.pride.speed,
                    self.pride.stride_phase,
                ),
                _ => {
                    let i = match a.role {
                        FieldRole::Nara => 0,
                        FieldRole::Imani => 1,
                        _ => 2,
                    };
                    let c = &self.pride.companions[i];
                    (c.pos, c.yaw, c.speed, c.stride_phase)
                }
            };
            a.pos = pos;
            a.yaw = yaw;
            a.speed = speed;
            a.phase = phase;
            actors.push(a);
        }
        if let Some(ally) = &self.narrative.thorn_ally {
            actors.push(ally.clone());
        }
        if let Some(a) = &self.wild.rescue_lioness {
            actors.push(FieldActor {
                role: FieldRole::Stranger,
                pos: a.pos,
                yaw: a.yaw,
                speed: a.speed,
                phase: a.phase,
                scrape: !a.leaving && self.encounter_alive() > 0,
                navigation: Navigation::default(),
            });
        }
        actors
    }
    fn nara_cub_actor(&self) -> Option<FieldActor> {
        self.narrative
            .actors
            .iter()
            .rev()
            .find(|a| a.role == FieldRole::Cub)
            .cloned()
            .or_else(|| initial_field_actors().pop())
    }
    pub(crate) fn normalize_field_actors(&mut self) {
        self.narrative.actors = self.nara_cub_actor().into_iter().collect();
    }
    pub(crate) fn spring_arrival_hint(&self) -> Option<Text> {
        [
            (
                FieldRole::Sena,
                self.pride.pos,
                Text("Wait for Sena at the bank", "等塞娜到岸"),
            ),
            (
                FieldRole::Nara,
                self.pride.companions[0].pos,
                Text("Wait for Nara at the bank", "等纳拉到岸"),
            ),
            (
                FieldRole::Imani,
                self.pride.companions[1].pos,
                Text("Wait for Imani at the bank", "等伊玛妮到岸"),
            ),
            (
                FieldRole::Kora,
                self.pride.companions[2].pos,
                Text("Wait for Kora at the bank", "等科拉到岸"),
            ),
        ]
        .into_iter()
        .find_map(|(role, pos, hint)| {
            self.water_actor_site(role)
                .filter(|site| site.dist(pos) >= 0.8)
                .map(|_| hint)
        })
    }
    pub(crate) fn water_actor_site(&self, role: FieldRole) -> Option<V2> {
        if self.chapter == 15 && !self.mainline_enemies_clear(&[140, 141]) {
            return None;
        }
        match (self.chapter, role) {
            (2, FieldRole::Sena) => Some(WATER + V2::new(-8., -5.)),
            (15, FieldRole::Sena) => Some(SPRING_BANK + V2::new(-3., 0.)),
            (15, FieldRole::Nara) => Some(SPRING_BANK + V2::new(0., 1.)),
            (15, FieldRole::Imani) => Some(SPRING_BANK + V2::new(-5., 2.)),
            (15, FieldRole::Kora) => Some(SPRING_BANK + V2::new(3., 2.)),
            _ => None,
        }
    }
    pub(crate) fn field_destination(&self, role: FieldRole) -> Option<V2> {
        self.field_targets()
            .into_iter()
            .find(|a| a.role == role)
            .map(|a| {
                if role == FieldRole::Nara && self.story_guide().is_some() {
                    if self.guide_walking() {
                        self.story_guide().unwrap().1
                    } else {
                        self.pride.companions[0].pos
                    }
                } else {
                    a.pos
                }
            })
    }
    pub(crate) fn move_field_actors(&mut self, dt: f32, world: &World) {
        if self.chapter >= 17 && self.campaign.pact == WaterPact::Shared {
            let bank = SPRING + V2::new(-4., -5.);
            let body = crate::world::Body::LION.scaled(0.86);
            let access = self.access();
            let ally = self.narrative.thorn_ally.get_or_insert_with(|| {
                let pos = crate::continuity::wildlife_entry(world, self.player.pos, bank, 0., body);
                FieldActor {
                    role: FieldRole::Keeper,
                    pos,
                    yaw: (bank - pos).angle(),
                    speed: 0.,
                    phase: 0.,
                    scrape: false,
                    navigation: Navigation::default(),
                }
            });
            let before = ally.pos;
            let distance = before.dist(bank);
            if distance > 0.35 {
                (ally.pos, ally.yaw) = world.navigate(
                    access,
                    &mut ally.navigation,
                    before,
                    ally.yaw,
                    bank,
                    (3.9 * dt).min(distance),
                    body,
                    dt,
                    |_| true,
                );
            } else {
                ally.yaw = (SPRING - ally.pos).angle();
            }
            ally.speed = ally.pos.dist(before) / dt.max(0.0001);
            ally.phase += ally.speed * dt * 2.;
        }
        self.normalize_field_actors();
        let targets: Vec<_> = self
            .field_targets()
            .into_iter()
            .filter(|a| a.role == FieldRole::Cub)
            .collect();
        if self.narrative.actors.is_empty() {
            for (role, pos) in [(FieldRole::Cub, CUB + V2::new(1.4, -1.))] {
                self.narrative.actors.push(FieldActor {
                    role,
                    pos: world.resolve_body(
                        pos,
                        0.,
                        crate::world::Body::LION.scaled(if role == FieldRole::Cub {
                            0.35
                        } else {
                            0.86
                        }),
                    ),
                    yaw: 0.,
                    speed: 0.,
                    phase: 0.,
                    scrape: false,
                    navigation: Navigation::default(),
                });
            }
        }
        let access = self.access();
        for (i, a) in self.narrative.actors.iter_mut().enumerate() {
            let target = targets.get(i).map_or(CAMP, |a| a.pos);
            let before = a.pos;
            let body =
                crate::world::Body::LION.scaled(if a.role == FieldRole::Cub { 0.35 } else { 0.86 });
            let travel = (dt * 4.2).min(before.dist(target));
            // These actors follow short local waypoints; navigation state
            // belongs to each moving body rather than a chapter's stand-in.
            (a.pos, a.yaw) = world.navigate(
                access,
                &mut a.navigation,
                before,
                a.yaw,
                target,
                travel,
                body,
                dt,
                |_| true,
            );
            a.speed = a.pos.dist(before) / dt;
            a.phase += a.speed * dt * 2.;
            a.scrape = a.role == FieldRole::Cub && a.speed < 0.1;
        }
    }
    fn field_targets(&self) -> Vec<FieldActor> {
        let mut actors = Vec::new();
        let mut add = |role, pos: V2, target: V2, speed: f32| {
            actors.push(FieldActor {
                role,
                pos,
                yaw: (target - pos).angle(),
                speed,
                phase: self.motion_phase * 5.,
                scrape: false,
                navigation: Navigation::default(),
            });
        };
        for role in [
            FieldRole::Sena,
            FieldRole::Nara,
            FieldRole::Imani,
            FieldRole::Kora,
        ] {
            if let Some(site) = self.water_actor_site(role) {
                add(role, site, self.player.pos, 0.);
            }
        }
        if self.chapter == 15 && self.pride.cub && !self.cub_killed() {
            let mother = self.pride.companions[0].pos;
            add(FieldRole::Cub, mother + V2::new(1.4, -1.), mother, 0.);
        }
        if matches!(self.chapter, 6 | 7) {
            let mother = if self.chapter == 6 {
                CUB
            } else {
                self.campaign.guide
            };
            let walking = self.chapter == 7 && self.guide_walking();
            let target = self.story_guide().map_or(self.player.pos, |(_, to)| to);
            add(
                FieldRole::Nara,
                mother,
                target,
                if walking { 4.2 } else { 0. },
            );
            if !self.cub_killed() {
                add(
                    FieldRole::Cub,
                    mother + V2::new(1.4, -1.),
                    target,
                    if walking { 4.2 } else { 0. },
                );
            }
            if self.chapter == 6 && self.campaign.steps & 1 != 0 {
                add(
                    FieldRole::Sena,
                    mother + V2::new(-2., 0.),
                    self.player.pos,
                    0.,
                );
            }
        } else if let Some((from, to)) = self.story_guide() {
            add(
                FieldRole::Nara,
                from,
                to,
                if self.guide_walking() { 4.2 } else { 0. },
            );
            if self.chapter == 23 && self.pride.cub {
                add(
                    FieldRole::Cub,
                    from + V2::new(1.4, -1.),
                    to,
                    if self.guide_walking() { 4.2 } else { 0. },
                );
            }
        }
        if !self.cub_killed() && !matches!(self.chapter, 6 | 7 | 8 | 15) {
            let site = if self.pride.cub {
                crate::pride::hunter_home(1) + V2::new(1.4, -1.)
            } else {
                CUB + V2::new(1.4, -1.)
            };
            add(FieldRole::Cub, site, site, 0.);
        }
        if self.chapter == 10 && self.campaign.sisters_joined {
            add(
                FieldRole::Imani,
                DRY_POOL_BANK + V2::new(-2., 1.),
                self.player.pos,
                0.,
            );
            add(
                FieldRole::Kora,
                DRY_POOL_BANK + V2::new(2., 1.),
                self.player.pos,
                0.,
            );
        }
        let gathering = match self.chapter {
            8 => Some(NARA_SHADE),
            9 => Some(WEST_BOUNDARY),
            10 => Some(DRY_POOL_BANK),
            12 => Some(crate::west_threat::WEST_THREAT),
            16 => Some(SIDE_SPRING),
            _ => None,
        };
        if let Some(site) = gathering {
            if self.pride.recruited {
                add(
                    FieldRole::Sena,
                    site + V2::new(-3., 2.),
                    self.player.pos,
                    0.,
                );
            }
            if self.campaign.nara_joined || self.chapter == 8 {
                add(FieldRole::Nara, site + V2::new(3., 2.), self.player.pos, 0.);
                if self.chapter == 8 && self.pride.cub && !self.cub_killed() {
                    let mother = site + V2::new(3., 2.);
                    add(FieldRole::Cub, mother + V2::new(1.4, -1.), mother, 0.);
                }
            }
            if self.chapter >= 11 && self.campaign.sisters_joined {
                add(
                    FieldRole::Imani,
                    site + V2::new(-5., 4.),
                    self.player.pos,
                    0.,
                );
                add(FieldRole::Kora, site + V2::new(5., 4.), self.player.pos, 0.);
            }
        }
        if self.finding_own_way() {
            for (member, role) in [
                FieldRole::Sena,
                FieldRole::Nara,
                FieldRole::Imani,
                FieldRole::Kora,
            ]
            .into_iter()
            .enumerate()
            {
                let site = if self.chapter == 23 || self.campaign.return_talks & (1 << member) != 0
                {
                    crate::pride::hunter_home(member)
                } else {
                    self.return_hunter_site(member)
                };
                add(role, site, self.player.pos, 0.);
            }
        }
        for actor in &mut actors {
            if actor.role == FieldRole::Cub && actor.speed == 0. {
                actor.scrape = true;
            }
        }
        for (role, available, pos) in [
            (FieldRole::Sena, self.pride.recruited, LOOKOUT),
            (FieldRole::Nara, self.hunter_available(1), CUB),
            (
                FieldRole::Imani,
                self.hunter_available(2),
                PAINTED_STONES + V2::new(-2., 1.),
            ),
            (
                FieldRole::Kora,
                self.hunter_available(3),
                PAINTED_STONES + V2::new(2., 1.),
            ),
        ] {
            if !available && !actors.iter().any(|a| a.role == role) {
                actors.push(FieldActor {
                    role,
                    pos,
                    yaw: 0.,
                    speed: 0.,
                    phase: 0.,
                    scrape: false,
                    navigation: Navigation::default(),
                });
            }
        }
        actors
    }
    pub fn remember_dialogue(&mut self, id: usize, _speak: bool) {
        if id >= DIALOGUES.len() {
            return;
        }
        let fresh = !self.narrative.remembers(id);
        self.narrative.learned |= 1 << id;
        self.save_due |= fresh;
    }
    pub fn narrative_chapter(&mut self, speak: bool) {
        if self.food_mission().is_some() {
            return;
        }
        if self.narrative.spoken_chapter != self.chapter {
            self.narrative.spoken_chapter = self.chapter;
            self.narrative.spoken = 0;
            self.narrative.next_line = 0;
            self.narrative.subtitle = None;
        }
        if self.chapter < DIALOGUES.len() {
            self.remember_dialogue(self.chapter, speak);
        }
    }
    pub fn field_dialogue(&self) -> Option<usize> {
        let id = self.chapter;
        let line = self.next_dialogue_line(id, self.narrative.next_line)?;
        (self.at_den() && self.dialogue_in_range(id, line)).then_some(id)
    }
    pub fn request_dialogue(&mut self, id: usize) {
        self.remember_dialogue(id, false);
        self.narrative.requested = Some(id);
    }
    pub fn tick_narrative(&mut self, dt: f32, world: &World) {
        if self.food_mission().is_some() {
            self.narrative.subtitle = None;
            return;
        }
        self.narrative_chapter(false);
        if self.chapter == 19 && self.campaign.steps & 1 != 0 {
            self.narrative.next_line = self.narrative.next_line.max(5);
        }
        // Existing saves may have completed lines beyond an earlier blocked
        // line. Continue after that point rather than inserting it afterward.
        let completed = (64 - self.narrative.spoken.leading_zeros()) as usize;
        self.narrative.next_line = self.narrative.next_line.max(completed);
        self.narrative.scout = None;
        self.narrative.water_scene = None;
        self.narrative.bark_cooldown = (self.narrative.bark_cooldown - dt).max(0.);
        if self.narrative.requested.is_some()
            || self.narrative.presentation_paused
            || self.combat_hint(world).is_some()
        {
            return;
        }
        if self.tick_instinct_camp(dt) {
            return;
        }
        if let Some(s) = self.narrative.subtitle.as_ref() {
            if s.line < self.narrative.next_line
                || s.dialogue != self.chapter
                || DIALOGUES
                    .get(s.dialogue)
                    .and_then(|d| d.lines.get(s.line))
                    .is_none_or(|line| Self::redundant_field_narration(s.dialogue, s.line, line))
                || !s.remaining.is_finite()
            {
                self.narrative.subtitle = None;
            } else if !self.subtitle_visible() {
                return;
            } else {
                let mut s = self.narrative.subtitle.take().unwrap();
                s.remaining -= dt;
                if s.remaining > 0. {
                    self.narrative.subtitle = Some(s);
                    return;
                }
                self.complete_dialogue_line(s.dialogue, s.line);
            }
        }
        if self.narrative.subtitle.is_none() && self.chapter < DIALOGUES.len() {
            if let Some(line) = self
                .next_dialogue_line(self.chapter, self.narrative.next_line)
                .filter(|&line| self.dialogue_in_range(self.chapter, line))
            {
                self.narrative.subtitle = Some(Subtitle {
                    dialogue: self.chapter,
                    line,
                    remaining: 4.,
                });
            }
        }
    }
    pub fn missed_hunt_line(&mut self) {
        if self.narrative.bark_cooldown == 0. {
            self.notice(Text("Wait for the flank.", "等目标露出侧面，再扑击。"));
            self.narrative.bark_cooldown = 30.;
        }
    }
    pub fn field_memories(&self) -> Vec<(Text, Text)> {
        let mut memories: Vec<_> = DIALOGUES
            .iter()
            .enumerate()
            .filter(|(i, _)| self.narrative.remembers(*i))
            .map(|(_, d)| (d.title, d.lines[0].words))
            .collect();
        memories.extend(
            DISCOVERIES
                .iter()
                .zip(LANDMARK_LORE)
                .enumerate()
                .filter(|(i, _)| self.discoveries[*i])
                .map(|(_, ((_, title), lore))| (*title, lore)),
        );
        memories
    }
    pub fn memory_dialogue(&self, index: usize) -> Option<usize> {
        (0..DIALOGUES.len())
            .filter(|i| self.narrative.remembers(*i))
            .nth(index)
    }
    pub fn crisis_position(&self) -> V2 {
        CAMP + V2::new(0., -22.)
    }
}
