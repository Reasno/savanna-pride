//! Action-specific objectives and performances for the 24-chapter screenplay.
#[cfg(test)]
use crate::game::Animal;
use crate::{
    campaign::{AMBUSH_ID, Instinct, WaterPact},
    content::*,
    food::{FoodIn, FoodOut},
    game::{Game, Species},
    math::V2,
};

impl Game {
    /// The purpose and cause of the current action, including mid-chapter saves.
    pub fn chapter_brief(&self) -> (Text, Text) {
        if self.raid_lesson_pending() {
            return (
                Text("Learn the roar first", "先学会吼退"),
                Text(
                    "A wounded scout waits by the meat. Walk up and press Y: one low roar sends a badly hurt hyena back before the pack commits.",
                    "一只带伤的鬣狗守在肉边。走近按 Y 低吼，先把重伤的它喝退；学会这一下，剩下的鬣狗才会一起扑上来。",
                ),
            );
        }
        if let Some(mission) = self.food_mission() {
            return (mission.title, mission.context);
        }
        if let Some(brief) = self.instinct_brief() {
            return brief;
        }
        let steps = self.campaign.steps;
        match self.chapter {
            11 if self.campaign.hunt_target != crate::campaign::HuntTarget::Undecided => (
                if self.hunt_species() == Species::Giraffe {
                    Text("Hunt the giraffe together", "与同伴猎杀长颈鹿")
                } else {
                    Text("Hunt the elephant together", "与同伴猎杀大象")
                },
                if self.hunt_species() == Species::Giraffe {
                    Text("Sena and Nara help you surround the giraffe. Avoid its kicks, attack its flank and collect six portions before seeking water.", "塞娜和纳拉协助围住长颈鹿。避开踢击、攻击侧身，收下六份食物后继续找水。")
                } else {
                    Text("Sena and Nara help you surround the elephant. Avoid heavy stomps, attack its flank and collect eight portions before seeking water.", "塞娜和纳拉协助围住大象。避开重踏、攻击侧身，收下八份食物后继续找水。")
                },
            ),
            2 if steps & 1 != 0 => (
                Text("Give the mother space", "让守泉母狮安心"),
                Text(
                    "Your scent is on the bank. Step back now: the mother needs room to bring her cubs to water.",
                    "岸边已经留下你的气味。现在退开，让母狮能带幼崽饮水，证明你没有抢夺幼崽的意思。",
                ),
            ),
            3 if self.pride.recruited => (
                Text("Bring food home together", "与塞娜带食物回营"),
                Text(
                    "Sena accepts you beside her. Collect the catch and return to camp together to begin sharing a home.",
                    "塞娜接受了你在身旁。收下猎获，一起回干河营地；这处卧地将成为你们共同的家。",
                ),
            ),
            6 if steps & 1 != 0 => (
                Text("Let Nara protect her cub", "回应纳拉的戒备"),
                Text(
                    "Nara is safe from the hyenas but still shields her cub from you. Choose how to respond; Sena stands between you.",
                    "母子已脱离鬣狗，却仍怕你伤害幼崽。选择如何回应纳拉的戒备，塞娜会留在你们之间。",
                ),
            ),
            9 if steps & 3 == 3 => (
                Text("Rest after marking", "划界后退开休整"),
                Text(
                    "The south slope is marked and checked. Leave the stone to save your strength for the search for water.",
                    "南坡的气味和边界已经确认。退离领地石，保存继续找水的体力，不必一直守在石旁。",
                ),
            ),
            10 if self.mainline_enemies_clear(&[210, 211, 212]) => (
                Text("Check the ford for water", "查看渡口是否有水"),
                Text(
                    "The guards are gone. Mark the ford, then inspect its dry bed: a cleared path alone cannot feed the pride.",
                    "三只守卫已经退走。宣示渡口后查看干河床；通路打通了，还要确认这里能否供水。",
                ),
            ),
            14 if self.campaign.sisters_joined => (
                Text("Return with the sisters", "与姊妹返回集合处"),
                Text(
                    "Imani and Kora recognize their pride mates and join you. Return to the painted stones before seeking water together.",
                    "伊玛妮和科拉认出同群的姊妹，愿意加入。一起回彩绘岩集合，再带五头成年狮去找水。",
                ),
            ),
            15 if steps & 2 != 0 => (
                Text("Leave the bank clear", "给猎物留出泉岸"),
                Text(
                    "The spring has water, but rival scents keep prey away. Withdraw from the bank before deciding how to share the ground.",
                    "浅洼还有水，猎物却被岸边的狮味吓退。先退离近岸，再决定怎样划分猎场，让兽群敢来饮水。",
                ),
            ),
            16 if self.campaign.pact == WaterPact::Shared => (
                Text("Confirm the shared border", "确认共饮边界"),
                Text(
                    "You chose to share with the Ash pride. Follow Nara and mark the agreed border, leaving the bank open for prey.",
                    "你选择与灰烬狮群共饮。跟纳拉走到边界，留下确认的气味，各守一侧，让出猎物饮水的空岸。",
                ),
            ),
            16 if self.campaign.pact == WaterPact::Separate => (
                Text("Secure the eastern ground", "守住东侧猎场"),
                Text(
                    "You chose to claim the eastern hunting ground. Follow Nara to the south slope, defeat its guard and mark your border.",
                    "你选择独占东侧猎场。跟纳拉到南坡，击退占据领地石的守卫，再宣示这一侧的猎场。",
                ),
            ),
            18 if steps & 1 != 0 && !self.campaign.raid_done => (
                Text("Return to protect the food", "回营守住食物"),
                Text(
                    "The ridge intruder has retreated, but hyenas are at the camp's food. Go back to help Sena; do not chase the male.",
                    "越界雄狮已经退走，鬣狗却趁机接近营地食物。回去帮塞娜守住食物，不必再追雄狮。",
                ),
            ),
            18 if self.campaign.raid_done => (
                Text("Eat and recover", "进食恢复体力"),
                Text(
                    "The camp raid is over. Eat from the shared stores; if they are empty, collect a catch before moving on.",
                    "营地防卫已经结束。吃一份共享食物恢复饱腹；食物储备空了就先补猎，休整后再出发。",
                ),
            ),
            19 if steps & 2 != 0 => (
                Text("Give the cubs room", "为母子留出空间"),
                Text(
                    "The hyenas are gone and the keeper has recognized you. Step back so her cubs can stay safely beside the water.",
                    "鬣狗已经退走，守泉者也认出了你。退回外围，把安全的近岸留给母子，她不会阻拦你的来路。",
                ),
            ),
            _ => CHAPTERS.get(self.chapter).map_or(
                (
                    Text("A home in the wild", "狮群已有自己的家"),
                    Text(
                        "Your wandering is over. Hunt, assign the lionesses and protect the home you built together.",
                        "你的流浪结束了。继续狩猎、安排猎手，守住你们共同建立的家。",
                    ),
                ),
                |chapter| (chapter.goal, chapter.description),
            ),
        }
    }
    pub(crate) fn pending_mainline_catch(&self, id: u32) -> bool {
        if self.food_mission().is_some() {
            return false;
        }
        match (self.chapter, id) {
            (0, _) => self.campaign.steps & 1 == 0,
            (3, 104) => self.pride.recruited && self.campaign.steps & 4 == 0,
            (4 | 17, AMBUSH_ID) => self.campaign.steps & 8 == 0,
            (11, crate::campaign::HERD_ID) => self.campaign.steps & 1 == 0,
            _ => false,
        }
    }
    /// Chapter five's camp raid opens with a roar lesson on a lone scout.
    pub(crate) fn raid_lesson_pending(&self) -> bool {
        self.chapter == 5
            && self.campaign.raid_started
            && !self.campaign.raid_done
            && self.campaign.steps & 16 == 0
    }
    /// Chapter two teaches the dodge before the hyena is allowed to strike.
    pub fn needs_dodge_practice(&self) -> bool {
        self.chapter == 1 && self.campaign.steps & 1 != 0 && self.campaign.steps & 2 == 0
    }
    pub(crate) fn mainline_enemies_clear(&self, ids: &[u32]) -> bool {
        !self
            .animals
            .iter()
            .any(|a| ids.contains(&a.id) && a.active())
    }
    pub fn story_unlocked(&self, scene: &StoryScene) -> bool {
        if self.food_mission().is_some() && scene.chapter >= self.chapter {
            return false;
        }
        if scene.before_action() {
            self.chapter >= scene.chapter
        } else {
            self.chapter > scene.chapter
                || scene.chapter == 6 && self.chapter == 6 && self.campaign.steps & 1 != 0
        }
    }
    pub fn story_due(&self, scene: &StoryScene) -> bool {
        if self.story_choice_pending(scene.chapter) {
            return true;
        }
        self.story_unlocked(scene)
            && self.campaign.scenes_seen & scene.bit() == 0
            && if scene.before_action() || scene.chapter == 6 && self.chapter == 6 {
                self.chapter == scene.chapter
            } else {
                self.chapter == scene.chapter + 1
            }
    }
    pub(crate) fn mark_mainline(&mut self, bit: u32) {
        if self.campaign.steps & bit == 0 {
            self.campaign.steps |= bit;
            self.save_due = true;
        }
    }
    pub(crate) fn mainline_guard_victory(&mut self) {
        if self.chapter != 16 || self.campaign.pact != WaterPact::Separate {
            return;
        }
        self.mark_mainline(256);
        if self.campaign.steps & 512 == 0 {
            self.mark_mainline(512);
            let added = self.add_food(FoodIn::Hunt, 8);
            if added > 0 {
                self.notice(Text(
                    "Guard defeated · Food collected",
                    "守卫战胜利 · 已收下食物",
                ));
            }
        }
    }
    pub(crate) fn mainline_collect(&mut self, id: u32, portions: u32) {
        if portions == 0 || self.food_mission().is_some() {
            return;
        }
        match self.chapter {
            0 => self.mark_mainline(1),
            3 => self.mark_mainline(4),
            4 | 17 if id == AMBUSH_ID => self.mark_mainline(8),
            11 if id == crate::campaign::HERD_ID => self.mark_mainline(1),
            _ => {}
        }
    }
    pub(crate) fn mainline_roar(&mut self) {
        if self.food_mission().is_some() {
            return;
        }
        let p = self.player.pos;
        match self.chapter {
            2 if p.dist(WATER) < 12. => {
                self.territories[0] = true;
                self.mark_mainline(1);
            }
            4 | 17 => {
                if self
                    .animals
                    .iter()
                    .any(|a| a.id == AMBUSH_ID && a.active() && a.pos.dist(p) < 16.)
                {
                    self.mark_mainline(4);
                }
            }
            8 if p.dist(LOOKOUT) < 20. => self.mark_mainline(4),
            9 if p.dist(STONES[2]) < 6. => self.mark_mainline(1),
            12 if p.dist(HERD_TRACKS[0]) < 8. && self.campaign.steps & 2 != 0 => {
                self.mark_mainline(1)
            }
            16 if self.campaign.pact != WaterPact::Undecided => {
                let target = if self.campaign.pact == WaterPact::Shared {
                    SPRING + V2::new(-8., 4.)
                } else {
                    STONES[2]
                };
                if p.dist(target) < 6.
                    && self.campaign.guide.dist(target) < 7.
                    && (self.campaign.pact == WaterPact::Shared
                        || self.mainline_enemies_clear(&[120]))
                {
                    self.territories[2] = true;
                    self.mark_mainline(4);
                }
            }
            20 if p.dist(HERD_TRACKS[0]) < 8. => self.mark_mainline(1),
            5 | 18
                if self.campaign.raid_started
                    && !self.campaign.raid_done
                    && self.campaign.steps & 16 == 0
                    && self
                        .animals
                        .iter()
                        .any(|a| a.id == 152 && a.active() && a.pos.dist(p) < 16.) =>
            {
                for a in &mut self.animals {
                    if a.id == 152 {
                        a.begin_departure(CAMP + V2::new(0., -35.));
                    }
                }
                self.begin_raid_wave();
            }
            _ => {}
        }
    }
    /// Spawns the camp raid: a lone wounded scout for the lesson, then the pack.
    fn mobilise_raid(&mut self) {
        let lesson = self.chapter == 5
            && self.campaign.steps & 16 == 0
            && !self.animals.iter().any(|a| matches!(a.id, 150 | 151));
        if lesson {
            self.summon_animal(152, Species::Hyena, CAMP + V2::new(0., -14.), 0.);
            if let Some(a) = self.animals.iter_mut().find(|a| a.id == 152) {
                a.health = 34.;
                a.cooldown = 2.;
            }
            return;
        }
        self.begin_raid_wave();
    }
    fn begin_raid_wave(&mut self) {
        self.mark_mainline(16);
        for (id, x) in [(150, -5.), (151, 5.)] {
            self.summon_animal(id, Species::Hyena, CAMP + V2::new(x, -12.), 0.);
            if let Some(a) = self.animals.iter_mut().find(|a| a.id == id) {
                a.cooldown = (id - 150) as f32 * 1.4;
            }
        }
        self.notice(Text(
            "The scout backs off. The pack closes in.",
            "探路的退了，鬣狗一起扑上来。",
        ));
    }
    pub(crate) fn track_mainline(&mut self, dt: f32) {
        if self.food_mission().is_some() {
            return;
        }
        let p = self.player.pos;
        if self.chapter == 0 {
            if self.campaign.meals > 0 {
                self.mark_mainline(2);
            }
            if self.at_den() && self.campaign.steps & 3 == 3 {
                self.mark_mainline(4);
            }
        }
        if self.chapter == 1 {
            let site = WATER + V2::new(-18., 8.);
            if p.dist(site) < 12. {
                self.mark_mainline(1);
            }
            let wounded = self
                .animals
                .iter()
                .find(|a| a.id == 105)
                .is_some_and(|a| a.health < a.species.health());
            if self.campaign.steps & 1 != 0 && self.stats.dodges > self.story.start.dodges {
                self.mark_mainline(2);
            }
            if wounded {
                self.mark_mainline(4);
            }
            if self.campaign.steps & 7 == 7 && p.dist(site) > 22. {
                self.mark_mainline(8);
            }
        }
        if self.chapter == 2 && self.campaign.steps & 1 != 0 && p.dist(WATER) > 14. {
            self.mark_mainline(2);
        }
        if matches!(self.chapter, 4 | 17) {
            if self.animals.iter().any(|a| {
                a.id == AMBUSH_ID && a.alive() && a.pos.dist(p) < 15. && self.player.stalking
            }) {
                self.mark_mainline(2);
            }
        }
        if self.chapter == 8 && self.player.stalking && p.dist(LOOKOUT) < 20. {
            self.mark_mainline(2);
        }
        if self.chapter == 9 && self.campaign.steps & 3 == 3 && p.dist(STONES[2]) > 10. {
            self.mark_mainline(4);
        }
        if self.chapter == 15 && self.campaign.steps & 2 != 0 {
            self.mark_mainline(1);
        }
        if self.chapter == 18 && self.mainline_enemies_clear(&[130]) {
            self.mark_mainline(1);
        }
        if self.chapter == 19 && self.mainline_enemies_clear(&[140, 141]) {
            self.mark_mainline(1);
        }
        if matches!(self.chapter, 5 | 18) && (self.chapter == 5 || self.campaign.steps & 1 != 0) {
            if !self.campaign.raid_started && p.dist(CAMP) < 30. {
                self.campaign.raid_started = true;
                // The chapter's raid is the day's single camp check.
                if self.wild.raid_checked && self.narrative.crisis_resolved {
                    self.campaign.raid_done = true;
                } else {
                    self.wild.raid_checked = true;
                    self.campaign.raid_time = 180.;
                    self.mobilise_raid();
                }
                self.save_due = true;
            }
            if self.campaign.raid_started && !self.campaign.raid_done {
                // Chapter five first lets the player roar a lone scout away.
                let lesson = self.chapter == 5
                    && self.campaign.steps & 16 == 0
                    && !self.animals.iter().any(|a| matches!(a.id, 150 | 151));
                if lesson {
                    if self.mainline_enemies_clear(&[152]) {
                        self.begin_raid_wave();
                    }
                } else {
                    self.campaign.raid_time = (self.campaign.raid_time - dt).max(0.);
                    if self.mainline_enemies_clear(&[150, 151]) || self.campaign.raid_time == 0. {
                        if !self.mainline_enemies_clear(&[150, 151]) {
                            self.campaign.raid_loss = self.spend_food(FoodOut::Loss, 2);
                        }
                        for a in &mut self.animals {
                            if matches!(a.id, 150 | 151) {
                                a.begin_departure(CAMP + V2::new(0., -35.));
                            }
                        }
                        self.campaign.raid_done = true;
                        self.narrative.crisis_resolved = true;
                        self.notice(if self.campaign.raid_loss == 0 {
                            Text("Stores safe.", "鬣狗退了，储备没有丢失。")
                        } else {
                            Text(
                                "Raid loss: at most two portions.",
                                "它们叼走残肉，本次损失至多两份。",
                            )
                        });
                        self.save_due = true;
                    }
                }
            }
        }
    }
    pub(crate) fn mainline_objective(&self) -> Option<(V2, Text)> {
        let p = self.player.pos;
        let steps = self.campaign.steps;
        let at = |pos, hint| Some((pos, hint));
        let hunt = |id: Option<u32>| {
            self.animals
                .iter()
                .filter(|a| {
                    id.is_none_or(|id| a.id == id)
                        && !a.species.predator()
                        && (a.active() || a.corpse > 0. && a.food > 0)
                })
                .min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)))
                .map(|a| {
                    (
                        a.pos,
                        if a.alive() {
                            Text("L2 approach · A pounce", "L2 伏低接近 · A 扑击")
                        } else {
                            Text("Collect · X", "X 收集猎获")
                        },
                    )
                })
        };
        let fight = |ids: &[u32], pos| {
            self.animals
                .iter()
                .filter(|a| ids.contains(&a.id) && a.active())
                .min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)))
                .map(|a| {
                    (
                        a.pos,
                        Text(
                            "Dodge · B / Counter · A / Wounded · Y",
                            "B 侧闪 · A 反击 · Y 吼退重伤目标",
                        ),
                    )
                })
                .or(at(pos, Text("Approach the marked area", "前往标记区域")))
        };
        match self.chapter {
            0 if steps & 1 == 0 || self.pride.stores == 0 && steps & 2 == 0 => {
                hunt(Some(0)).or_else(|| hunt(None))
            }
            0 if steps & 2 == 0 => at(p, Text("Eat · X", "X 进食，让身体撑住")),
            0 | 3 if self.chapter == 0 || steps & 4 != 0 => {
                at(CAMP, Text("Return to camp", "回到干河边营地"))
            }
            1 if steps & 1 == 0 => at(
                WATER + V2::new(-18., 8.),
                Text("Approach the waterhole patrol", "接近水边的鬣狗"),
            ),
            1 if self.needs_dodge_practice() => None,
            1 if steps & 7 == 7 => at(LOOKOUT, Text("Leave the hunting range", "退离鬣狗巡猎范围")),
            1 => fight(&[105], WATER + V2::new(-18., 8.))
                .map(|(pos, _)| (pos, Text("A · Strike the hyena", "A 反击，击伤鬣狗"))),
            2 if steps & 1 == 0 => at(WATER + V2::new(-9., 0.), Text("Mark · Y", "Y 留下气味")),
            2 if steps & 2 == 0 => at(
                WATER + V2::new(-18., 0.),
                Text("Give the mother space", "退开，留出母狮的距离"),
            ),
            2 => None,
            3 if !self.pride.recruited => {
                at(LOOKOUT, Text("Make room · X", "X 退开，让塞娜靠近残肉"))
            }
            3 => hunt(Some(104)),
            4 | 17 if steps & 4 == 0 => self
                .animals
                .iter()
                .find(|a| a.id == AMBUSH_ID && a.active())
                .map(|a| {
                    (
                        a.pos + V2::new(0., -6.),
                        Text(
                            "L2 approach · Y drive toward Sena",
                            "L2 接近 · 上风口 Y 驱向塞娜",
                        ),
                    )
                })
                .or_else(|| hunt(Some(AMBUSH_ID))),
            4 | 17 => hunt(Some(AMBUSH_ID)),
            5 if !self.campaign.raid_started => {
                at(CAMP, Text("Return to defend camp", "返回营地防守"))
            }
            5 if self.raid_lesson_pending() => fight(&[152], CAMP).map(|(pos, _)| {
                (
                    pos,
                    Text("Y · Roar the wounded scout away", "Y 吼退重伤的探路鬣狗"),
                )
            }),
            5 => fight(&[150, 151], CAMP),
            6 if steps & 1 == 0 => self.cub_rescue().map(|s| {
                (
                    if p.dist(CUB_TRACK) > 8. && p.dist(CUB) > 12. {
                        CUB_TRACK
                    } else {
                        CUB
                    },
                    s.prompt(),
                )
            }),
            6 if self.campaign.instinct != Instinct::Undecided => {
                at(CUB, Text("Give Nara space", "留出距离，等待纳拉"))
            }
            6 => at(
                CUB,
                Text("Choose in the illustrated scene", "在插图剧情中作出抉择"),
            ),
            7 if self.campaign.guide.dist(PAINTED_STONES) >= 8. => self.mainline_escort(),
            7 if self.animals.iter().any(|a| {
                crate::campaign::CUB_PURSUERS.contains(&a.id)
                    && a.active()
                    && a.pos.dist(PAINTED_STONES) < 18.
            }) =>
            {
                fight(&crate::campaign::CUB_PURSUERS, PAINTED_STONES)
            }
            7 => at(
                PAINTED_STONES,
                Text("X · Share at the painted stones", "彩绘岩 X 共享猎物"),
            ),
            8 => at(
                LOOKOUT,
                if steps & 2 == 0 {
                    Text("L2 · Lower your posture", "L2 收低身体")
                } else if steps & 4 == 0 {
                    Text("Y · Call to Nara", "Y 向纳拉轻吼")
                } else {
                    Text("X · Share a meal", "X 留出进食的位置")
                },
            ),
            9 => at(
                if steps & 3 == 3 {
                    STONES[2] + V2::new(14., 0.)
                } else {
                    STONES[2]
                },
                if steps & 1 == 0 {
                    Text("Y · Mark the stone", "Y 在领地石留下气味")
                } else if steps & 2 == 0 {
                    Text("X · Inspect the stone", "X 查看领地石")
                } else {
                    Text("Leave the stone", "退离领地石")
                },
            ),
            10 => fight(&[210, 211, 212], STONES[1]).map(|(pos, _)| {
                (
                    pos,
                    if self.mainline_enemies_clear(&[210, 211, 212]) {
                        if self.territories[1] {
                            Text("Inspect bed · X", "X 查看干河床")
                        } else {
                            Text("Mark · Y", "Y 宣示渡口")
                        }
                    } else {
                        Text(
                            "Three guards · B / A / Y",
                            "三只守卫 · B 闪避 / A 反击 / Y 吼退",
                        )
                    },
                )
            }),
            11 => hunt(Some(crate::campaign::HERD_ID)).map(|(pos, prompt)| {
                (
                    pos,
                    if self
                        .animals
                        .iter()
                        .any(|a| a.id == crate::campaign::HERD_ID && a.alive())
                    {
                        if self.hunt_species() == Species::Giraffe {
                            Text("B · Evade kicks / A · Flank", "B 避开踢击 · A 攻击侧身")
                        } else {
                            Text("B · Evade stomp / A · Flank", "B 避开重踏 · A 攻击侧身")
                        }
                    } else {
                        prompt
                    },
                )
            }),
            12 => at(
                HERD_TRACKS[0],
                if steps & 2 == 0 {
                    Text("X · Inspect the tracks", "X 查看蹄印")
                } else {
                    Text("Y · Mark the tracks", "Y 在蹄印旁留下气味")
                },
            ),
            13 | 22 | 23 => self.mainline_escort(),
            14 if self.campaign.sisters_joined => at(
                PAINTED_STONES,
                Text("Return together", "与四头雌狮返回集合处"),
            ),
            14 => at(
                NACRE_FORD,
                Text("L2 lower posture · X scent", "L2 收低身体 · X 确认气味"),
            ),
            15 => at(
                if steps & 2 != 0 {
                    SPRING + V2::new(0., 15.)
                } else {
                    SPRING_BANK
                },
                if steps & 2 == 0 {
                    Text("X · Observe the shallows", "X 查看浅洼")
                } else {
                    Text("Leave the spring", "退离泉边")
                },
            ),
            16 if self.campaign.pact == WaterPact::Undecided => at(
                SPRING,
                Text(
                    "Choose in the illustrated scene",
                    "在插图剧情中选择用水路线",
                ),
            ),
            16 if self.campaign.pact == WaterPact::Separate
                && !self.mainline_enemies_clear(&[120]) =>
            {
                fight(&[120], STONES[2])
            }
            16 => self.mainline_escort().or(at(
                if self.campaign.pact == WaterPact::Shared {
                    SPRING + V2::new(-8., 4.)
                } else {
                    STONES[2]
                },
                Text("Confirm border · Y", "Y 确认边界"),
            )),
            18 if steps & 1 == 0 => fight(&[130], CAMP + V2::new(0., -22.)),
            18 if !self.campaign.raid_started => {
                at(CAMP, Text("Return to defend camp", "返回营地防守"))
            }
            18 if !self.campaign.raid_done => fight(&[150, 151], CAMP),
            18 if self.pride.stores == 0 => hunt(None),
            18 => at(p, Text("Eat · X", "X 进食，恢复饱腹")),
            19 if !self.mainline_enemies_clear(&[140, 141]) => fight(&[140, 141], WATER),
            19 => at(
                if steps & 2 == 0 {
                    WATER + V2::new(-8., 0.)
                } else {
                    WATER + V2::new(-18., 0.)
                },
                if steps & 2 == 0 {
                    Text("X · Approach the keeper", "X 接近守泉者")
                } else {
                    Text("Leave the waterhole", "退离水潭")
                },
            ),
            20 => at(
                if steps & 1 == 0 {
                    HERD_TRACKS[0]
                } else {
                    RIDGE_RENDEZVOUS
                },
                if steps & 1 == 0 {
                    Text("Y · Mark the tracks", "Y 在蹄印旁留下气味")
                } else {
                    Text("Reach the ridge rendezvous", "前往山脊会合处")
                },
            ),
            21 => fight(&[40], self.boss_clue()),
            _ => None,
        }
    }
    fn mainline_escort(&self) -> Option<(V2, Text)> {
        if self.finding_own_way() {
            return Some((
                self.story_route()
                    .get(self.campaign.site as usize)
                    .copied()
                    .unwrap_or(CAMP),
                if self.chapter == 23 && self.campaign.site >= 3 {
                    Text("X · Reunite at camp", "X 在营地相聚")
                } else {
                    Text(
                        "Read the trail · Find your own way",
                        "辨认来路 · 沿通路自行返回",
                    )
                },
            ));
        }
        let (from, to) = self.story_guide()?;
        if self.chapter == 13 && !self.campaign.flagged {
            return Some((from, Text("Inspect · X", "X 查看新鲜蹄印")));
        }
        if self.chapter == 23 && from.dist(CAMP) < 9. {
            return Some((CAMP, Text("Reunite · X", "X 在营地相聚")));
        }
        if self.chapter == 16 && from.dist(to) < 4. {
            return None;
        }
        let gap = from.dist(self.player.pos);
        Some((
            if gap >= 18. {
                from
            } else {
                from + (to - from).unit() * (7. - gap).clamp(0., 5.)
            },
            if gap >= 18. {
                Text("Return to Nara", "回到等候的纳拉身边")
            } else {
                Text("Follow Nara", "跟随纳拉")
            },
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{campaign::CUB_PURSUERS, game::Control, pride::Duty, save::SaveData, world::World};
    #[test]
    fn required_catches_recover_after_the_target_is_missing_on_reload() {
        for (chapter, id) in [
            (3, 104),
            (4, 103),
            (11, crate::campaign::HERD_ID),
            (17, 103),
        ] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            if matches!(chapter, 4 | 17) {
                g.campaign.steps = 7;
            }
            g.animals.retain(|a| a.id != id);
            checkpoint(&mut g, chapter);
            assert!(
                g.objective().is_some(),
                "chapter {} lost its catch",
                chapter + 1
            );
            assert!(
                g.animals.iter().any(|a| a.id == id),
                "chapter {} did not restore its target",
                chapter + 1
            );
        }
    }
    #[test]
    fn required_catches_can_be_confirmed_at_full_food_capacity() {
        for (chapter, id, bit) in [
            (3, 104, 4),
            (4, 103, 8),
            (11, crate::campaign::HERD_ID, 1),
            (17, 103, 8),
        ] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            if chapter == 11 {
                assert!(g.choose_story_route(11, 0));
            }
            g.campaign.steps = if matches!(chapter, 4 | 17) { 7 } else { 0 };
            let pos = CAMP + V2::new(25., -20.);
            let mut catch = Animal::new(id, Species::Zebra, pos, 0.);
            catch.health = 0.;
            catch.corpse = 60.;
            catch.food = 2;
            g.animals = vec![catch];
            g.player.pos = pos;
            g.pride.stores = g.food_capacity();
            let stock = g.pride.stores;
            let hunted = g.food_today().hunted;
            assert!(
                g.context().1.starts_with("X"),
                "chapter {}: {:?}",
                chapter + 1,
                g.context()
            );
            g.interact();
            assert_ne!(g.campaign.steps & bit, 0, "chapter {}", chapter + 1);
            assert_eq!(g.pride.stores, stock);
            assert_eq!(
                g.food_today().hunted,
                hunted,
                "confirmation cannot invent food"
            );
        }
    }
    #[test]
    fn an_early_zebra_kill_leaves_a_target_for_the_unfinished_approach_and_roar() {
        for chapter in [4, 17] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            g.campaign.steps = 1;
            let i = g.animals.iter().position(|a| a.id == AMBUSH_ID).unwrap();
            g.player.pos = g.animals[i].pos;
            g.hurt_animal(i, 1000.);
            g.interact();
            assert_eq!(g.campaign.steps & 15, 9);
            g.sync_story();
            for _ in 0..3600 {
                if g.ambush_zebra()
                    .is_some_and(|(_, a)| a.active() && a.arrival.is_none())
                {
                    break;
                }
                g.update(
                    1. / 60.,
                    Control::default(),
                    &crate::world::World::with_solids(vec![]),
                );
            }
            assert!(
                g.ambush_zebra().is_some_and(|(_, a)| a.active()),
                "chapter {} cannot perform its approach and roar",
                chapter + 1
            );
        }
    }
    #[test]
    fn mother_escort_at_the_fourth_waypoint_can_be_saved_before_recruitment() {
        let mut g = Game::new(1);
        g.chapter = 7;
        g.pride.recruited = true;
        g.pride.cub = true;
        g.sync_story();
        g.campaign.site = 4;
        g.campaign.guide = PAINTED_STONES;
        g.player.pos = PAINTED_STONES;
        checkpoint(&mut g, 7);
        assert_eq!(g.campaign.site, 4);
        assert!(!g.campaign.nara_joined);
        assert!(g.story_interact());
    }
    #[test]
    fn all_chapters_keep_a_valid_objective_after_expiry_and_reload() {
        for chapter in 0..24 {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = chapter >= 4;
            g.pride.cub = chapter >= 7;
            g.campaign.pact = if chapter >= 17 {
                WaterPact::Separate
            } else {
                WaterPact::Undecided
            };
            g.sync_story();
            for a in &mut g.animals {
                if matches!(a.id, 103 | 104 | 118) {
                    a.health = 0.;
                    a.food = 0;
                    a.corpse = 0.;
                    a.respawn = 0.;
                }
            }
            checkpoint(&mut g, chapter);
            let (pos, hint) = g
                .objective()
                .expect("unfinished chapters need a field target");
            assert!(
                pos.finite() && g.access().contains(pos),
                "chapter {}: {pos:?}",
                chapter + 1
            );
            assert!(!hint.0.is_empty() && !hint.1.is_empty());
        }
    }
    #[test]
    fn early_hunt_can_finish_the_remaining_approach_and_roar_without_more_food() {
        let world = World::with_solids(vec![]);
        for chapter in [4, 17] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            g.campaign.steps = 1;
            let i = g.animals.iter().position(|a| a.id == AMBUSH_ID).unwrap();
            g.player.pos = g.animals[i].pos;
            g.hurt_animal(i, 1000.);
            g.interact();
            checkpoint(&mut g, chapter);
            let stock = g.pride.stores;
            let hunted = g.food_today().hunted;
            for _ in 0..3600 {
                if g.ambush_zebra()
                    .is_some_and(|(_, a)| a.active() && a.arrival.is_none())
                {
                    break;
                }
                g.update(1. / 60., Control::default(), &world);
            }
            let target = g.ambush_zebra().unwrap().1.pos;
            g.player.pos = target + V2::new(0., -6.);
            g.player.stalking = true;
            g.track_mainline(0.);
            let p = g.player.pos;
            act(&mut g, &world, p, false, true);
            checkpoint(&mut g, chapter + 1);
            assert_eq!(g.food_today().hunted, hunted);
            assert_eq!(g.food_today().closing(), g.pride.stores);
            assert!(g.pride.stores <= stock);
        }
    }
    #[test]
    fn retreat_marker_is_outside_the_completion_radius() {
        let mut g = Game::new(1);
        g.chapter = 9;
        g.sync_story();
        g.campaign.steps = 3;
        g.player.pos = g.objective_pos();
        g.track_mainline(0.);
        assert_eq!(g.progress(), (1, 1));
    }
    #[test]
    fn mother_arrival_marks_a_blocking_pursuer_before_sharing() {
        let mut g = Game::new(1);
        g.chapter = 7;
        g.sync_story();
        g.campaign.guide = PAINTED_STONES;
        g.player.pos = PAINTED_STONES;
        g.animals.retain(|a| !CUB_PURSUERS.contains(&a.id));
        let enemy = PAINTED_STONES + V2::new(5., 0.);
        g.animals.push(Animal::new(4, Species::Hyena, enemy, 0.));
        assert!(!g.story_interaction_ready());
        assert_eq!(g.objective_pos(), enemy);
        defeat(&mut g, &[4]);
        assert!(g.story_interaction_ready());
        assert_eq!(g.objective_pos(), PAINTED_STONES);
    }
    #[test]
    fn guard_victory_adds_eight_food_once_and_alliance_adds_none() {
        for stores in [0, 5, 20] {
            for pact in [WaterPact::Shared, WaterPact::Separate] {
                let mut g = Game::new(1);
                g.chapter = 16;
                g.pride.recruited = true;
                g.pride.cub = true;
                g.campaign.nara_joined = true;
                g.campaign.sisters_joined = true;
                g.campaign.pact = pact;
                g.sync_story();
                g.sync_story();
                g.pride.stores = stores;
                g.sync_food_log();
                let hunted = g.food_today().hunted;
                if pact == WaterPact::Separate {
                    defeat(&mut g, &[120]);
                } else {
                    g.campaign.guide = SPRING + V2::new(-8., 4.);
                    g.player.pos = g.campaign.guide;
                    g.mainline_roar();
                    assert_ne!(g.campaign.steps & 4, 0);
                }
                let reward = if pact == WaterPact::Separate { 8 } else { 0 };
                assert_eq!(g.pride.stores, stores + reward);
                assert_eq!(g.food_today().hunted, hunted + reward);
                g.sync_story();
                checkpoint(&mut g, 16);
                g.sync_story();
                g.mainline_guard_victory();
                assert_eq!(g.pride.stores, stores + reward);
                assert_eq!(g.food_today().hunted, hunted + reward);
                if pact == WaterPact::Separate {
                    g.animals.retain(|a| a.id != 120);
                    g.sync_story();
                    assert_eq!(g.pride.stores, stores + 8);
                }
            }
        }
    }
    #[test]
    fn defeated_slope_guard_stays_defeated_after_corpse_expiry_and_reload() {
        let mut g = Game::new(1);
        g.chapter = 16;
        g.sync_story();
        g.campaign.pact = WaterPact::Separate;
        g.sync_story();
        defeat(&mut g, &[120]);
        g.animals.retain(|a| a.id != 120);
        checkpoint(&mut g, 16);
        assert!(g.mainline_enemies_clear(&[120]));
        assert_ne!(g.campaign.steps & 256, 0);
    }
    #[test]
    fn completed_catches_are_not_recreated_after_reload() {
        for (chapter, id, steps) in [(3, 104, 4), (4, 103, 15), (11, 118, 1), (17, 103, 15)] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            g.campaign.steps = steps;
            g.animals.retain(|a| a.id != id);
            checkpoint(&mut g, chapter);
            assert!(
                !g.animals.iter().any(|a| a.id == id),
                "chapter {}",
                chapter + 1
            );
        }
    }
    #[test]
    fn empty_stores_after_defending_camp_mark_food_instead_of_the_player() {
        let mut g = Game::new(1);
        g.chapter = 18;
        g.sync_story();
        g.campaign.steps = 1;
        g.campaign.raid_started = true;
        g.campaign.raid_done = true;
        g.pride.stores = 0;
        g.player.pos = CAMP;
        let target = g.objective().unwrap();
        assert_ne!(target.0, g.player.pos);
        assert!(target.1.1.contains("A"));
    }
    #[test]
    fn chapter_two_finishes_after_the_hyena_dies_before_the_dodge() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 1;
        g.sync_story();
        g.player.pos = WATER + V2::new(-18., 8.);
        g.player.health = 15.;
        g.campaign.steps = 1;
        let i = g.animals.iter().position(|a| a.id == 105).unwrap();
        g.hurt_animal(i, 1000.);
        assert_eq!(
            g.campaign.steps, 5,
            "damage is recorded before corpse expiry"
        );
        g.animals[i].corpse = 0.;
        g.update(0.01, Control::default(), &world);
        checkpoint(&mut g, 1);
        assert_eq!(g.progress(), (2, 4));
        assert!(
            g.objective().is_none(),
            "there is no remaining enemy to mark"
        );
        assert!(g.context().1.contains("B"));
        assert!(!g.context().1.contains("X"));
        g.update(
            0.05,
            Control {
                movement: V2::new(1., 0.),
                jump: true,
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.progress(), (3, 4));
        assert_eq!(g.objective_pos(), LOOKOUT);
        g.player.pos = LOOKOUT;
        g.update(0.01, Control::default(), &world);
        checkpoint(&mut g, 2);
    }
    #[test]
    fn chapter_two_practises_the_dodge_before_the_hyena_may_strike() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 1;
        g.sync_story();
        g.animals.retain(|a| a.id == 105);
        let site = WATER + V2::new(-18., 8.);
        let index = g.animals.iter().position(|a| a.id == 105).unwrap();
        g.animals[index].pos = site + V2::new(0., 4.);
        g.animals[index].arrival = None;
        g.player.pos = site + V2::new(0., -4.);
        g.player.stamina = g.player.max_stamina();
        for _ in 0..180 {
            g.update(1. / 60., Control::default(), &world);
        }
        assert!(g.needs_dodge_practice(), "the lesson opens on arrival");
        assert_eq!(g.player.health, 100., "the hyena waits for the lesson");
        assert_eq!(g.progress(), (1, 4));
        assert!(
            g.objective().is_none(),
            "the lesson happens where you stand"
        );
        assert_eq!(g.context().1, "原地侧推摇杆 + B，完成闪避");
        g.update(
            1. / 60.,
            Control {
                movement: V2::new(0., -1.),
                jump: true,
                ..Default::default()
            },
            &world,
        );
        assert!(!g.needs_dodge_practice(), "one dodge ends the lesson");
        assert_eq!(g.campaign.steps & 3, 3);
        g.update(1. / 60., Control::default(), &world);
        let hyena = g.animals.iter().find(|a| a.id == 105).unwrap();
        assert!(
            hyena.alert > 0. || hyena.windup > 0.,
            "the hyena engages once the dodge is known: pos {:?} alert {} windup {} player {:?}",
            hyena.pos,
            hyena.alert,
            hyena.windup,
            g.player.pos
        );
    }
    #[test]
    fn chapter_two_restores_only_a_missing_unfinished_enemy_after_reload() {
        let mut g = Game::new(1);
        g.chapter = 1;
        g.sync_story();
        g.player.pos = WATER + V2::new(-18., 8.);
        g.campaign.steps = 3;
        g.animals.retain(|a| a.id != 105);
        checkpoint(&mut g, 1);
        g.sync_story();
        assert_eq!(g.animals.iter().filter(|a| a.id == 105).count(), 1);
        assert!(g.objective_hint().1.starts_with("A"));
        g.campaign.steps = 7;
        g.animals.retain(|a| a.id != 105);
        checkpoint(&mut g, 1);
        assert!(!g.animals.iter().any(|a| a.id == 105));
        assert_eq!(g.objective_pos(), LOOKOUT);
    }
    fn act(g: &mut Game, world: &World, p: V2, x: bool, y: bool) {
        g.player.pos = p;
        g.player.roar = 0.;
        g.player.stamina = g.player.max_stamina();
        g.update(
            0.01,
            Control {
                interact: x,
                roar: y,
                ..Default::default()
            },
            world,
        );
    }
    fn defeat(g: &mut Game, ids: &[u32]) {
        for i in 0..g.animals.len() {
            if ids.contains(&g.animals[i].id) {
                g.hurt_animal(i, 2000.);
            }
        }
    }
    /// Chapter five: roar the wounded scout away, then clear the pack.
    fn raid(g: &mut Game, world: &World) {
        if let Some(i) = g.animals.iter().position(|a| a.id == 152 && a.active()) {
            let scout = g.animals[i].pos;
            act(g, world, scout + V2::new(0., -3.), false, true);
        }
        defeat(g, &[150, 151]);
    }
    fn checkpoint(g: &mut Game, expected: usize) {
        if g.campaign.instinct_performance > 0. {
            let world = World::with_solids(vec![]);
            while g.campaign.instinct_performance > 0. {
                g.update(0.05, crate::game::Control::default(), &world);
            }
        }
        assert_eq!(
            g.chapter,
            expected,
            "objective {:?}, steps {}, position {:?}",
            g.objective(),
            g.campaign.steps,
            g.player.pos
        );
        let data = SaveData {
            game: Some(g.clone()),
            ..Default::default()
        };
        *g = SaveData::decode(&serde_json::to_vec(&data).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(g.chapter, expected);
    }
    fn supply_pride(g: &mut Game, world: &World) {
        let chapter = g.chapter;
        while let Some(mission) = g.food_mission() {
            let target = mission.target;
            let mut catch = Animal::new(2, Species::Buffalo, g.player.pos, 0.);
            catch.health = 0.;
            catch.food = 4;
            catch.corpse = 60.;
            g.animals.retain(|a| a.id != 2);
            g.animals.insert(0, catch);
            let pos = g.player.pos;
            act(g, world, pos, true, false);
            assert_eq!(g.chapter, chapter);
            if g.pride.stores >= target {
                assert!(g.food_mission().is_none());
            }
        }
        checkpoint(g, chapter);
    }
    fn follow(g: &mut Game, world: &World) {
        let chapter = g.chapter;
        if g.finding_own_way() {
            for &point in g.story_route() {
                act(g, world, point, false, false);
            }
            if chapter == 23 {
                act(g, world, CAMP, true, false);
            }
            return;
        }
        for _ in 0..5000 {
            if g.chapter != chapter {
                return;
            }
            if g.chapter == 7 && g.campaign.guide.dist(PAINTED_STONES) < 8. {
                return;
            }
            if g.chapter == 23 && g.campaign.site >= 3 && g.campaign.guide.dist(CAMP) < 9. {
                act(g, world, CAMP, true, false);
                return;
            }
            let Some((from, to)) = g.story_guide() else {
                return;
            };
            g.player.pos = from + (to - from).unit() * 2.;
            g.update(0.05, Control::default(), world);
            if g.chapter == 16 && g.campaign.guide.dist(to) < 3. {
                act(g, world, to, false, true);
                return;
            }
        }
        panic!("guide stalled {:?}", g.story_guide());
    }
    #[test]
    fn all_24_chapters_complete_and_reload_on_both_instincts_and_both_pacts() {
        let world = World::with_solids(vec![]);
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            for pact in [WaterPact::Shared, WaterPact::Separate] {
                for hunt in 0..2 {
                    let mut g = Game::new(1);
                    g.wild.next_event = 600.;
                    g.wild.raid_checked = true;
                    // Combat is verified separately; here damage resolves actual
                    // mission actors while interactions drive the chapter state.
                    let prey = g.animals[0].pos;
                    defeat(&mut g, &[0]);
                    act(&mut g, &world, prey, true, false);
                    assert_eq!(g.chapter, 0, "collecting alone cannot finish the opening");
                    act(&mut g, &world, prey, true, false);
                    act(&mut g, &world, CAMP, false, false);
                    checkpoint(&mut g, 1);
                    let site = WATER + V2::new(-18., 8.);
                    act(&mut g, &world, site, false, false);
                    g.update(
                        0.05,
                        Control {
                            jump: true,
                            ..Default::default()
                        },
                        &world,
                    );
                    defeat(&mut g, &[105]);
                    act(&mut g, &world, site, false, false);
                    act(&mut g, &world, LOOKOUT, false, false);
                    checkpoint(&mut g, 2);
                    act(&mut g, &world, WATER + V2::new(-9., 0.), false, true);
                    act(&mut g, &world, WATER + V2::new(-18., 0.), false, false);
                    checkpoint(&mut g, 3);
                    assert_eq!(g.members(), 1);
                    act(&mut g, &world, LOOKOUT, true, false);
                    act(&mut g, &world, LOOKOUT + V2::new(2., 0.), true, false);
                    act(&mut g, &world, CAMP, false, false);
                    checkpoint(&mut g, 4);
                    assert_eq!(g.members(), 2);
                    assert!(g.assign_duty(0, Duty::Hunt));
                    let zebra = g.animals.iter().find(|a| a.id == AMBUSH_ID).unwrap().pos;
                    g.player.stalking = true;
                    g.player.pos = zebra + V2::new(0., -6.);
                    g.track_mainline(0.);
                    let p = g.player.pos;
                    act(&mut g, &world, p, false, true);
                    defeat(&mut g, &[AMBUSH_ID]);
                    act(&mut g, &world, zebra, true, false);
                    checkpoint(&mut g, 5);
                    supply_pride(&mut g, &world);
                    act(&mut g, &world, CAMP, false, false);
                    raid(&mut g, &world);
                    act(&mut g, &world, CAMP, false, false);
                    checkpoint(&mut g, 6);
                    defeat(&mut g, &CUB_PURSUERS);
                    act(&mut g, &world, CUB, true, false);
                    assert_eq!(g.chapter, 6, "rescue still requires an instinct");
                    assert!(g.choose_story_route(6, usize::from(instinct == Instinct::Threat)));
                    g.update(0.01, Control::default(), &world);
                    checkpoint(&mut g, 7);
                    follow(&mut g, &world);
                    act(&mut g, &world, PAINTED_STONES, true, false);
                    checkpoint(&mut g, 8);
                    assert_eq!(g.members(), 3);
                    assert!(g.assign_duty(1, Duty::Forage));
                    g.player.pos = LOOKOUT;
                    g.player.stalking = true;
                    g.track_mainline(0.);
                    act(&mut g, &world, LOOKOUT, false, true);
                    act(&mut g, &world, LOOKOUT, true, false);
                    checkpoint(&mut g, 9);
                    supply_pride(&mut g, &world);
                    act(&mut g, &world, STONES[2], false, true);
                    act(&mut g, &world, STONES[2], true, false);
                    act(&mut g, &world, STONES[2] + V2::new(12., 0.), false, false);
                    checkpoint(&mut g, 10);
                    g.update(0.01, Control::default(), &world);
                    defeat(&mut g, &[210, 211, 212]);
                    act(&mut g, &world, STONES[1], false, true);
                    act(&mut g, &world, STONES[1], true, false);
                    checkpoint(&mut g, 11);
                    assert!(g.choose_story_route(11, hunt));
                    let buffalo = g
                        .animals
                        .iter()
                        .find(|a| a.id == crate::campaign::HERD_ID)
                        .unwrap()
                        .pos;
                    defeat(&mut g, &[crate::campaign::HERD_ID]);
                    act(&mut g, &world, buffalo, true, false);
                    checkpoint(&mut g, 12);
                    act(&mut g, &world, HERD_TRACKS[0], true, false);
                    act(&mut g, &world, HERD_TRACKS[0], false, true);
                    checkpoint(&mut g, 13);
                    act(&mut g, &world, HERD_TRACKS[0], true, false);
                    follow(&mut g, &world);
                    checkpoint(&mut g, 14);
                    act(&mut g, &world, NACRE_FORD, true, false);
                    act(&mut g, &world, PAINTED_STONES, false, false);
                    checkpoint(&mut g, 15);
                    supply_pride(&mut g, &world);
                    assert_eq!(g.members(), 5);
                    act(&mut g, &world, SPRING_BANK, true, false);
                    act(&mut g, &world, SPRING + V2::new(0., 16.), false, false);
                    checkpoint(&mut g, 16);
                    assert!(g.choose_story_route(16, usize::from(pact == WaterPact::Separate)));
                    assert_eq!(g.chapter, 16, "selecting a route cannot finish it");
                    g.update(0.01, Control::default(), &world);
                    if pact == WaterPact::Separate {
                        defeat(&mut g, &[120]);
                    }
                    let gifts = g.food_today().gifts;
                    follow(&mut g, &world);
                    checkpoint(&mut g, 17);
                    assert_eq!(g.food_today().gifts, gifts);
                    assert!(g.assign_duty(1, Duty::Forage));
                    let zebra = g.animals.iter().find(|a| a.id == AMBUSH_ID).unwrap().pos;
                    g.player.pos = zebra + V2::new(0., -6.);
                    g.player.stalking = true;
                    g.track_mainline(0.);
                    let p = g.player.pos;
                    act(&mut g, &world, p, false, true);
                    defeat(&mut g, &[AMBUSH_ID]);
                    act(&mut g, &world, zebra, true, false);
                    checkpoint(&mut g, 18);
                    defeat(&mut g, &[130]);
                    act(&mut g, &world, CAMP, false, false);
                    defeat(&mut g, &[150, 151]);
                    act(&mut g, &world, CAMP, false, false);
                    g.player.hunger = 50.;
                    g.wild.meal_cooldown = 0.;
                    act(&mut g, &world, CAMP, true, false);
                    checkpoint(&mut g, 19);
                    defeat(&mut g, &[140, 141]);
                    act(&mut g, &world, WATER + V2::new(-8., 0.), true, false);
                    act(&mut g, &world, WATER + V2::new(-18., 0.), false, false);
                    checkpoint(&mut g, 20);
                    act(&mut g, &world, HERD_TRACKS[0], false, true);
                    act(&mut g, &world, RIDGE_RENDEZVOUS, false, false);
                    checkpoint(&mut g, 21);
                    defeat(&mut g, &[40]);
                    act(&mut g, &world, BOSS, false, false);
                    checkpoint(&mut g, 22);
                    follow(&mut g, &world);
                    checkpoint(&mut g, 23);
                    follow(&mut g, &world);
                    checkpoint(&mut g, 24);
                    assert!(g.boss_dead && g.territories.iter().all(|&v| v));
                    assert_eq!((g.campaign.instinct, g.campaign.pact), (instinct, pact));
                    assert_eq!(
                        g.hunt_species(),
                        if hunt == 0 {
                            Species::Elephant
                        } else {
                            Species::Giraffe
                        }
                    );
                }
            }
        }
    }
    #[test]
    fn scene_eligibility_and_cub_roles_follow_completed_actions() {
        let mut g = Game::new(1);
        assert!(!g.story_unlocked(&STORY_SCENES[0]));
        g.chapter = 6;
        g.sync_story();
        assert!(!g.story_unlocked(&STORY_SCENES[3]));
        g.campaign.steps = 1;
        assert!(g.story_unlocked(&STORY_SCENES[3]));
        for scene in &STORY_SCENES[4..] {
            assert!(!g.story_unlocked(scene), "premature scene {}", scene.id);
            assert!(!g.story_due(scene));
        }
        assert!(g.story_due(&STORY_SCENES[3]));
        assert!(
            g.field_actors()
                .iter()
                .any(|a| a.role == crate::narrative::FieldRole::Cub)
        );
        g.chapter = 16;
        assert!(g.story_unlocked(&STORY_SCENES[9]));
        assert!(!g.story_unlocked(&STORY_SCENES[10]));
        g.chapter = 2;
        assert_eq!(
            g.field_actors()
                .iter()
                .filter(|a| a.role == crate::narrative::FieldRole::Cub)
                .count(),
            3
        );
    }
    #[test]
    fn guides_walk_the_real_terrain_and_wait_for_the_player() {
        let world = World::new();
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            for chapter in [7, 13, 16, 22, 23] {
                let mut g = Game::new(1);
                g.chapter = chapter;
                g.pride.recruited = true;
                g.pride.cub = true;
                g.campaign.nara_joined = chapter != 7;
                g.campaign.pact = pact;
                g.sync_story();
                g.campaign.flagged = true;
                g.player.pos = CAMP + V2::new(30., 25.);
                let initial = g.campaign.guide;
                g.track_story(0.05, &world);
                assert_eq!(g.campaign.guide, initial, "distant player: {chapter}");
                for _ in 0..6000 {
                    let (from, to) = g.story_guide().unwrap();
                    g.player.pos = from + (to - from).unit() * 2.;
                    g.track_story(0.05, &world);
                    g.move_field_actors(0.05, &world);
                    assert!(world.body_clear(
                        g.campaign.guide,
                        g.pride.companions[0].yaw,
                        crate::world::Body::LION.scaled(0.8)
                    ));
                    if g.campaign.site as usize >= g.story_route().len()
                        && g.campaign.guide.dist(to) < 4.
                    {
                        break;
                    }
                }
                let (from, to) = g.story_guide().unwrap();
                assert!(from.dist(to) < 4., "chapter {chapter}: {from:?} -> {to:?}");
                assert!(g.campaign.site as usize >= g.story_route().len());
                if chapter == 7 {
                    let actors = g.field_actors();
                    let cub = actors
                        .iter()
                        .filter(|a| a.role == crate::narrative::FieldRole::Cub)
                        .min_by(|a, b| a.pos.dist(from).total_cmp(&b.pos.dist(from)))
                        .unwrap();
                    assert!(cub.pos.dist(from) < 2.);
                }
            }
        }
    }
    #[test]
    fn chapter_five_roars_the_wounded_scout_before_the_pack_attacks() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 5;
        g.pride.stores = 8;
        g.player.pos = CAMP;
        g.sync_story();
        g.track_mainline(0.);
        assert!(g.campaign.raid_started);
        assert!(
            g.mainline_enemies_clear(&[150, 151]),
            "the pack waits until the roar is learnt"
        );
        let scout_health = g.animals.iter().find(|a| a.id == 152).unwrap().health;
        assert!(
            (scout_health - 34.).abs() < 0.01,
            "the scout arrives already wounded"
        );
        // The scout never strikes while the lesson is open.
        for _ in 0..240 {
            g.update(1. / 60., Control::default(), &world);
        }
        assert_eq!(g.player.health, 100.);
        assert!(g.raid_lesson_pending());
        assert_eq!(g.objective_hint().1, "Y 吼退重伤的探路鬣狗");
        // One roar sends it off; the pack takes over.
        g.player.pos = g.animals.iter().find(|a| a.id == 152).unwrap().pos + V2::new(3., 0.);
        g.player.stamina = g.player.max_stamina();
        g.mainline_roar();
        assert!(!g.raid_lesson_pending());
        assert_eq!(
            g.animals
                .iter()
                .filter(|a| matches!(a.id, 150 | 151))
                .count(),
            2,
            "the pack replaces the scout"
        );
    }
    #[test]
    fn raid_timeout_loses_at_most_two_portions_once_and_reload_preserves_it() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 5;
        g.player.pos = CAMP;
        g.pride.stores = 5;
        g.sync_story();
        g.track_mainline(0.);
        // Chapter five sends a lone scout first: roar it away to start the raid.
        g.player.pos = g.animals.iter().find(|a| a.id == 152).unwrap().pos;
        g.mainline_roar();
        assert_eq!(
            g.animals
                .iter()
                .filter(|a| matches!(a.id, 150 | 151))
                .count(),
            2
        );
        g.track_mainline(180.);
        assert_eq!((g.campaign.raid_loss, g.pride.stores), (2, 3));
        g.track_mainline(180.);
        assert_eq!(g.pride.stores, 3);
        checkpoint(&mut g, 5);
        g.track_mainline(180.);
        assert_eq!((g.campaign.raid_loss, g.pride.stores), (2, 3));
        assert_eq!(g.progress(), (1, 1));
        let _ = world;
    }
}
