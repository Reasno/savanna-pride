//! Narrative and staging consequences of the ravine choice.
use crate::{content::*, game::Game, provisions::FoodMission};

impl Game {
    pub(crate) fn tick_instinct_camp(&mut self, dt: f32) -> bool {
        if !self.cub_killed() || !self.campaign.nara_joined || !self.at_den() {
            return false;
        }
        if self.campaign.instinct_camp_remaining > 0. {
            self.campaign.instinct_camp_remaining =
                (self.campaign.instinct_camp_remaining - dt).max(0.);
            return self.campaign.instinct_camp_remaining > 0.;
        }
        let bit = if self.wet_season() {
            4
        } else if self.campaign.sisters_joined {
            2
        } else {
            1
        };
        if self.campaign.instinct_camp_seen & bit == 0 {
            self.campaign.instinct_camp_seen |= bit;
            self.campaign.instinct_camp_remaining = 12.;
            self.save_due = true;
            return true;
        }
        false
    }

    pub fn instinct_camp_words(&self) -> Option<Text> {
        if !self.cub_killed() || !self.at_den() || self.campaign.instinct_camp_remaining <= 0. {
            return None;
        }
        Some(if self.wet_season() {
            Text(
                "Dry river grass is in the wind. Sena lies in familiar shade. Nara lifts her head on the other side, then lies back beside her sisters.",
                "干河的草味，到了。塞娜在熟悉的阴影里卧下。纳拉在另一侧抬了抬头，又卧回姊妹身旁。",
            )
        } else if self.campaign.sisters_joined {
            Text(
                "Sena comes to you first. Nara, Imani and Kora scent one another's cheeks. You lie on the outside; Nara remains beside her sisters.",
                "塞娜先靠近你。纳拉、伊玛妮与科拉闻过彼此的脸颊。你在外侧卧下，纳拉仍留在姊妹身边。",
            )
        } else {
            Text(
                "Nara scents the camp's edge: hyenas passed here. She stops beside Sena. You withdraw, leaving space at the resting ground.",
                "纳拉先闻过营地边缘：这侧有鬣狗走过。她在塞娜身旁停下。你退开，留出卧处的距离。",
            )
        })
    }
    pub fn instinct_performance_text(&self) -> Option<Text> {
        (self.campaign.instinct_performance > 0.).then_some(
            if self.campaign.instinct_performance > 2.6 {
                Text(
                    "You pounce. Sena cannot stop you.",
                    "你扑了过去。塞娜没能拦住你。",
                )
            } else {
                Text(
                    "The cub is dead. Nara lowers her muzzle against it.",
                    "幼崽死了。纳拉低下头，鼻端贴着它。",
                )
            },
        )
    }
    pub fn instinct_brief(&self) -> Option<(Text, Text)> {
        if !self.cub_killed() {
            return None;
        }
        Some(match self.chapter {
            6 => (
                Text("Silence in the ravine", "沟谷里的沉默"),
                Text(
                    "The cub is dead. Nara will leave with Sena, keeping her distance from you.",
                    "幼崽死了。纳拉将随塞娜离开，与你保持距离。",
                ),
            ),
            7 => (
                Text("Escort Nara to safety", "护送纳拉到安全处"),
                Text(
                    "Hyenas still follow. Nara only trusts Sena. Reach the painted stones, drive off pursuers and leave room for her to eat.",
                    "鬣狗仍在尾随。纳拉只肯跟着塞娜；护送她到彩绘岩，赶走追兵，再让出进食的位置。",
                ),
            ),
            8 => (
                Text("Keep your distance from Nara", "与纳拉保持距离"),
                Text(
                    "Nara has reached safety but still keeps her distance. Crouch beneath the acacia beside the painted stones, call softly, then leave room beside the food. She will stay with Sena before joining the pride.",
                    "纳拉已到安全处，却仍与你保持距离。到彩绘岩旁的金合欢树下收低身体、轻吼，再让出食物旁的位置；让她能安心留在塞娜身旁，再加入狮群。",
                ),
            ),
            9 if self.campaign.steps & 3 != 3 => (
                Text("Secure the west slope for the pride", "为狮群守住西坡"),
                Text(
                    "Nara has stayed. The west slope guards the camp's western border. An unfamiliar male's scent drifts down through the windward gap along its crest. Mark the stone and inspect its border to close that flank.",
                    "纳拉已经留下。西坡守着营地西面的边界，陌生雄狮气味会沿这片坡顶的上风口压下来。到领地石留下气味、查看边界，先把这片侧翼封住。",
                ),
            ),
            13 if self.campaign.flagged => (
                Text("Trace the sisters' trail", "辨认姊妹的去向"),
                Text(
                    "Nara tells Sena that Imani and Kora followed the same herd. Keep your distance and follow her to the lookout above the painted stones, toward Splitrock.",
                    "纳拉告诉塞娜，伊玛妮与科拉跟着同一群兽走过这里。留出距离，跟她到观察处，辨认经过彩绘岩、通向裂石泉的蹄印。",
                ),
            ),
            13 => (
                Text("Follow the sisters' tracks", "循迹寻找姊妹"),
                Text(
                    "The northern route is blocked and the shallows are dry. Nara answers Sena and follows the trail toward the spring for her sisters. Keep your distance and check the route with them.",
                    "北路被堵住，浅滩已经干涸。纳拉回应塞娜，为失散姊妹辨认通往泉水的路。她没有靠近你。留出距离，跟她们查看兽道。",
                ),
            ),
            17 => (
                Text("Secure water for the sisters", "为姊妹守住水源"),
                Text(
                    "Nara leads for her sisters' survival and stays beside Sena. Confirm the shared border, or defeat the Thorn guard and mark the hunting ground, according to your choice.",
                    "纳拉为姊妹的生存辨路，仍留在塞娜身旁。按已选路线确认共饮边界，或击退荆棘守卫后宣示猎场。",
                ),
            ),
            22 => (
                Text(
                    "Read the trail and leave the battlefield",
                    "辨认来路，离开战场",
                ),
                Text(
                    "The Ridge King has fallen. Nara will not lead you. Read the familiar junctions and return toward Splitrock.",
                    "赤岩之王已经倒下。你精疲力竭，纳拉却没有走到前方。沿来时的通路辨认路口，返回裂石泉方向。",
                ),
            ),
            23 => (
                Text("Reunite and climb the camp rock", "回营相聚，登上营地石顶"),
                Text(
                    "The ridge is behind you. Follow the dry river trail yourself, reunite at camp, then climb the rock's side slope to look over your shared home.",
                    "你们已走出北岭，水源和猎场都留住了。沿干河通路回营相聚，再沿石块侧坡登顶，望向共同守住的家。",
                ),
            ),
            _ => return None,
        })
    }

    pub fn instinct_story(&self, chapter: usize, page: usize) -> Option<Text> {
        if (chapter, page) == (19, 3) {
            return Some(self.spring_return_words());
        }
        if !self.cub_killed() {
            return None;
        }
        Some(match (chapter, page) {
            (7, 0) => Text(
                "Beneath the painted stones, Nara stopped close to Sena. There was no cub beneath her now, yet she still looked back as she crossed the grass. When you approached, she turned and pressed her forepaws into the earth.",
                "彩绘岩下，纳拉贴着塞娜停住。她腹下空着，走过草丛时却仍会回头。你靠近一步，她便转过身，把前爪压进土里。",
            ),
            (7, 1) => Text(
                "You withdrew to the other side of the meat. Nara did not eat at once. Only when Sena lay down did she bite, then raise her eyes to watch you.",
                "你退到残肉另一侧。纳拉没有立刻进食。塞娜先伏下来，她才低头咬下一口，又抬眼盯住你。",
            ),
            (7, 2) => Text(
                "Sena brushed Nara's muzzle with her cheek. Nara closed her eyes briefly and leaned into the familiar scent. When Sena returned to you, Nara remained by the rocks.",
                "塞娜用脸颊擦过纳拉的鼻端。纳拉闭了一下眼，靠住这股熟悉的气味。等塞娜退向你时，她留在岩壁旁，没有跟过来。",
            ),
            (7, 3) => Text(
                "Night fell; hyenas still called in the distance. Nara lay beside Sena, keeping space from you. The rocks sheltered a third adult lion. Whenever you moved, she raised her head.",
                "天暗了，鬣狗的叫声还在远处。纳拉在塞娜身旁卧下，留住一段与你的距离。岩壁前容下了第三头成年狮。你一动，她便抬头。",
            ),
            (14, 2) => Text(
                "The sisters looked at you and stopped. You stepped aside, leaving them room to reunite. Only when Sena returned to your side did Imani venture closer and sniff your mane. Nara leaned against Kora's neck, keeping her distance from you.",
                "两姐妹看向你，又停住。你向外侧退开，把重聚的位置留给她们。塞娜回到你身旁，伊玛妮才试着靠近，闻过你的鬃毛。纳拉贴着科拉的颈侧，仍与你留着距离。",
            ),
            (17, 1) => Text(
                "Nara stood beside her sisters and answered Sena's low call. You held back. Protecting this water could keep them alive together; it did not bring her closer to you.",
                "纳拉站在姊妹身旁，回应塞娜的低吼。你留在后面。守住这处水能让她们共同活下去，却没有让她走近你。",
            ),
            (22, 1) => Text(
                "Nara raised her head and scented the ridge wind. She knew this way. You growled, waiting for her to lead as she had when seeking water. She glanced at you, then turned to stand beside Kora.",
                "纳拉抬起头，闻着掠过山脊的风。她认得这条来路。你朝她低吼，等她像寻找水源时那样走到前方。她看了你一眼，转身停在科拉身旁。",
            ),
            (22, 2) => Text(
                "You waited a little longer. Nara did not move. In the ravine she had waited a long time beside a small, motionless body. Now she stood a few paces away and did not answer your growl.",
                "你又等了一会儿。纳拉没有动。沟谷里，她也曾守着一具不再动弹的小小身体，等了很久。此刻她站在几步之外，没有回应你的低吼。",
            ),
            (22, 3) => Text(
                "Sena remained beside you. You lowered your muzzle to find your old scent between the stones and tried a step. No figure waited ahead. You had to find this part of the way yourself.",
                "塞娜仍留在你身侧。你低下头，从石缝里辨认来时留下的气味，试着迈出一步。前方没有等候你的身影。这一段路，你得自己找。",
            ),
            (23, 0) => Text(
                "The evening wind crossed the dry river, carrying the scent of camp. You walked slowly along the familiar bank. The distant resting ground was still blurred, but you finally knew the path beneath your feet.",
                "晚风穿过干河，把营地草木的气味送来。你沿着熟悉的河岸慢慢走。远处的卧地仍看不清，脚下的路却终于认得了。",
            ),
            (23, 1) => Text(
                "You returned to camp. Sena approached first and brushed your mane as when you first shared meat. Imani and Kora stopped in the shade. Nara circled to her sisters, leaving space between you.",
                "你走回营地。塞娜先靠近，脸颊擦过你的鬃毛，像第一次共享残肉时那样。伊玛妮与科拉在阴影里停下。纳拉绕到她们身旁，留下了一段距离。",
            ),
            _ => return None,
        })
    }

    pub fn instinct_dialogue(&self, chapter: usize, line: usize) -> Option<Text> {
        if !self.cub_killed() {
            return None;
        }
        Some(match (chapter, line) {
            (7, 7) => Text("Do not come close.", "别靠近。"),
            (7, 10) => Text(
                "Only after you withdraw does Nara lower her head.",
                "你退开，她才低头。",
            ),
            (7, 11) => Text(
                "Sena approaches her and exchanges cheek scents.",
                "塞娜靠近她，交换脸颊上的气味。",
            ),
            (7, 12) => Text("Nara does not come toward you.", "纳拉没有走向你。"),
            (7, 13) => Text(
                "Leaving the painted stones, she follows behind Sena.",
                "离开彩绘岩时，她跟在塞娜身后。",
            ),
            (8, 2) => Text("Crouch. Do not press toward her.", "伏低些。别逼近她。"),
            (8, 3) => Text("Stay on that side.", "留在那边。"),
            (8, 4) => Text(
                "You crouch and call softly. Nara still watches you.",
                "你收低身体，轻吼了一声。纳拉仍盯着你。",
            ),
            (8, 6) => Text(
                "Only when you withdraw does Nara approach the food. She stays with Sena and joins the pride.",
                "等你退开，纳拉才靠近食物，决定随塞娜留下，加入狮群。",
            ),
            (8, 7) => Text(
                "Next, secure the west slope for the pride.",
                "下一步，要替狮群守住西坡的边界。",
            ),
            (13, 3) => Text(
                "Imani and Kora. Sena, their scent is fresh.",
                "伊玛妮和科拉。塞娜，她们刚走过。",
            ),
            (17, 0) => Text(
                "Nara waits beside Sena, showing her sisters the boundary.",
                "纳拉在塞娜身旁等候，把边界指给姊妹。",
            ),
            (22, 1) => Text(
                "Nara scents the wind. She knows the way, but turns her head away.",
                "纳拉抬头闻风。她认得来路，却转开了头。",
            ),
            (22, 2) => Text(
                "The spring bank is ahead. Follow the trail you opened.",
                "泉岸就在前方。沿来时留出的通路走。",
            ),
            (22, 4) => Text(
                "Your old pawprints still mark the eastern trail.",
                "东侧支道上，还留着你们来时的爪印。",
            ),
            (22, 6) => Text(
                "At last the wind carries dry river grass.",
                "风里终于有了干河的草味。",
            ),
            (22, 7) => Text(
                "You growl toward Nara. No answer.",
                "你向纳拉低吼。没有回应。",
            ),
            (22, 8) => Text(
                "Nara stays beside Kora, away from the front.",
                "纳拉留在科拉旁边，没有走到你前面。",
            ),
            (22, 9) => Text("Sena remains at your side.", "塞娜停在你身侧。"),
            (22, 10) => Text(
                "You lower your muzzle to find your old scent.",
                "你低下鼻端，寻找来时的气味。",
            ),
            (23, 0) => Text(
                "Dry river grass is in the wind. Camp is ahead.",
                "干河的草味到了。营地就在前面。",
            ),
            (23, 6) => Text("Nara lies beside her sisters.", "纳拉卧在姊妹身旁。"),
            (23, 11) => Text(
                "You relied on their flanks and found the way home yourself.",
                "你借过她们的侧翼，也独自辨认过归途。",
            ),
            _ => return None,
        })
    }

    pub fn dialogue_speaker(&self, chapter: usize, line: usize) -> Text {
        if self.cub_killed() && matches!((chapter, line), (22, 7) | (23, 0)) {
            Text("Narrator", "旁白")
        } else {
            crate::narrative::DIALOGUES[chapter].lines[line].speaker
        }
    }
}

pub const BEREAVED_FOOD_MISSIONS: [FoodMission; 2] = [
    FoodMission {
        chapter: 9,
        target: 10,
        title: Text("Food for three adults", "为三头成年狮准备食物"),
        context: Text(
            "Three adult lions now share camp. Build a reserve of 10 portions before patrolling. Stored food and hunting catches count; nothing is spent.",
            "营地有了三头成年狮。继续巡界之前，先备好十份食物。现有储备与狩猎所得都算，食物不会被收走。",
        ),
    },
    FoodMission {
        chapter: 19,
        target: 20,
        title: Text("Food for the whole pride", "为全群准备食物"),
        context: Text(
            "The spring hunting ground now supports five adults. Build a reserve of 20 portions with shared and solo hunting. Existing stores count; nothing is spent.",
            "泉边猎场已经建立，五头成年狮有了共同的猎场。用合猎与独猎所得备好 20 份食物。现有储备也算，食物不会被扣除。",
        ),
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        campaign::{Instinct, WaterPact},
        game::Control,
        save::SaveData,
        world::World,
    };

    fn reload(g: Game) -> Game {
        SaveData::decode(
            &serde_json::to_vec(&SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap()
        .game
        .unwrap()
    }

    #[test]
    fn killing_cub_persists_and_removes_only_naras_cub() {
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 6;
        g.sync_story();
        g.player.pos = CUB;
        g.pride.cub = true;
        g.pride.cub_fed = 5;
        g.campaign.steps = 1;
        g.player.stamina = 0.;
        assert!(g.choose_story_route(6, 1));
        assert!(g.cub_killed());
        assert!(!g.pride.cub);
        assert_eq!(g.pride.cub_fed, 0);
        assert_eq!(g.chapter, 6);
        g = reload(g);
        assert!(g.campaign.instinct_performance > 0.);
        assert_eq!(
            g.field_actors()
                .iter()
                .filter(|a| a.role == crate::narrative::FieldRole::Cub)
                .count(),
            0
        );
        while g.campaign.instinct_performance > 0. {
            g.update(0.05, Control::default(), &world);
        }
        assert_eq!(g.chapter, 7);
        g.campaign.nara_joined = true;
        g.pride.recruited = true;
        assert!(g.hunter_available(1));
        assert_eq!(g.food_plan().1, 7);
    }

    #[test]
    fn both_pacts_have_a_complete_independent_return_route() {
        let world = World::new();
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            let mut g = Game::new(1);
            g.chapter = 22;
            g.boss_dead = true;
            g.campaign.instinct = Instinct::Threat;
            g.campaign.pact = pact;
            g.campaign.nara_joined = true;
            g.campaign.sisters_joined = true;
            g.pride.recruited = true;
            g.sync_story();
            g.campaign.guide = BOSS;
            assert!(g.story_guide().is_none());
            let nara = g
                .field_destination(crate::narrative::FieldRole::Nara)
                .unwrap();
            assert!((nara - g.player.pos).dot(crate::math::V2::from_angle(g.player.yaw)) < 0.);
            for chapter in [22, 23] {
                g.chapter = chapter;
                g.sync_story();
                let route = g.story_route();
                for (site, &point) in route.iter().enumerate() {
                    g.player.pos = point;
                    g.track_story(0., &world);
                    assert_eq!(g.campaign.site as usize, site + 1);
                    g = reload(g);
                    assert!(g.story_guide().is_none());
                }
                if chapter == 22 {
                    assert_eq!(g.progress(), (1, 1));
                } else {
                    g.player.pos = CAMP;
                    assert!(g.story_interact());
                    assert_eq!(g.progress(), (1, 2));
                    g = reload(g);
                    assert_eq!(g.progress(), (1, 2));
                    g.player.pos = crate::world::CAMP_SUMMIT;
                    assert_eq!(g.progress(), (2, 2));
                }
            }
        }
    }

    #[test]
    fn branch_texts_and_food_tasks_do_not_resurrect_the_cub() {
        let mut g = Game::new(1);
        g.campaign.instinct = Instinct::Threat;
        for id in [1, 2] {
            g.campaign.food_mission = Some(id);
            assert!(!g.food_mission().unwrap().context.1.contains("幼崽"));
        }
        assert_eq!(g.dialogue_speaker(22, 7).1, "旁白");
        for (chapter, pages) in [(7, 0..4), (22, 1..4), (23, 0..2)] {
            for page in pages {
                let text = g.instinct_story(chapter, page).unwrap();
                assert!(
                    !text
                        .0
                        .chars()
                        .any(|c| ('\u{3400}'..='\u{9fff}').contains(&c))
                );
                assert!(!text.1.is_empty());
            }
        }
    }

    #[test]
    fn camp_reactions_are_once_per_stage_and_survive_reload() {
        let mut g = Game::new(1);
        g.player.pos = CAMP;
        g.campaign.instinct = Instinct::Threat;
        g.campaign.nara_joined = true;
        for (chapter, seen) in [(9, 1), (15, 3), (24, 7)] {
            g.chapter = chapter;
            g.campaign.sisters_joined = chapter >= 15;
            assert!(g.tick_instinct_camp(0.05));
            assert!(g.instinct_camp_words().is_some());
            g = reload(g);
            assert_eq!(g.campaign.instinct_camp_seen, seen);
            assert!(!g.tick_instinct_camp(12.));
            assert!(!g.tick_instinct_camp(0.05));
        }
    }

    #[test]
    fn wet_season_raises_both_pools_and_adds_six_stable_prey_slots() {
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 23;
        let dry = [g.water_offset(0), g.water_offset(1)];
        g.chapter = 24;
        g.wild.next_event = 600.;
        g.wild.raid_checked = true;
        g.wild.secured = [true; 3];
        g.update(0.05, Control::default(), &world);
        assert!(g.wet_season());
        assert!(g.water_offset(0) > dry[0] && g.water_offset(1) > dry[1]);
        let prey: Vec<_> = g
            .animals
            .iter()
            .filter(|a| (90..96).contains(&a.id))
            .collect();
        assert_eq!(prey.len(), 6);
        assert!(prey.iter().all(|a| a.pos.dist(g.player.pos) > 65.));
        g = reload(g);
        g.update(0.05, Control::default(), &world);
        assert_eq!(
            g.animals
                .iter()
                .filter(|a| (90..96).contains(&a.id))
                .count(),
            6
        );
        assert!(g.animals.len() <= 60);
    }
}
