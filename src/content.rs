use crate::math::V2;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Text(pub &'static str, pub &'static str);
impl Text {
    pub fn get(self, zh: bool) -> &'static str {
        if zh { self.1 } else { self.0 }
    }
}
pub struct StoryScene {
    pub chapter: usize,
    pub id: u8,
    pub illustration: u8,
    pub title: Text,
    pub lines: &'static [Text],
}
impl StoryScene {
    pub const fn bit(&self) -> u32 {
        1 << self.id
    }
    pub const fn before_action(&self) -> bool {
        matches!(self.chapter, 11 | 17 | 21)
    }
}
pub struct Chapter {
    pub title: Text,
    pub goal: Text,
    pub description: Text,
    pub hint: Text,
    pub xp: u32,
}
include!(concat!(env!("OUT_DIR"), "/screenplay.rs"));

#[cfg(test)]
mod localization_tests {
    use super::*;

    fn check(text: Text) {
        assert!(!text.get(false).trim().is_empty());
        assert!(!text.get(true).trim().is_empty());
        assert!(
            !text
                .get(false)
                .chars()
                .any(|c| ('\u{3400}'..='\u{9fff}').contains(&c)),
            "Chinese characters in English text: {}",
            text.get(false)
        );
        assert_ne!(text.get(false), text.get(true));
    }

    #[test]
    fn narration_manifest_matches_illustrated_pages_in_both_languages() {
        let manifest: serde_json::Value =
            serde_json::from_str(include_str!("../assets/audio/narration/manifest.json")).unwrap();
        let scenes = manifest["scenes"].as_array().unwrap();
        assert_eq!(scenes.len(), STORY_SCENES.len());
        for (index, (scene, recorded)) in STORY_SCENES.iter().zip(scenes).enumerate() {
            assert_eq!(recorded["chapter"], scene.chapter);
            assert_eq!(recorded["id"], scene.id);
            let lines = recorded["lines"].as_array().unwrap();
            assert_eq!(lines.len(), scene.lines.len());
            for (page, (line, text)) in scene.lines.iter().zip(lines).enumerate() {
                assert_eq!(text[0], line.0, "English scene {index}, page {page}");
                assert_eq!(text[1], line.1, "Chinese scene {index}, page {page}");
                for (lang, expected) in [("en", line.0), ("zh", line.1)] {
                    let item = manifest["items"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .find(|item| {
                            item["scene"] == index && item["page"] == page && item["lang"] == lang
                        })
                        .unwrap();
                    assert_eq!(item["text"], expected, "{lang} scene {index}, page {page}");
                }
            }
        }
    }

    #[test]
    fn all_screenplay_text_has_separate_english_and_chinese_content() {
        for chapter in CHAPTERS {
            check(chapter.title);
            check(chapter.goal);
            check(chapter.description);
            check(chapter.hint);
        }
        for scene in STORY_SCENES {
            check(scene.title);
            for &line in scene.lines {
                check(line);
            }
        }
        for dialogue in crate::narrative::DIALOGUES {
            check(dialogue.title);
            for line in dialogue.lines {
                check(line.words);
            }
        }
    }
}

pub const REGION_NAMES: [Text; 3] = [
    Text("Sungrass Plains", "日辉草原"),
    Text("Pearl Shallows", "珍珠浅滩"),
    Text("Ember Ridge", "赤岩岭"),
];
pub const CAMP: V2 = V2::new(0., 8.);
pub const LOOKOUT: V2 = V2::new(-24., -5.);
pub const WATER: V2 = V2::new(48., -12.);
pub const SPRING: V2 = V2::new(-52., -40.);
pub const PAINTED_STONES: V2 = V2::new(-34., -43.);
pub const NARA_SHADE: V2 = V2::new(-34., -36.);
pub const MIGRATION_HUNT: V2 = V2::new(22., -18.);
pub const SPRING_BANK: V2 = V2::new(SPRING.x + 1.5, SPRING.z + 6.);
pub const SPRING_WATCH: V2 = V2::new(SPRING_BANK.x, SPRING_BANK.z + 9.);
pub const SPRING_SIGN: V2 = V2::new(SPRING.x + 12., SPRING.z + 18.);
pub const SPRING_STANDOFF: V2 = V2::new(SPRING.x - 3., SPRING.z - 7.);
pub const NACRE_FORD: V2 = V2::new(42., 20.);
pub const DRY_POOL_BANK: V2 = V2::new(WATER.x - 9., WATER.z + 4.);
pub const NARA: V2 = V2::new(63., 3.);
pub const CUB_TRACK: V2 = V2::new(55., -21.);
pub const OVERLOOK: V2 = V2::new(-7., -39.);
pub const SIDE_SPRING: V2 = V2::new(SPRING.x + 13., SPRING.z);
pub const HERD_BEND: V2 = V2::new(SPRING.x + 7., SPRING.z - 6.);
pub const NORTH_TRAIL_START: V2 = V2::new(-21., -48.);
pub const HERD_TRACKS: [V2; 2] = [V2::new(-24., -62.), V2::new(-31., -72.)];
pub const RIDGE_RENDEZVOUS: V2 = V2::new(-45., -83.);
pub const CUB: V2 = V2::new(65., -30.);
pub const BOSS: V2 = V2::new(-62., -91.);
pub const WEST_BOUNDARY: V2 = V2::new(-28., 6.);
pub const THORN_HUNT_GROUND: V2 = V2::new(-64., -8.);
pub const THORN_DEN: V2 = V2::new(-68., 44.);
pub const REED_DEN: V2 = V2::new(60., 70.);
pub const ASH_DEN: V2 = V2::new(-36., 68.);
pub const STONES: [V2; 3] = [V2::new(-18., 28.), V2::new(57., 26.), THORN_HUNT_GROUND];
pub const BOUNDARY_STONES: [V2; 3] = [WEST_BOUNDARY, STONES[1], STONES[2]];
pub const DISCOVERIES: [(V2, Text); 6] = [
    (LOOKOUT, Text("Old acacia", "古金合欢树")),
    (WATER, Text("Pearl Shallows", "珍珠浅滩")),
    (THORN_HUNT_GROUND, Text("Thorn hunting ground", "荆棘猎场")),
    (PAINTED_STONES, Text("Painted stones", "彩绘岩")),
    (SPRING, Text("Splitrock spring", "裂石泉")),
    (HERD_TRACKS[0], Text("Northern ridge", "北岭山脊")),
];
pub const SKILLS: [(Text, Text); 3] = [
    (
        Text("Hunter", "猎手"),
        Text("+5 attack; stronger pounces", "+5攻击，强化扑击"),
    ),
    (
        Text("Wanderer", "远行者"),
        Text("+18 stamina; quieter stalking", "+18体力，潜行更隐蔽"),
    ),
    (
        Text("Guardian", "守护者"),
        Text("+22 health; stronger companions", "+22生命，强化同伴"),
    ),
];
pub const ACHIEVEMENTS: [(Text, Text); 10] = [
    (
        Text("First light", "初生晨光"),
        Text("Complete a hunt", "完成狩猎"),
    ),
    (
        Text("Full pantry", "储备充足"),
        Text("Collect 20 portions", "累计收集20份食物"),
    ),
    (
        Text("A pride of two", "并肩同行"),
        Text("Recruit Sena", "结识塞娜"),
    ),
    (
        Text("Small footsteps", "小小足迹"),
        Text("Rescue Nara and her cub", "救出纳拉母子"),
    ),
    (
        Text("Wayfinder", "寻路者"),
        Text("Discover all 6 landmarks", "发现全部6处地标"),
    ),
    (
        Text("Sentinel", "守望者"),
        Text("Claim 3 territories", "拥有3处领地"),
    ),
    (
        Text("Ridge sovereign", "赤岩之王"),
        Text("Defeat the ridge king", "击败赤岩之王"),
    ),
    (
        Text("Provider", "狩猎能手"),
        Text("Complete 25 hunts", "完成25次狩猎"),
    ),
    (
        Text("Family scents", "同群的气味"),
        Text("Unite four lionesses", "与四头雌狮会合"),
    ),
    (
        Text("Heart of the wild", "旷野之心"),
        Text("Finish the journey", "完成全部旅程"),
    ),
];
pub fn region(p: V2) -> usize {
    if p.z < -35. {
        2
    } else if p.x > 28. {
        1
    } else {
        0
    }
}
