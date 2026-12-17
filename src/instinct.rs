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
                    "The cub is dead. Nara keeps her muzzle against it. Sena stands between you.",
                    "幼崽死了。纳拉的鼻端贴着它，塞娜站在你们之间。",
                ),
            ),
            7 => (
                Text("Escort Nara to safety", "护送纳拉到安全处"),
                Text(
                    "Hyenas still follow. Nara walks close to Sena, beneath the shelter of the rocks.",
                    "鬣狗仍在尾随。纳拉贴着塞娜，沿岩壁的阴影行走。",
                ),
            ),
            8 => (
                Text("Keep your distance from Nara", "与纳拉保持距离"),
                Text(
                    "Nara rests beneath the acacia but still keeps her distance. Sena stays beside her.",
                    "纳拉在金合欢树下暂歇，却仍与你保持距离。塞娜留在她身旁。",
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
                Text("Trace the water trail", "辨认通往水源的兽迹"),
                Text(
                    "Nara reads the fresh hoofprints. Above the painted stones she raises her muzzle to the wind.",
                    "纳拉辨认新鲜蹄印，在彩绘岩上方抬头闻风。",
                ),
            ),
            13 => (
                Text("Follow the water trail", "循迹寻找水源"),
                Text(
                    "The northern route is blocked and the shallows are dry. Follow Nara and the herd's trail toward water.",
                    "北路被堵住，浅滩已经干涸。跟纳拉沿兽群的蹄印查看通往水源的路。",
                ),
            ),
            21 => (
                Text("Defeat the Ridge King alone", "独自战胜赤岩之王"),
                Text(
                    "You face the Ridge King alone. Evade his charge, then counter while he recovers.",
                    "你独自面对赤岩之王。侧闪冲锋，趁他收招时反击。",
                ),
            ),
            22 => (
                Text(
                    "Read the trail and leave the battlefield",
                    "辨认来路，离开战场",
                ),
                Text(
                    "The Ridge King has fallen. Familiar scents return on the wind from the trail.",
                    "赤岩之王已经倒下。来路的风里，重新有了熟悉的气味。",
                ),
            ),
            23 => (
                Text("Climb the great rock and roar", "登上巨岩，按 Y 狮吼"),
                Text(
                    "The last greeting with Sena is complete. Climb the camp rock, stand on the summit and press Y to roar.",
                    "与塞娜的最后一次蹭颊已经结束。登上巨岩，站稳后按 Y 狮吼。",
                ),
            ),
            _ => return None,
        })
    }

    pub fn instinct_story(&self, chapter: usize, page: usize) -> Option<Text> {
        if (chapter, page) == (21, 0)
            && self.animals.iter().any(|a| {
                crate::final_hunt::THORN_REINFORCEMENTS.contains(&a.id)
                    && a.active()
                    && a.arrival.is_none()
                    && a.pos.dist(self.player.pos) < 18.
            })
        {
            return Some(Text(
                "The Ridge King blocks the valley. Lean lionesses emerge beside the rocks. Their old wounds and scent belong to the Thorn pride. They lift their heads and growl toward you.",
                "赤岩之王堵在谷口。瘦削的雌狮从岩石旁走出，旧伤与气味让你认出了荆棘狮群。她们抬起头，向你发出低吼。",
            ));
        }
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
            (10, 2) => Text(
                "The sisters looked at you and stopped. You stepped aside, leaving them room to reunite. Only when Sena returned to your side did Imani venture closer and sniff your mane. Nara leaned against Kora's neck, keeping her distance from you.",
                "两姐妹看向你，又停住。你向外侧退开，把重聚的位置留给她们。塞娜回到你身旁，伊玛妮才试着靠近，闻过你的鬃毛。纳拉贴着科拉的颈侧，仍与你留着距离。",
            ),
            (17, 1) => Text(
                "You remembered the hooves at Pearl Shallows drawing closer only when you stepped back. Nara stood beside her sisters, still apart from you. Across the bank, the Thorn lionesses had the same hollow flanks. You could leave them room; Nara's distance would remain.",
                "你记起珍珠浅滩：退开之后，蹄声才近。纳拉站在姊妹身旁，仍与你隔着距离。对岸的荆棘雌狮，肋侧也一样空瘪。你可以给她们留出位置；纳拉与你之间的距离，却还会留着。",
            ),
            (21, 0) => Text(
                "The four lionesses remained at camp. You entered the valley alone. The Ridge King stood over the gazelle, ribs showing beneath his scarred flank. His scent filled the valley, but his belly was hollow.",
                "四头雌狮留在营地。你独自进入窄谷，赤岩之王站在瞪羚旁，伤疤下的肋骨根根凸起。他的气味占满窄谷，腹中却仍空着。",
            ),
            (21, 1) => Text(
                "No familiar shape covered your flank. You kept an open strip of ground at your side and watched his shoulders tighten.",
                "侧面没有熟悉的身影替你牵制。你留出身旁的空地，盯着他逐渐绷紧的肩背。",
            ),
            (21, 2) => Text(
                "You had drawn back at the spring. Here he still turned from the catch to drive you off the trail. Behind you lay empty hunting grounds. You left room for his charge to pass, then readied your counter.",
                "你曾在泉边退开。他在这里仍从猎获旁转身，要把你赶出兽道。身后只剩空猎场。你让开扑来的重量，等他的前爪收稳之前反击。",
            ),
            (21, 3) => Text(
                "The water trail lay behind him; the resting ground waited beyond it. You lowered your shoulders. To pass him and return, you would have to face this fight alone.",
                "通往泉岸的兽道就在他身后，更远处是等食的卧地。你压低肩背。要从他身前走过，再沿来路返回，这一战只能由你自己完成。",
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
                "The herd still uses this trail. Sena, follow the hoofprints.",
                "兽群还在走这条路。塞娜，跟着蹄印。",
            ),
            (17, 0) => Text(
                "Nara waits beside Sena, showing her sisters the boundary.",
                "纳拉在塞娜身旁等候，把边界指给姊妹。",
            ),
            (20, 1) => Text(
                "The eastern hunting ground is empty too. Search the spring ground while the four lionesses guard camp.",
                "东岸猎场也空了。再去泉边猎场，四头雌狮留守营地。",
            ),
            (20, 2) => Text(
                "The spring ground is empty too. With all three territories searched, you seek food at Ember Ridge alone.",
                "泉边猎场也没有猎物。三处都找过了，你独自去赤岩寻找食物。",
            ),
            (20, 3) => Text(
                "The valley wind carries his scent.",
                "窄谷的风带来他的气味。",
            ),
            (20, 4) => Text("Keep the open ground at your flank.", "给侧面留出空地。"),
            (20, 5) => Text("There is no one at your back.", "身后没有同伴替你掩护。"),
            (20, 6) => Text("You enter the northern ridge alone.", "你独自进入北岭。"),
            (21, 1) => Text("Only your growl answers his.", "只有你的低吼回应着他。"),
            (21, 2) => Text("The charge comes straight at you.", "冲锋正面袭来。"),
            (21, 9) => Text(
                "You stand alone beside the fallen king.",
                "你独自站在倒下的赤岩之王身旁。",
            ),
            (21, 10) => Text("The valley is yours to leave.", "窄谷的出口已经畅通。"),
            (22, 7..=10) => self.return_talk_words(line - 7),
            (23, 0) => Text(
                "Dry river grass is in the wind. Camp is ahead.",
                "干河的草味到了。营地就在前面。",
            ),
            (23, 6) => Text("Nara lies beside her sisters.", "纳拉卧在姊妹身旁。"),
            (23, 11) => Text(
                "You won alone, then brought the pride home.",
                "你独自赢下决战，又带狮群回到了家。",
            ),
            _ => return None,
        })
    }

    pub fn dialogue_speaker(&self, chapter: usize, line: usize) -> Text {
        if chapter == 22 && (7..=10).contains(&line) {
            crate::pride::HUNTERS[line - 7]
        } else if self.cub_killed() && matches!(chapter, 20 | 21) && line != 0 {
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
        chapter: 10,
        target: 20,
        title: Text("Food for the whole pride", "为全群准备食物"),
        context: Text(
            "The sisters have joined. Five adults now share the food. Build a reserve of 20 portions; existing stores count and are kept.",
            "两姐妹已经入群，五头成年狮一起分食。为全群备好20份食物，现有储备也算，食物不会被扣除。",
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
    fn bereaved_search_dialogue_checks_the_spring_before_ember_ridge() {
        let mut g = Game::new(1);
        g.campaign.instinct = Instinct::Threat;
        let eastern = g.instinct_dialogue(20, 1).unwrap();
        let spring = g.instinct_dialogue(20, 2).unwrap();
        assert!(eastern.1.contains("再去泉边猎场"));
        assert!(!eastern.1.contains("赤岩"));
        assert!(spring.1.contains("三处都找过"));
        assert!(spring.0.contains("all three territories"));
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
            assert_eq!(nara, g.return_hunter_site(1));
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
                    assert_eq!(g.progress(), (0, 4));
                    for member in crate::final_return::RETURN_ORDER {
                        let site = g.return_hunter_site(member);
                        g.player.pos = site;
                        if member == 0 {
                            g.pride.pos = site;
                        } else {
                            g.pride.companions[member - 1].pos = site;
                        }
                        g.start_return_talk(member);
                        g.tick_return_talk(5.);
                    }
                    assert_eq!(g.progress(), (4, 4));
                } else {
                    g.player.pos = CAMP;
                    assert!(!g.story_interact());
                    assert_eq!(g.progress(), (1, 2));
                    g = reload(g);
                    assert_eq!(g.progress(), (1, 2));
                    g.player.pos = crate::world::CAMP_SUMMIT;
                    g.mainline_roar();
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
        assert_eq!(g.dialogue_speaker(22, 7).1, "塞娜");
        for page in 0..4 {
            assert!(g.instinct_story(22, page).is_none());
        }
        for (chapter, pages) in [(7, 0..4), (21, 0..4)] {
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
