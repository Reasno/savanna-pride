//! Saved field memories and transient, speaker-labelled dialogue.
use crate::{
    campaign::WaterPact,
    content::*,
    game::Game,
    math::V2,
    world::{Body, Navigation, World},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy)]
pub struct Line {
    pub speaker: Text,
    pub words: Text,
}
pub struct Dialogue {
    pub title: Text,
    pub lines: &'static [Line],
}
macro_rules! line {
    ($en:literal, $zh:literal, $words:literal, $han:literal) => {
        Line {
            speaker: Text($en, $zh),
            words: Text($words, $han),
        }
    };
}
pub const DIALOGUES: &[Dialogue] = &[
    Dialogue {
        title: Text("Following the water", "顺着水走"),
        lines: &[
            line!(
                "You",
                "你",
                "The riverbed is dry. The herd has moved toward the reeds.",
                "河床干了。兽群朝芦苇深处去了。"
            ),
            line!(
                "You",
                "你",
                "First I need food. Then I must find water that can sustain a home.",
                "先找到食物，再找一处能养活狮群的水源。"
            ),
        ],
    },
    Dialogue {
        title: Text("A shared hunt", "一起捕猎"),
        lines: &[
            line!(
                "Sena",
                "塞娜",
                "I missed yesterday. Today I'll block the far side; you take the near side.",
                "昨天我扑空了。今天我堵远处，你守这边。"
            ),
            line!("You", "你", "And after the hunt?", "猎完之后呢？"),
            line!(
                "Sena",
                "塞娜",
                "We follow the herd to water. Two hunters can keep each other fed.",
                "顺着兽群找水。两个猎手，总能互相照应。"
            ),
        ],
    },
    Dialogue {
        title: Text("The shrinking shore", "退下去的水线"),
        lines: &[
            line!(
                "Sena",
                "塞娜",
                "Jade still has water. See the pale line above the shore? It used to reach there.",
                "碧水潭还有水。看岸上那道浅痕，以前水能到那里。"
            ),
            line!(
                "You",
                "你",
                "Then holding this bank is only a beginning.",
                "守下这片岸边，只是个开始。"
            ),
            line!(
                "Sena",
                "塞娜",
                "The herd needs a way north. We do too.",
                "兽群需要往北的路，我们也需要。"
            ),
        ],
    },
    Dialogue {
        title: Text("His name is Tavi", "他叫塔维"),
        lines: &[
            line!(
                "Sena",
                "塞娜",
                "Easy. We won't take you back to the ravine. What's your name?",
                "别怕。我们不会把你送回沟谷。你叫什么？"
            ),
            line!(
                "Tavi",
                "塔维",
                "Tavi. I followed the tracks, then lost the way.",
                "塔维。我跟着脚印走，后来找不到路了。"
            ),
            line!(
                "You",
                "你",
                "Remember our scent. There's a place for you at the den.",
                "记住我们的气味。营地有你的位置。"
            ),
        ],
    },
    Dialogue {
        title: Text("Work worth trusting", "把事情交给同伴"),
        lines: &[
            line!(
                "Nara",
                "纳拉",
                "Five portions are in the stores. Assign a hunter to stock the den before you climb.",
                "五份肉已入库。上山前，安排猎手驻猎供食。"
            ),
            line!(
                "You",
                "你",
                "How do I know whether it is enough?",
                "怎么知道够不够？"
            ),
            line!(
                "Nara",
                "纳拉",
                "The roster predicts the day. The food ledger tells you what really came in and went out.",
                "排班看预计收支，食物账本看实际进出。缺多少，就补多少。"
            ),
        ],
    },
    Dialogue {
        title: Text("The king's water", "赤岩之王守着什么"),
        lines: &[
            line!(
                "Keeper",
                "守泉者",
                "The ridge king has held the northern pass for years. In drought he guards water for his own cubs.",
                "赤岩之王守了北岭很多年。旱天里，他要护住自己幼崽的水。"
            ),
            line!(
                "You",
                "你",
                "But the herd is afraid to pass.",
                "可兽群不敢经过。"
            ),
            line!(
                "Keeper",
                "守泉者",
                "Driving the herd away feeds no one for long. Decide how we share these banks before you go north.",
                "赶走兽群，谁也不能长久吃饱。北上前，先说清我们怎样用这两岸。"
            ),
        ],
    },
    Dialogue {
        title: Text("Hours at the spring", "共饮的约定"),
        lines: &[
            line!(
                "Keeper",
                "守泉者",
                "Your hunters drink after ours. We'll watch the northern trail and bring you word.",
                "我们喝完，你们再来。北边兽道有动静，我们来报信。"
            ),
            line!(
                "You",
                "你",
                "Our cubs will know both banks as home.",
                "让两岸的幼崽都认得这里。"
            ),
        ],
    },
    Dialogue {
        title: Text("Two paths to water", "分守的约定"),
        lines: &[
            line!(
                "You",
                "你",
                "We will hold the side path. Your bank stays yours.",
                "我们守住侧道，你们的岸边归你们。"
            ),
            line!(
                "Keeper",
                "守泉者",
                "Then keep that route safe. The herd must be able to cross.",
                "那就守好这条路，让兽群能过河。"
            ),
            line!(
                "Tavi",
                "塔维",
                "I'll remember the fork. I can look for tracks there.",
                "我会记住岔路。那里有脚印，我能帮着找。"
            ),
        ],
    },
    Dialogue {
        title: Text("Learning the way home", "记住回家的路"),
        lines: &[
            line!(
                "Tavi",
                "塔维",
                "I used to hide behind Sena. Now I can find the acacia by its scent.",
                "以前我总躲在塞娜身后。现在闻到古树的气味，就知道营地在哪儿。"
            ),
            line!(
                "You",
                "你",
                "Show me when you're ready. You don't have to hurry.",
                "准备好了就带我走一段，不用急。"
            ),
            line!(
                "Tavi",
                "塔维",
                "I'll wait at the bends. Like you waited for me.",
                "到了转弯处，我会等你。就像你们等我那样。"
            ),
        ],
    },
    Dialogue {
        title: Text("Word from Ash", "灰烬狮群的报信"),
        lines: &[
            line!(
                "Ash scout",
                "灰烬探路者",
                "We kept our agreement. The king is following the herd toward the narrow pass.",
                "我们记得共饮的约定。赤岩之王跟着兽群去了窄谷。"
            ),
            line!(
                "You",
                "你",
                "Take this food to your cubs. We'll make the passage safe.",
                "把这些食物带给幼崽。我们去守住兽道。"
            ),
        ],
    },
    Dialogue {
        title: Text("Tracks on the side path", "侧道上的脚印"),
        lines: &[
            line!(
                "Tavi",
                "塔维",
                "These tracks cross the path we chose to guard. The king is following the herd.",
                "这些脚印经过我们分守的侧道。赤岩之王也在追兽群。"
            ),
            line!(
                "You",
                "你",
                "You remembered the fork. Tell me where they turned.",
                "你记住了岔路。告诉我，他们转向了哪里。"
            ),
        ],
    },
    Dialogue {
        title: Text("Let him lead", "让塔维带路"),
        lines: &[
            line!(
                "Tavi",
                "塔维",
                "I was the cub you found in the ravine. This time I know the way home.",
                "我就是你们在沟谷救下的幼狮。这一次，我认得回家的路。"
            ),
            line!("You", "你", "Lead us. I'll stay close.", "你带路，我跟紧。"),
        ],
    },
    Dialogue {
        title: Text("Both banks remember", "两岸记得的约定"),
        lines: &[
            line!(
                "Sena",
                "塞娜",
                "Ash's cubs drink across the water. Their tracks meet Tavi's at the shore.",
                "灰烬狮群的幼崽在对岸喝水，脚印和塔维的在岸边碰到一起。"
            ),
            line!(
                "You",
                "你",
                "We kept our word. The herd has a passage, and both banks have a home.",
                "我们守住了约定。兽群有路可走，两岸都有了家。"
            ),
        ],
    },
    Dialogue {
        title: Text("The path we kept", "我们守住的路"),
        lines: &[
            line!(
                "Tavi",
                "塔维",
                "The side path is still open. I found my way home along it.",
                "侧道还通着。我沿着它找到了回家的路。"
            ),
            line!(
                "You",
                "你",
                "We chose separate paths. Keeping ours open brought us home.",
                "我们选了分守，也守住了这条路。它把我们带回了家。"
            ),
        ],
    },
    Dialogue {
        title: Text("Before the climb", "北上前的营地危机"),
        lines: &[
            line!(
                "Nara",
                "纳拉",
                "Hungry rivals are coming for our stores. Come back, or assign a den guard.",
                "饥饿的敌群盯上了库存。回来迎战，或安排一位营地守卫。"
            ),
            line!(
                "You",
                "你",
                "We need those stores for the climb. The north can wait while we protect home.",
                "上山还要靠这些食物。先护住家，再往北走。"
            ),
        ],
    },
    Dialogue {
        title: Text("Food lost, work remaining", "食物损失后的安排"),
        lines: &[
            line!(
                "Nara",
                "纳拉",
                "The loss is in the ledger. Assign a hunter to stock the den; we'll rebuild the reserve.",
                "损失已经记入账本。安排猎手驻猎，我们一起把储备补回来。"
            ),
            line!(
                "You",
                "你",
                "I don't have to carry all of it alone.",
                "这次，不用我独自扛下所有事情。"
            ),
        ],
    },
    Dialogue {
        title: Text("A home defended", "守住了家"),
        lines: &[
            line!(
                "Nara",
                "纳拉",
                "The food is safe. Guarding the den matters as much as hunting.",
                "食物守住了。守营和打猎一样，都是养活狮群的事。"
            ),
            line!(
                "You",
                "你",
                "We'll check the stores and duties before we leave.",
                "出发前，我们再核对库存和排班。"
            ),
        ],
    },
    Dialogue {
        title: Text("After a missed pounce", "扑空之后"),
        lines: &[line!(
            "Sena",
            "塞娜",
            "It got away. Stop sprinting; I'll circle ahead while you catch your breath.",
            "它跑开了。先别追着冲刺。我去堵前面，你缓一口气。"
        )],
    },
    Dialogue {
        title: Text("Small paws at camp", "营地的小脚印"),
        lines: &[
            line!(
                "Tavi",
                "塔维",
                "I can find our sleeping place now. Next I'll learn the trail beyond the acacia.",
                "我已经找得到睡觉的地方了。接下来，我想记住古树外面的路。"
            ),
            line!(
                "Sena",
                "塞娜",
                "One bend at a time. We'll be here when you come back.",
                "一个转弯一个转弯地记。回来时，我们就在这里。"
            ),
        ],
    },
    Dialogue {
        title: Text("Two more hunters", "又有猎手加入"),
        lines: &[
            line!(
                "Nara",
                "纳拉",
                "Imani and Kora have joined us. Give them work; Tavi is still learning the paths.",
                "伊玛妮和科拉加入了。给他们安排任务吧，塔维还在学着认路。"
            ),
            line!(
                "You",
                "你",
                "More hunters, and two springs. Now the den can support the journey.",
                "更多猎手，两处泉水。这一次，营地能托住远行。"
            ),
        ],
    },
    Dialogue {
        title: Text("Opening the watercourse", "疏通泉岸"),
        lines: &[
            line!(
                "Sena",
                "塞娜",
                "Silt is holding the spring back. Come to the bank; I'll scrape the outlet while you watch the trail.",
                "泥沙堵住了出水口。来泉岸，我刨开泥沙，你看住兽道。"
            ),
            line!(
                "Keeper",
                "守泉者",
                "The water is moving again. Keep both banks safe, and the reeds can recover.",
                "水重新流起来了。守住两岸，芦苇才能重新长好。"
            ),
            line!(
                "You",
                "你",
                "We cannot end the drought. We can keep this water flowing.",
                "我们不能结束旱季，但能让这里的水继续流。"
            ),
        ],
    },
    Dialogue {
        title: Text("Ash keeps the agreement", "灰烬守约"),
        lines: &[
            line!(
                "Ash scout",
                "灰烬探路者",
                "We promised to watch the north. Follow me; I'll wait where the tracks bend.",
                "我们答应过看守北边。跟我走，到脚印转弯的地方我会等你。"
            ),
            line!(
                "Sena",
                "塞娜",
                "Sharing the bank gave us someone to meet on this trail.",
                "共饮的约定，让这条路上有了接应我们的同伴。"
            ),
        ],
    },
    Dialogue {
        title: Text("Tavi reads the trail", "塔维辨认兽道"),
        lines: &[
            line!(
                "Tavi",
                "塔维",
                "I know these prints from our side path. Let me find the next bend.",
                "我在分守的侧道见过这些脚印。让我找下一个转弯。"
            ),
            line!(
                "You",
                "你",
                "Go ahead. We will keep you in sight.",
                "去吧，我们跟着你。"
            ),
        ],
    },
];

pub const LANDMARK_LORE: [Text; 6] = [
    Text(
        "Old sleeping hollows lie under the acacia. A pride once rested here; their tracks leave along the dry river.",
        "古金合欢下留着旧卧处。曾有狮群在这里歇息，离开的足迹伸向干河床。",
    ),
    Text(
        "Pale rings mark the falling water. Green reeds still hold moisture, drawing the herd toward the deeper spring.",
        "浅色水痕一圈圈退下。芦苇还留着湿气，把兽群引向更深的泉水。",
    ),
    Text(
        "Claw marks score the great bones. Some have weathered smooth; this hunting ground has changed paws many times.",
        "巨兽遗骨上有交叠的爪痕，有些已磨平。这片猎场曾被许多狮群争夺。",
    ),
    Text(
        "Fireflies gather above the last damp grass. An empty den nearby faces the riverbed; its hunters followed the water away.",
        "萤火聚在最后一片湿草上。旁边的空巢朝着河床，猎手们已追水而去。",
    ),
    Text(
        "Old claw grooves cut through the painted rock. Below them a fresh wet streak points toward Splitrock Spring.",
        "彩绘岩上，经年的爪沟划过石面。下方的新水痕指向裂石泉。",
    ),
    Text(
        "Hoofprints continue beyond the ridge. A safe pass lets the herd reach water without turning back.",
        "蹄印越过山脊，向远处延伸。兽道安全了，兽群便不用折回去找水。",
    ),
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Narrative {
    pub learned: u64,
    pub crisis_started: bool,
    pub crisis_resolved: bool,
    /// None means no pending performance, including pre-existing saves.
    pub water_scene: Option<f32>,
    pub scout: Option<FieldScout>,
    #[serde(skip)]
    pub subtitle: Option<Subtitle>,
    #[serde(skip)]
    pub requested: Option<usize>,
    #[serde(skip)]
    pub bark_cooldown: f32,
}
pub const WATER_OUTLET: V2 = V2::new(-8.5, -40.);
pub const WATER_SCENE_SECONDS: f32 = 18.;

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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum FieldRole {
    Sena,
    Tavi,
    Keeper,
    Ash,
}
#[derive(Debug, Clone, Copy, Serialize)]
pub struct FieldActor {
    pub role: FieldRole,
    pub pos: V2,
    pub yaw: f32,
    pub speed: f32,
    pub phase: f32,
    pub scrape: bool,
}
#[derive(Debug, Clone)]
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
    pub fn water_recovery(&self) -> f32 {
        if self.chapter > 18 {
            return 1.;
        }
        self.narrative
            .water_scene
            .map_or(1., |elapsed| ((elapsed - 6.) / 12.).clamp(0., 1.))
    }
    pub fn water_scene_active(&self) -> bool {
        self.chapter == 18 && self.narrative.water_scene.is_some()
    }
    /// Non-combat performances never enter the animal/health collection.
    pub fn field_actors(&self) -> Vec<FieldActor> {
        let mut actors = Vec::with_capacity(3);
        let mut add = |role, pos: V2, target: V2, scrape| {
            actors.push(FieldActor {
                role,
                pos,
                yaw: (target - pos).angle(),
                speed: 0.,
                phase: self.time * 5.,
                scrape,
            });
        };
        if self.water_scene_active() {
            let scrape = self.narrative.water_scene.is_some_and(|t| t < 6.)
                && self.pride.pos.dist(WATER_OUTLET) < 5.;
            add(FieldRole::Sena, self.pride.pos, WATER_OUTLET, scrape);
            add(
                FieldRole::Keeper,
                WATER_OUTLET + V2::new(2.3, 1.8),
                WATER_OUTLET,
                false,
            );
        } else if (13..=17).contains(&self.chapter) {
            add(
                FieldRole::Keeper,
                OVERLOOK + V2::new(-2.5, -1.),
                self.player.pos,
                false,
            );
        } else if self.chapter >= 24 && self.campaign.pact == WaterPact::Shared {
            add(FieldRole::Ash, SIDE_SPRING + V2::new(1., 5.), SPRING, false);
        }
        if (19..=21).contains(&self.chapter) {
            if let Some(scout) = &self.narrative.scout {
                actors.push(FieldActor {
                    role: if self.campaign.pact == WaterPact::Shared {
                        FieldRole::Ash
                    } else {
                        FieldRole::Tavi
                    },
                    pos: scout.pos,
                    yaw: scout.yaw,
                    speed: scout.speed,
                    phase: scout.phase,
                    scrape: false,
                });
            }
        }
        for actor in &mut actors {
            if actor.role == FieldRole::Sena {
                actor.speed = self.pride.speed;
                if actor.speed > 0.2 {
                    actor.yaw = self.pride.yaw;
                    actor.phase = self.pride.stride_phase;
                    actor.scrape = false;
                }
            }
        }
        actors
    }
    fn tick_field_scene(&mut self, dt: f32, world: &World) {
        if self.chapter > 18 && self.narrative.water_scene.take().is_some() {
            self.save_due = true;
        }
        if self.water_scene_active()
            && self.player.pos.dist(WATER_OUTLET) < 18.
            && self.pride.pos.dist(WATER_OUTLET) < 5.
        {
            let elapsed = self.narrative.water_scene.as_mut().unwrap();
            *elapsed = (*elapsed + dt).min(WATER_SCENE_SECONDS);
            if *elapsed >= WATER_SCENE_SECONDS {
                self.narrative.water_scene = None;
                self.save_due = true;
            }
        }
        if !(19..=21).contains(&self.chapter) || self.campaign.pact == WaterPact::Undecided {
            self.narrative.scout = None;
            return;
        }
        let entry = HERD_TRACKS[0] + V2::new(-2., -1.);
        let access = self.access();
        let boss = self.boss_clue();
        let scout = self.narrative.scout.get_or_insert_with(|| FieldScout {
            chapter: self.chapter,
            pos: if self.chapter == 19 {
                entry
            } else {
                RIDGE_RENDEZVOUS + V2::new(0., 3.)
            },
            yaw: 0.,
            speed: 0.,
            phase: 0.,
            navigation: Navigation::default(),
        });
        scout.chapter = self.chapter;
        let target = if self.chapter == 19 && self.story.visited & 2 == 0 {
            HERD_TRACKS[1] + V2::new(-2., 1.)
        } else if self.chapter == 21 {
            // Point at the pass while remaining outside the king's battle.
            RIDGE_RENDEZVOUS
        } else {
            RIDGE_RENDEZVOUS + V2::new(0., 3.)
        };
        let before = scout.pos;
        let distance = before.dist(self.player.pos);
        if self.chapter != 21 && distance < 14. && distance > 2. && before.dist(target) > 1. {
            (scout.pos, scout.yaw) = world.navigate(
                access,
                &mut scout.navigation,
                before,
                scout.yaw,
                target,
                dt * 3.5,
                Body::LION.scaled(0.7),
                dt,
                |_| true,
            );
        } else {
            scout.yaw = (if self.chapter == 21 {
                boss
            } else {
                self.player.pos
            } - scout.pos)
                .angle();
        }
        scout.speed = scout.pos.dist(before) / dt.max(0.001);
        scout.phase += scout.speed * dt * 1.8;
        if self.player.pos.dist(scout.pos) < 16. && self.chapter == 19 {
            self.remember_dialogue(
                if self.campaign.pact == WaterPact::Shared {
                    21
                } else {
                    22
                },
                true,
            );
        }
    }
    pub fn remember_dialogue(&mut self, id: usize, speak: bool) {
        if id >= DIALOGUES.len() {
            return;
        }
        let fresh = !self.narrative.remembers(id);
        self.narrative.learned |= 1 << id;
        self.save_due |= fresh;
        if speak && fresh {
            self.narrative.subtitle = Some(Subtitle {
                dialogue: id,
                line: 0,
                remaining: 6.,
            });
        }
    }
    pub fn narrative_chapter(&mut self, speak: bool) {
        let id = match self.chapter {
            0 => Some(0),
            3 => Some(1),
            7 => Some(2),
            9 => Some(3),
            12 => Some(4),
            14 => Some(5),
            17 => Some(if self.campaign.pact == WaterPact::Shared {
                6
            } else {
                7
            }),
            18 => Some(if self.water_scene_active() { 20 } else { 19 }),
            21 => Some(if self.campaign.pact == WaterPact::Shared {
                9
            } else {
                10
            }),
            23 => Some(11),
            24 => Some(if self.campaign.pact == WaterPact::Shared {
                12
            } else {
                13
            }),
            _ => None,
        };
        if let Some(id) = id {
            self.remember_dialogue(id, speak);
        }
    }
    pub fn field_dialogue(&self) -> Option<usize> {
        if self.retreat.is_some()
            || self.animals.iter().any(|a| {
                a.active()
                    && a.species.predator()
                    && a.alert > 0.
                    && a.pos.dist(self.player.pos) < 22.
            })
        {
            return None;
        }
        if self.at_den() {
            return if self.pride.cub {
                Some(if self.pride.cub_stage() > 0 { 8 } else { 18 })
            } else if self.chapter >= 12 {
                Some(4)
            } else if self.pride.recruited {
                Some(1)
            } else {
                None
            };
        }
        None
    }
    pub fn request_dialogue(&mut self, id: usize) {
        self.remember_dialogue(id, false);
        self.narrative.requested = Some(id);
    }
    pub fn tick_narrative(&mut self, dt: f32, world: &World) {
        self.tick_field_scene(dt, world);
        self.narrative.bark_cooldown = (self.narrative.bark_cooldown - dt).max(0.);
        let fighting = self.animals.iter().any(|a| {
            a.active()
                && a.species.dangerous()
                && a.pos.dist(self.player.pos) < 22.
                && (a.windup > 0. || a.charge > 0. || a.strike_timer() > 0.)
        });
        let hold_water_subtitle = self.water_scene_active()
            && (self.player.pos.dist(WATER_OUTLET) >= 18.
                || self.pride.pos.dist(WATER_OUTLET) >= 5.);
        if let Some(s) = &mut self.narrative.subtitle {
            if !fighting && !(s.dialogue == 20 && hold_water_subtitle) {
                s.remaining -= dt;
                if s.remaining <= 0. {
                    if s.line + 1 < DIALOGUES[s.dialogue].lines.len() {
                        s.line += 1;
                        s.remaining = 6.;
                    } else {
                        self.narrative.subtitle = None;
                    }
                }
            }
        }
        // Old saves acquire current memories without replaying earlier speeches.
        for (chapter, id) in [
            (0, 0),
            (3, 1),
            (7, 2),
            (9, 3),
            (12, 4),
            (14, 5),
            (18, 19),
            (23, 11),
        ] {
            if self.chapter >= chapter {
                self.remember_dialogue(id, false);
            }
        }
        if self.chapter >= 17 && self.campaign.pact != WaterPact::Undecided {
            let shared = self.campaign.pact == WaterPact::Shared;
            self.remember_dialogue(if shared { 6 } else { 7 }, false);
            if self.chapter >= 21 {
                self.remember_dialogue(if shared { 9 } else { 10 }, false);
            }
        }
        self.narrative_chapter(false);
        if self.pride.cub && self.at_den() {
            self.remember_dialogue(if self.pride.cub_stage() > 0 { 8 } else { 18 }, true);
        }
    }
    pub fn missed_hunt_line(&mut self) {
        if self.pride.recruited
            && self.pride.pos.dist(self.player.pos) < 18.
            && self.narrative.bark_cooldown == 0.
            && self.narrative.subtitle.is_none()
        {
            self.remember_dialogue(17, false);
            self.narrative.subtitle = Some(Subtitle {
                dialogue: 17,
                line: 0,
                remaining: 6.,
            });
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sena_walks_from_the_claim_to_the_outlet_before_water_recovers() {
        let world = World::new();
        for health in [0., 120.] {
            let mut game = Game::new(31);
            game.chapter = 18;
            game.story.chapter = 18;
            game.campaign.active = true;
            game.campaign.pact = WaterPact::Shared;
            game.pride.recruited = true;
            game.pride.pos =
                world.resolve_body(STONES[2] + V2::new(-2., 3.), 0., Body::LION.scaled(0.86));
            game.pride.health = health;
            game.player.pos = WATER_OUTLET + V2::new(0., 4.);
            game.player.hunger = 100.;
            game.animals.clear();
            game.wild.next_event = 600.;
            game.wild.raid_checked = true;
            game.story_reward(17);
            for _ in 0..1200 {
                let before = game.pride.pos;
                let distant = before.dist(WATER_OUTLET) >= 5.;
                let elapsed = game.narrative.water_scene;
                game.update(1. / 30., crate::game::Control::default(), &world);
                assert!(
                    game.pride.pos.dist(before) < 0.4,
                    "Sena must walk, not jump between sites"
                );
                if distant {
                    assert_eq!(
                        game.narrative.water_scene, elapsed,
                        "wait for Sena to arrive"
                    );
                }
                if !game.water_scene_active() {
                    break;
                }
            }
            assert!(
                !game.water_scene_active(),
                "outlet route must finish at health {health}"
            );
            assert_eq!(
                game.chapter, 18,
                "performance does not advance the main goal"
            );
            assert_eq!(game.landscape(), [1., 1.]);
        }
    }
    #[test]
    fn water_performance_restores_in_view_and_resumes_after_save() {
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            let world = World::new();
            let mut g = Game::new(31);
            g.chapter = 18;
            g.campaign.pact = pact;
            g.story_reward(17);
            assert_eq!(g.landscape(), [0.55, 0.5]);
            assert!(g.narrative.remembers(20));
            let food = g.pride.stores;
            g.player.pos = CAMP;
            g.tick_narrative(5., &world);
            assert_eq!(g.narrative.water_scene, Some(0.));
            g.player.pos = WATER_OUTLET + V2::new(0., 3.);
            g.pride.pos = WATER_OUTLET + V2::new(-2., 1.);
            g.tick_narrative(6., &world);
            assert_eq!(g.landscape(), [0.55, 0.5]);
            let mut loaded: Game =
                serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            loaded.tick_narrative(6., &world);
            assert!((loaded.landscape()[1] - 0.75).abs() < 0.001);
            assert_eq!(loaded.pride.stores, food);
            assert!(
                loaded
                    .field_actors()
                    .iter()
                    .any(|a| a.role == FieldRole::Sena)
            );
            loaded.tick_narrative(6., &world);
            assert_eq!(loaded.landscape(), [1., 1.]);
            assert!(!loaded.water_scene_active());
            loaded.tick_narrative(20., &world);
            assert!(
                !loaded.water_scene_active(),
                "completed scene cannot restart"
            );
            // A completed older save has no pending scene to replay.
            g.narrative.water_scene = None;
            assert_eq!(g.landscape(), [1., 1.]);
        }
    }

    #[test]
    fn pact_scout_walks_waits_and_preserves_the_real_trail_on_both_routes() {
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            let world = World::new();
            let mut g = Game::new(31);
            g.chapter = 19;
            g.story.chapter = 19;
            g.campaign.pact = pact;
            g.pride.cub = true;
            g.pride.cub_fed = 6;
            g.player.pos = CAMP;
            g.tick_narrative(0.05, &world);
            let entry = g.narrative.scout.as_ref().unwrap().pos;
            for _ in 0..20 {
                g.tick_narrative(0.05, &world);
            }
            assert_eq!(
                g.narrative.scout.as_ref().unwrap().pos,
                entry,
                "wait for player"
            );
            let role = if pact == WaterPact::Shared {
                FieldRole::Ash
            } else {
                FieldRole::Tavi
            };
            assert_eq!(g.field_actors()[0].role, role);
            for _ in 0..600 {
                let pos = g.narrative.scout.as_ref().unwrap().pos;
                g.player.pos = pos + V2::new(0., 4.);
                if pos.dist(HERD_TRACKS[1]) < 4. {
                    g.story.visited |= 2;
                }
                g.tick_narrative(0.05, &world);
                let scout = g.narrative.scout.as_ref().unwrap();
                assert!(world.body_clear(scout.pos, scout.yaw, Body::LION.scaled(0.7)));
                if scout.pos.dist(RIDGE_RENDEZVOUS) < 5. {
                    break;
                }
            }
            assert!(
                g.narrative
                    .scout
                    .as_ref()
                    .unwrap()
                    .pos
                    .dist(RIDGE_RENDEZVOUS)
                    < 5.
            );
            assert!(
                g.narrative
                    .remembers(if pact == WaterPact::Shared { 21 } else { 22 })
            );
            assert!(
                !g.narrative
                    .remembers(if pact == WaterPact::Shared { 22 } else { 21 })
            );
            let saved: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            assert_eq!(
                saved.narrative.scout.unwrap().pos,
                g.narrative.scout.as_ref().unwrap().pos
            );
            g.chapter = 22;
            g.tick_narrative(0.05, &world);
            assert!(g.narrative.scout.is_none());
        }
    }
    #[test]
    fn memories_survive_save_but_subtitles_and_requests_do_not() {
        let mut g = Game::default();
        g.request_dialogue(3);
        g.remember_dialogue(5, true);
        let saved = serde_json::to_string(&g).unwrap();
        let loaded: Game = serde_json::from_str(&saved).unwrap();
        assert!(loaded.narrative.remembers(3) && loaded.narrative.remembers(5));
        assert!(loaded.narrative.subtitle.is_none() && loaded.narrative.requested.is_none());
        g.narrative.subtitle = None;
        g.remember_dialogue(5, true);
        assert!(g.narrative.subtitle.is_none(), "memories speak once");
    }
    #[test]
    fn pact_has_distinct_warning_and_ending_memories() {
        for (pact, warning, ending) in [(WaterPact::Shared, 9, 12), (WaterPact::Separate, 10, 13)] {
            let mut g = Game::default();
            g.campaign.pact = pact;
            g.chapter = 21;
            g.narrative_chapter(true);
            assert!(g.narrative.remembers(warning));
            g.chapter = 24;
            g.narrative_chapter(true);
            assert!(g.narrative.remembers(ending));
            assert!(!g.narrative.remembers(if ending == 12 { 13 } else { 12 }));
        }
    }
    #[test]
    fn landmarks_reveal_only_discovered_lore() {
        let mut g = Game::default();
        assert!(g.field_memories().is_empty());
        g.discoveries[4] = true;
        assert_eq!(g.field_memories()[0].1.1, LANDMARK_LORE[4].1);
    }
    #[test]
    fn tavi_grows_from_the_rescued_cub_and_cannot_interrupt_danger() {
        let mut g = Game::default();
        g.pride.cub = true;
        g.player.pos = CAMP;
        assert_eq!(g.field_dialogue(), Some(18));
        g.pride.cub_fed = 6;
        assert_eq!(g.field_dialogue(), Some(8));
        let hostile = g
            .animals
            .iter_mut()
            .find(|a| a.species == crate::game::Species::Hyena)
            .unwrap();
        hostile.pos = CAMP;
        hostile.alert = 2.;
        assert_eq!(g.field_dialogue(), None);
    }
    #[test]
    fn crisis_has_real_bounded_loss_and_a_recoverable_food_plan() {
        use crate::{wild::EncounterKind, world::World};
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 13;
        g.territories = [true, true, false];
        g.pride.recruited = true;
        g.pride.cub = true;
        g.pride.stores = 10;
        g.player.pos = CAMP;
        g.campaign.supply_clock = 65.;
        g.wild.encounter = None;
        g.update_wild(0.05, &world);
        assert!(g.narrative.crisis_started && g.narrative.remembers(14));
        assert_eq!(g.wild.encounter.as_ref().unwrap().kind, EncounterKind::Raid);
        let mut defended = g.clone();
        for animal in defended
            .animals
            .iter_mut()
            .filter(|a| (300..310).contains(&a.id))
        {
            animal.health = 0.;
        }
        defended.update_wild(0.05, &world);
        assert_eq!(defended.pride.stores, 10);
        assert!(defended.narrative.crisis_resolved && defended.narrative.remembers(16));
        g.wild.encounter.as_mut().unwrap().seconds = 0.01;
        g.update_wild(0.05, &world);
        assert_eq!(g.pride.stores, 8);
        assert_eq!(g.food_today().lost, 2);
        assert!(g.narrative.crisis_resolved && g.narrative.remembers(15));
        assert!(g.assign_duty(0, crate::pride::Duty::Forage));
        assert!(
            g.food_plan().0 >= g.food_plan().1,
            "assignments can restore the reserve"
        );
        let loaded: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert!(loaded.narrative.crisis_started && loaded.narrative.crisis_resolved);
    }
}
