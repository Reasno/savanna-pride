//! Action-specific objectives and performances for the 24-chapter screenplay.
#[cfg(test)]
use crate::game::Animal;
use crate::{
    campaign::{AMBUSH_ID, BORDER_CLAIM_RADIUS, FORD_GUARDS, Instinct, THORN_GUARDS, WaterPact},
    content::*,
    food::{FoodIn, FoodOut},
    game::{Event, Game, Species},
    math::V2,
    world::{Body, World},
};

pub(crate) const REUNION_HOLD: f32 = 3.2;
pub(crate) const VICTORY_HOLD: f32 = 3.5;
pub(crate) const SENA_MEAL_HOLD: f32 = 2.9;
pub(crate) const SENA_MEAL_ID: u32 = 104;
pub(crate) const SENA_MEAL_SITE: V2 = V2::new(LOOKOUT.x + 2., LOOKOUT.z);
const SENA_CARRION: Text = Text("Follow the scent of carrion", "循着腐肉的气味走");
pub(crate) const SENA_LEFTOVERS: Text =
    Text("@x@  Collect the remaining meat", "@x@  收起剩下的肉");
const SENA_DRINK_DURATION: f32 = 3.;
const SPRING_ROAR_REPLY: u32 = 32;
const SPRING_ROAR_BEAT: f32 = 1.2;

impl Game {
    pub fn sena_gazelle(&self, id: u32) -> bool {
        id == SENA_MEAL_ID
    }
    pub fn sena_meal_elapsed(&self) -> Option<f32> {
        (self.chapter == 3 && self.pride.recruited && self.campaign.mainline_hold > 0.)
            .then(|| (SENA_MEAL_HOLD - self.campaign.mainline_hold).max(0.))
    }
    pub fn sena_meal_pos(&self) -> V2 {
        self.animals
            .iter()
            .find(|a| a.id == SENA_MEAL_ID)
            .map_or(SENA_MEAL_SITE, |a| a.pos)
    }
    pub(crate) fn sena_yield_ready(&self) -> bool {
        self.chapter == 3
            && !self.pride.recruited
            && self.player.pos.dist(self.sena_meal_pos()) < 3.2
            && self.pride.pos.dist(LOOKOUT) < 3.
    }
    pub fn sena_meal_pose(&self) -> Option<(f32, f32)> {
        let t = self.sena_meal_elapsed()?;
        let blend = ((t - 1.55) / 0.32).min((2.65 - t) / 0.34).clamp(0., 1.);
        (blend > 0. && self.pride.pos.dist(self.sena_meal_pos()) < 2.65)
            .then_some((blend * blend * (3. - 2. * blend), (t - 1.55) / 1.8))
    }
    pub(crate) fn stage_sena_meal(&mut self, dt: f32, world: &World) {
        use crate::math::angle_lerp;
        let Some(t) = self.sena_meal_elapsed() else {
            return;
        };
        let meal = self.sena_meal_pos();
        let access = self.access();
        let p = &mut self.player;
        let before = p.pos;
        let away = (p.pos - self.pride.pos).unit();
        let crowded = crate::world::body_contact(
            (p.pos, p.yaw, Body::LION),
            (self.pride.pos, self.pride.yaw, Body::LION.scaled(0.86)),
        )
        .1 > 0.02;
        let step = if t < 0.46 || (t < 1.55 && crowded) {
            dt * 1.65
        } else {
            0.
        };
        let facing = angle_lerp(p.yaw, (self.pride.pos - p.pos).angle(), (dt * 9.).min(1.));
        (p.pos, p.yaw) = access.move_body(
            world,
            before,
            p.yaw,
            before + away * step,
            facing,
            Body::LION,
        );
        p.speed = before.dist(p.pos) / dt;
        p.stalking = false;
        crate::gait::advance(&mut p.phase, "lion", p.speed, dt, 1., false);

        let sena = &mut self.pride;
        let before = sena.pos;
        let side = if p.pos.z > meal.z { -1. } else { 1. };
        let body = Body::LION.scaled(0.86);
        let site = (0..16)
            .map(|i| meal + V2::from_angle(i as f32 * std::f32::consts::TAU / 16.) * 1.95)
            .filter(|site| {
                let yaw = (meal - *site).angle();
                site.dist(p.pos) > 1.9
                    && world.body_clear(*site, yaw, body)
                    && access.body_clear(*site, yaw, body)
            })
            .min_by(|a, b| before.dist(*a).total_cmp(&before.dist(*b)))
            .unwrap_or(meal + V2::new(-0.65, side * 1.85));
        let clearance = before.dist(p.pos).min(1.75);
        if (0.3..1.55).contains(&t) && before.dist(site) > 0.08 {
            (sena.pos, sena.yaw) = world.navigate(
                access,
                &mut sena.navigation,
                before,
                sena.yaw,
                site,
                (dt * 4.2).min(before.dist(site)),
                body,
                dt,
                |pos| pos.dist(p.pos) >= clearance,
            );
        } else {
            let subject = if t < 0.3 || t >= 2.65 { p.pos } else { meal };
            let facing = angle_lerp(sena.yaw, (subject - before).angle(), (dt * 11.).min(1.));
            (sena.pos, sena.yaw) = access.move_body(world, before, sena.yaw, before, facing, body);
        }
        sena.speed = before.dist(sena.pos) / dt;
        crate::gait::advance(
            &mut sena.stride_phase,
            "lioness",
            sena.speed,
            dt,
            0.86,
            false,
        );
        // Give navigation time to finish before starting the eating pose.
        if t < 1.55 && sena.pos.dist(site) > 0.15 {
            self.campaign.mainline_hold =
                self.campaign.mainline_hold.max(SENA_MEAL_HOLD - 1.2 + dt);
        }
    }

    pub fn sena_drinking(&self) -> bool {
        self.chapter == 2
            && self.campaign.steps & 1 != 0
            && self.pride.speed < 0.1
            && self
                .water_actor_site(crate::narrative::FieldRole::Sena)
                .is_some_and(|site| self.pride.pos.dist(site) < 0.8)
    }
    fn beside_sena(&self) -> bool {
        self.player.pos.dist(self.pride.pos) < 18.
    }
    pub(crate) fn spring_return_words(&self) -> Text {
        Text(
            "Not today. Hunting time is over.",
            "不是今天。狩猎时间已过。",
        )
    }
    pub(crate) fn finish_reunion(&mut self, sister: u32) {
        self.campaign.reunion_retreat = u8::from(sister == crate::campaign::REUNION_SISTERS[1]);
        for a in self
            .animals
            .iter()
            .filter(|a| crate::campaign::REUNION_SISTERS.contains(&a.id))
        {
            let member = usize::from(a.id == crate::campaign::REUNION_SISTERS[1]) + 1;
            self.pride.companions[member].pos = a.pos;
            self.pride.companions[member].yaw = a.yaw;
        }
        self.animals
            .retain(|a| !crate::campaign::REUNION_SISTERS.contains(&a.id));
        self.campaign.sisters_joined = true;
        self.campaign.pride_hint = true;
        self.pride.home_duties[1] = crate::pride::Duty::Hunt;
        self.pride.home_duties[2] = crate::pride::Duty::Hunt;
        self.campaign.mainline_hold = REUNION_HOLD;
        self.target = None;
        self.player.attack = 0.;
        self.player.bite_origin = None;
        self.save_due = true;
    }
    pub fn mainline_scene_caption(&self) -> Option<(Option<Text>, Text)> {
        if self.final_kill_scene() {
            return Some((
                None,
                if self.campaign.final_kill_clock < 1.25 {
                    Text(
                        "The last gazelle stops at the rocks. The Ridge King closes in.",
                        "最后一只瞪羚停在岩壁前。赤岩之王压了上来。",
                    )
                } else if self.campaign.final_kill_clock < 2.2 {
                    Text(
                        "He slams the gazelle down. Its hooves fall silent.",
                        "他把瞪羚重重压倒。蹄声一下断了。",
                    )
                } else {
                    Text(
                        "The last meal lies beneath him. He turns from the gazelle and stares at you.",
                        "最后的一餐倒在他脚下。他丢开瞪羚，盯住了你。",
                    )
                },
            ));
        }
        if let Some(caption) = self.return_caption() {
            return Some(caption);
        }
        match self.chapter {
            3 if !self.pride.recruited && self.player.pos.dist(self.sena_meal_pos()) < 6. => {
                Some((
                    None,
                    Text(
                        "You find carrion under the acacia. Sena catches the scent too.",
                        "你在金合欢树下发现了腐肉。塞娜也闻到了气味。",
                    ),
                ))
            }
            3 if let Some(t) = self.sena_meal_elapsed() => Some((
                None,
                if self.sena_meal_pose().is_some() {
                    Text("Sena lowers her head for a bite.", "塞娜低下头，吃了一口。")
                } else if t > 2.6 {
                    Text(
                        "Sena lifts her head and looks at you.",
                        "塞娜抬起头，望向你。",
                    )
                } else {
                    Text(
                        "You step back to let Sena eat first.",
                        "你退开半步，让塞娜先吃。",
                    )
                },
            )),
            2 if self.sena_drinking() => Some((
                None,
                Text("Sena lowers her head and drinks.", "塞娜低下头，安心喝水。"),
            )),
            10 if self.campaign.mainline_hold > 1.65 => Some((
                None,
                Text(
                    "One sister backs away. The other shields her.",
                    "一头雌狮后退，另一头护在她身前。",
                ),
            )),
            10 if self.campaign.mainline_hold > 0. => Some((
                None,
                Text(
                    "Sena recognizes Imani and Kora and moves closer.",
                    "塞娜认出了伊玛妮和科拉，向她们走近。",
                ),
            )),
            19 if self.spring_standoff_active()
                && self.campaign.steps & SPRING_ROAR_REPLY == 0
                && self.campaign.spring_standoff_clock > 0.
                && self.watching_spring_standoff() =>
            {
                Some((
                    None,
                    Text(
                        "The Ridge King lowers his head on the far bank and growls at you.",
                        "赤岩之王在对岸压低头，朝你发出低吼。",
                    ),
                ))
            }
            21 if self.campaign.mainline_hold > 0. => Some((
                None,
                Text(
                    "The Ridge King has fallen. The valley is quiet.",
                    "赤岩之王倒下了。窄谷安静下来。",
                ),
            )),
            _ => None,
        }
    }

    pub(crate) fn ridge_party_waiting(&self) -> Option<V2> {
        if self.solo_final_battle() {
            return None;
        }
        [
            self.pride.pos,
            self.pride.companions[0].pos,
            self.pride.companions[1].pos,
            self.pride.companions[2].pos,
        ]
        .into_iter()
        .enumerate()
        .filter(|&(member, p)| self.hunter_available(member) && p.dist(RIDGE_RENDEZVOUS) >= 8.)
        .map(|(_, p)| p)
        .max_by(|a, b| {
            a.dist(RIDGE_RENDEZVOUS)
                .total_cmp(&b.dist(RIDGE_RENDEZVOUS))
        })
    }

    pub(crate) fn gathering_at_ridge(&self) -> bool {
        !self.final_hunt_active()
            && !self.solo_final_battle()
            && self.chapter == 20
            && self.campaign.steps & 1 != 0
            && self.player.pos.dist(RIDGE_RENDEZVOUS) < 12.
    }

    pub(crate) fn stage_ridge_party(&mut self, dt: f32, world: &World) {
        let access = self.access();
        let toward = (BOSS - RIDGE_RENDEZVOUS).unit();
        let side = V2::new(-toward.z, toward.x);
        let walk = |member,
                    pos: &mut V2,
                    yaw: &mut f32,
                    speed: &mut f32,
                    phase: &mut f32,
                    nav: &mut crate::world::Navigation| {
            let offset = [-3., 3., -5.5, 5.5][member];
            let body = Body::LION.scaled(if member == 0 {
                0.86
            } else {
                crate::game::Companion::scale(member)
            });
            let site = world.resolve_body(
                RIDGE_RENDEZVOUS + side * offset - toward * if member == 3 { 5. } else { 3. },
                *yaw,
                body,
            );
            let before = *pos;
            (*pos, *yaw) = world.navigate(
                access,
                nav,
                before,
                *yaw,
                site,
                (dt * 6.).min((before.dist(site) - 0.6).max(0.)),
                body,
                dt,
                |_| true,
            );
            *speed = pos.dist(before) / dt;
            crate::gait::advance(
                phase,
                if member == 3 { "lion" } else { "lioness" },
                *speed,
                dt,
                0.8,
                false,
            );
        };
        if self.pride.recruited {
            let p = &mut self.pride;
            walk(
                0,
                &mut p.pos,
                &mut p.yaw,
                &mut p.speed,
                &mut p.stride_phase,
                &mut p.navigation,
            );
        }
        for member in 1..4 {
            if self.hunter_available(member) {
                let p = &mut self.pride.companions[member - 1];
                walk(
                    member,
                    &mut p.pos,
                    &mut p.yaw,
                    &mut p.speed,
                    &mut p.stride_phase,
                    &mut p.navigation,
                );
            }
        }
    }

    pub(crate) fn stage_reunion(&mut self, dt: f32, world: &World) {
        use crate::math::angle_lerp;
        let access = self.access();
        let p = self.player.pos;
        let retreat = 1 + self.campaign.reunion_retreat as usize;
        let shield = 3 - retreat;
        let away = (self.pride.companions[retreat].pos - p).unit();
        let backing = self.campaign.mainline_hold > 1.65;
        let middle = (p + self.pride.companions[retreat].pos) * 0.5;
        let sena = &mut self.pride;
        let before = sena.pos;
        (sena.pos, sena.yaw) = world.navigate(
            access,
            &mut sena.navigation,
            before,
            sena.yaw,
            middle,
            (dt * 4.).min(before.dist(middle)),
            Body::LION.scaled(0.86),
            dt,
            |_| true,
        );
        sena.speed = sena.pos.dist(before) / dt;
        crate::gait::advance(
            &mut sena.stride_phase,
            "lioness",
            sena.speed,
            dt,
            0.86,
            false,
        );
        let nara = &mut self.pride.companions[0];
        let before = nara.pos;
        let site = middle + V2::new(-away.z, away.x) * 2.;
        (nara.pos, nara.yaw) = world.navigate(
            access,
            &mut nara.navigation,
            before,
            nara.yaw,
            site,
            (dt * 4.).min(before.dist(site)),
            Body::LION.scaled(crate::game::Companion::scale(1)),
            dt,
            |_| true,
        );
        nara.speed = nara.pos.dist(before) / dt;
        crate::gait::advance(
            &mut nara.stride_phase,
            "lioness",
            nara.speed,
            dt,
            crate::game::Companion::scale(1),
            false,
        );
        for (i, delta) in [
            (retreat, away * (dt * 1.65)),
            (
                shield,
                (self.pride.companions[retreat].pos
                    - away * 1.8
                    - self.pride.companions[shield].pos)
                    .unit()
                    * (dt * 1.45),
            ),
        ] {
            let c = &mut self.pride.companions[i];
            let before = c.pos;
            if backing {
                let body = Body::LION.scaled(crate::game::Companion::scale(i + 1));
                c.pos = access.separate_body(world, before, c.yaw, before + delta, body);
            }
            let face = if backing { p } else { self.pride.pos };
            c.yaw = angle_lerp(c.yaw, (face - c.pos).angle(), dt * 5.);
            c.speed = c.pos.dist(before) / dt;
            crate::gait::advance(
                &mut c.stride_phase,
                if i == 2 { "lion" } else { "lioness" },
                c.speed,
                dt,
                crate::game::Companion::scale(i + 1),
                false,
            );
        }
        if !backing {
            self.pride.yaw = angle_lerp(
                self.pride.yaw,
                (self.pride.companions[retreat].pos - self.pride.pos).angle(),
                dt * 5.,
            );
        }
    }

    /// The purpose and cause of the current action, including mid-chapter saves.
    pub fn chapter_brief(&self) -> (Text, Text) {
        if self.raid_lesson_pending() {
            return (
                Text("Learn the roar first", "先学会吼退"),
                Text(
                    "A wounded hyena stands by the meat. Sena lowers her muzzle and growls at it.",
                    "一只带伤的鬣狗守在肉边。塞娜压低鼻端，向它发出低吼。",
                ),
            );
        }
        if let Some(mission) = self.food_mission() {
            return (mission.title, mission.context);
        }
        if self.chapter == 23 {
            return (
                if self.at_camp_summit() {
                    Text("Roar from the summit", "在岩顶按 @y@ 狮吼")
                } else {
                    Text("Stand on the camp rock summit", "登上营地石块顶端")
                },
                Text(
                    "Your companions are home. Wind sweeps over the great rock and the resting places beneath it.",
                    "同伴们已经归家。风掠过巨岩，也掠过岩下的卧处。",
                ),
            );
        }
        if self.chapter == 22 {
            return (
                Text("Return along the trail", "沿来路返回"),
                Text(
                    "The battlefield is quiet. Your forelegs tremble. Familiar grass scents reach you from the trail.",
                    "战场安静下来，你的前腿仍在发抖。来路的风里，有熟悉的草味。",
                ),
            );
        }
        if self.chapter == 20 {
            return (
                match self.campaign.searches {
                    0 => Text("Search Sungrass for prey", "在日辉草原寻找猎物"),
                    1 => Text(
                        "Search the eastern territory for prey",
                        "在东岸领地寻找猎物",
                    ),
                    2 => Text("Search the spring hunting ground", "在泉边猎场寻找猎物"),
                    _ => Text("Follow the fleeing gazelle", "追随逃走的瞪羚"),
                },
                match self.campaign.searches {
                    0 => Text(
                        "Not a scrap remains at camp. Hunger is catching up. Find prey in Sungrass before the pride goes without another meal.",
                        "储食一口不剩，腹中一阵抽紧。大家都还饿着，得赶快去日辉草原找下一餐。",
                    ),
                    1 => Text(
                        "Sungrass is empty. Every track leads away, and the wind carries no prey scent. Try the east. You cannot return empty.",
                        "日辉草原空了，蹄印全都朝外，风里只有干草味。去东岸找，不能就这样空着肚子回去。",
                    ),
                    2 => Text(
                        "The east is empty too. Two territories, no prey. How much farther can you go hungry? Try the spring.",
                        "东岸也只剩干硬的旧印。两片领地都没有猎物，再饿着走下去，还能撑多久？去泉边找找。",
                    ),
                    _ => Text(
                        "One gazelle, after all that searching. Follow its hooves into the rocks. You cannot lose the only meal you have found.",
                        "找了这么远，终于找到这一只瞪羚。它正沿岩石间的兽道逃走，不能再让这一餐消失。",
                    ),
                },
            );
        }
        if self.chapter == 12 && self.campaign.steps & 2 != 0 {
            if self.campaign.steps & 1 == 0 {
                return (
                    Text("Hold the west slope", "守住西坡猎场"),
                    Text(
                        "The kill is not yours; a strange male's scent clings to it. Press @y@ beside the body to leave your own scent.",
                        "这具尸体不属于你们，上面留着陌生雄狮的气味。在尸体旁按 @y@ 留下自己的气味。",
                    ),
                );
            }
            return (
                Text("The west slope is marked", "西坡已经留下气味"),
                Text(
                    "Your scent lies beside the kill. The herd's fresh tracks lead north toward water.",
                    "尸体旁已经留下你的气味。兽群的新鲜蹄印朝北面的水源延伸。",
                ),
            );
        }
        if self.chapter == 21 && self.boss_dead {
            return (
                Text("The valley is quiet", "窄谷安静下来"),
                Text(
                    "The Ridge King lies still at the rock wall. The valley is quiet.",
                    "赤岩之王倒在窄谷岩壁下。山谷安静下来。",
                ),
            );
        }
        if let Some(brief) = self.instinct_brief() {
            return brief;
        }
        if let Some(words) = self.known_spring_brief() {
            return (CHAPTERS[self.chapter].goal, words);
        }
        let steps = self.campaign.steps;
        match self.chapter {
            13 if self.campaign.flagged => (
                Text("Trace the water trail", "辨认通往水源的兽迹"),
                Text(
                    "Nara follows the fresh hoofprints. Above the painted stones, she pauses and scents the wind.",
                    "纳拉沿新鲜蹄印前行，在彩绘岩上方停住，抬头辨认风里的气味。",
                ),
            ),
            11 if steps & 1 != 0 && !self.territories[1] => (
                Text("Claim the second territory", "宣示第二块领地"),
                Text("The hunt is complete. Old claw marks cover the nearby territory stone.", "合猎已经完成。旁边的领地石上，旧爪痕层层叠叠。"),
            ),
            11 if self.campaign.hunt_target != crate::campaign::HuntTarget::Undecided => (
                if self.hunt_species() == Species::Giraffe {
                    Text("Hunt the giraffe", "猎杀长颈鹿")
                } else {
                    Text("Hunt the elephant", "猎杀大象")
                },
                if self.hunt_species() == Species::Giraffe {
                    Text("The giraffe turns. Its hind legs lift dust from the ground.", "长颈鹿转过身，后腿带起尘土。")
                } else {
                    Text("The elephant turns. Its heavy steps shake the ground.", "大象转过身，沉重的脚步震着地面。")
                },
            ),
            2 if steps & 1 != 0 => (
                Text("Let Sena drink", "让塞娜安心饮水"),
                Text(
                    "Your scent is on the bank. Stay on your side and let Sena drink.",
                    "岸边已经留下你的气味。留在这一侧，让塞娜安心饮水。",
                ),
            ),
            3 if steps & 4 != 0 => (
                Text("Bring food home together", "与塞娜带食物回营"),
                Text(
                    "Sena stays beside you. The two of you can head back to camp.",
                    "塞娜留在你身侧。你们可以一起回营了。",
                ),
            ),
            3 if self.pride.recruited => (
                SENA_LEFTOVERS,
                Text(
                    "There is meat left to bring back with you.",
                    "还有些肉，可以带回营地。",
                ),
            ),
            6 if steps & 1 != 0 => (
                Text("Let Nara protect her cub", "回应纳拉的戒备"),
                Text(
                    "Nara shields her cub and watches your paws. Sena stands between you.",
                    "纳拉挡着幼崽，盯住你的前爪。塞娜站在你们之间。",
                ),
            ),
            10 if self.campaign.sisters_joined => (
                Text("Check the shallows for water", "查看浅滩是否有水"),
                Text(
                    "The sisters have joined. The five of you stand beside the riverbed, where the stones feel dry.",
                    "两姐妹已经入群。你们五头成年狮站在河床旁，石子间摸不到湿气。",
                ),
            ),
            10 => (
                Text("Go to the shallows for water", "去浅滩饮水"),
                Text(
                    "The water traces lead from the west slope to Pearl Shallows. Bring Sena and Nara to the bank.",
                    "水痕从西坡通向珍珠浅滩。带塞娜和纳拉到水边饮水。",
                ),
            ),
            14 => (
                Text("Drive off the Thorn pride", "击退荆棘三狮"),
                Text(
                    "Three Thorn lionesses block the painted stones. Their growls hold your companions behind you.",
                    "荆棘狮群的三头雌狮挡住彩绘岩。低吼声里，同伴停在你身后。",
                ),
            ),
            16 if steps & 8 != 0 => (
                Text("Bring the catch back to the spring", "带猎获回到泉边"),
                Text(
                    "The ambush has paid off. Return to the springbank grass with your companions.",
                    "伏击已经有了收获。和同伴回到泉边草丛。",
                ),
            ),
            16 if steps & 4 != 0 => (
                Text("Harvest the ambush", "收获伏击猎物"),
                Text(
                    "The herd has lowered its heads to drink. Stalk closer, pounce and collect one catch.",
                    "兽群已经低头饮水。潜行靠近，扑击并收取一只猎物。",
                ),
            ),
            16 if steps & 1 != 0 => (
                Text("Leave the bank clear", "给猎物留出泉岸"),
                Text(
                    "The herd is approaching. Stay in the grass and watch it drink.",
                    "兽群正走向泉岸。留在草边，等它们低头饮水。",
                ),
            ),
            17 if self.campaign.pact == WaterPact::Shared => (
                Text("Confirm the shared border", "确认共饮边界"),
                Text(
                    "Go to the marked bank on your own. Mark the border and leave the far bank to the Thorn pride.",
                    "独自前往泉岸的标记处划界，把对岸留给荆棘狮群。",
                ),
            ),
            17 if self.campaign.pact == WaterPact::Separate => {
                if steps & 256 != 0 {
                    (
                        Text("Mark the hunting ground", "宣示猎场"),
                        Text(
                            "The Thorn guards have withdrawn. Mark the boundary beside the territory stone.",
                            "荆棘守卫已经退走。在领地石旁划界，守住这一侧猎场。",
                        ),
                    )
                } else {
                    (
                        Text("Secure the Thorn hunting ground", "守住荆棘猎场"),
                        Text(
                            "Take the southern trail alone. Drive the Thorn guards away, then mark the territory stone.",
                            "独自沿南侧兽道前进。击退荆棘三狮后，在领地石旁划界。",
                        ),
                    )
                }
            }
            18 if self.campaign.pact == WaterPact::Shared => (
                Text("Hunt the spring zebra", "猎取泉边斑马"),
                Text(
                    "The Thorn pride holds the far bank. Hunt the marked zebra however you choose, then collect it.",
                    "荆棘狮群守着对岸。猎取标记的斑马，再收下食物。追猎或伏击都可以。",
                ),
            ),
            18 => (
                Text("Hunt the spring zebra", "猎取泉边斑马"),
                Text(
                    "The Thorn guards have withdrawn. Hunt the marked zebra however you choose, then collect it.",
                    "荆棘守卫已经退走。猎取标记的斑马，再收下食物。追猎或伏击都可以。",
                ),
            ),
            19 if steps & 1 != 0 && !self.campaign.raid_done && self.campaign.raid_started => (
                Text("Drive the hyenas from camp", "击退袭击营地的鬣狗"),
                Text(
                    "Hyenas are closing in along the edge of camp. Drive them off and protect the pride's food.",
                    "营地外缘响起鬣狗的叫声。赶走袭击者，守住大家的食物。",
                ),
            ),
            19 if steps & 1 != 0 && !self.campaign.raid_done => (
                Text("Return to camp", "返回营地"),
                self.spring_return_words(),
            ),
            19 if self.campaign.raid_done => (
                Text("The food is gone", "食物被偷空了"),
                Text(
                    "You nose through the storage place. Not one scrap remains. The pride is hungry; you must find the next meal now.",
                    "你低头翻找，连一口残肉也没留下。大家都还饿着，下一餐必须马上去找。",
                ),
            ),
            15 if steps & 2 != 0 && steps & 4 == 0 => (
                Text("Drink with the pride", "与狮群一起饮水"),
                Text("Your companions approach the shallows. Ripples gather around their lowered muzzles.", "同伴向浅洼走来，低下的鼻端旁漾开细纹。"),
            ),
            15 if steps & 4 != 0 => (
                Text("The pride has drunk", "狮群已饮过水"),
                Text(
                    "The pride has drunk. The distant herd watches the occupied bank.",
                    "全群已经饮过水。远处的兽群看着你们占住的近岸。",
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
            (3, SENA_MEAL_ID) => self.pride.recruited && self.campaign.steps & 4 == 0,
            (4 | 18, AMBUSH_ID) => self.campaign.steps & 8 == 0,
            (11, crate::campaign::HERD_ID) => self.campaign.steps & 1 == 0,
            (16, 96 | 97) => self.campaign.steps & 8 == 0,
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
        if scene.chapter == 10 {
            return self.chapter > 10
                || self.chapter == 10
                    && self.campaign.sisters_joined
                    && self.campaign.mainline_hold == 0.;
        }
        if self.food_mission().is_some() && scene.chapter >= self.chapter {
            return false;
        }
        if scene.chapter == 19 {
            self.chapter > 19 || self.chapter == 19 && self.campaign.steps & SPRING_ROAR_REPLY != 0
        } else if scene.before_action() {
            self.chapter >= scene.chapter
        } else {
            self.chapter > scene.chapter
                || scene.chapter == 6 && self.chapter == 6 && self.campaign.steps & 1 != 0
        }
    }
    pub fn story_due(&self, scene: &StoryScene) -> bool {
        if scene.chapter == 10 {
            return self.chapter == 10
                && self.story_unlocked(scene)
                && self.campaign.scenes_seen & scene.bit() == 0;
        }
        if scene.chapter == 19 {
            return self.spring_standoff_active()
                && self.campaign.steps & SPRING_ROAR_REPLY != 0
                && self.campaign.spring_standoff_clock >= SPRING_ROAR_BEAT
                && self.campaign.scenes_seen & scene.bit() == 0;
        }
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
    pub fn finish_story_scene(&mut self, scene: &StoryScene) {
        let resolve_standoff = scene.chapter == 19 && self.story_due(scene);
        self.campaign.scenes_seen |= scene.bit();
        if resolve_standoff {
            self.mark_mainline(1);
            self.narrative.subtitle = None;
            self.narrative.next_line = self.narrative.next_line.max(5);
            self.notice(Text("Return to camp", "返回营地"));
            self.track_mainline(0.);
        }
    }
    pub(crate) fn mark_mainline(&mut self, bit: u32) {
        if self.campaign.steps & bit != bit {
            self.campaign.steps |= bit;
            self.save_due = true;
        }
    }
    pub(crate) fn mainline_guard_victory(&mut self) {
        if self.chapter != 17
            || self.campaign.pact != WaterPact::Separate
            || self.campaign.steps & 256 == 0 && self.campaign.steps & (7 << 10) != 7 << 10
        {
            return;
        }
        self.mark_mainline(256);
        if self.campaign.steps & 512 == 0 {
            self.mark_mainline(512);
            let added = self.add_food(FoodIn::Hunt, 8);
            let collected = [
                Text(
                    "Guard defeated · Stores full · 0 portions collected",
                    "守卫战胜利 · 库存已满 · 入库0份",
                ),
                Text(
                    "Guard defeated · 1 portion collected",
                    "守卫战胜利 · 入库1份食物",
                ),
                Text(
                    "Guard defeated · 2 portions collected",
                    "守卫战胜利 · 入库2份食物",
                ),
                Text(
                    "Guard defeated · 3 portions collected",
                    "守卫战胜利 · 入库3份食物",
                ),
                Text(
                    "Guard defeated · 4 portions collected",
                    "守卫战胜利 · 入库4份食物",
                ),
                Text(
                    "Guard defeated · 5 portions collected",
                    "守卫战胜利 · 入库5份食物",
                ),
                Text(
                    "Guard defeated · 6 portions collected",
                    "守卫战胜利 · 入库6份食物",
                ),
                Text(
                    "Guard defeated · 7 portions collected",
                    "守卫战胜利 · 入库7份食物",
                ),
                Text(
                    "Guard defeated · 8 portions collected",
                    "守卫战胜利 · 入库8份食物",
                ),
            ];
            self.notice(collected[added as usize]);
        }
    }
    pub(crate) fn mainline_collect(&mut self, id: u32, portions: u32) {
        if portions == 0 || self.food_mission().is_some() {
            return;
        }
        match self.chapter {
            0 => self.mark_mainline(1),
            3 if id == SENA_MEAL_ID => self.mark_mainline(4),
            // Collecting the actual hunt target completes the hunt even if
            // the player caught it before the stalking or roar lesson.
            4 | 18 if id == AMBUSH_ID => self.mark_mainline(2 | 4 | 8),
            11 if id == crate::campaign::HERD_ID => self.mark_mainline(1),
            16 if crate::drinking::SPRING_GAZELLES.contains(&id) => self.mark_mainline(8),
            _ => {}
        }
    }
    #[cfg(test)]
    pub(crate) fn mainline_roar(&mut self) {
        self.mainline_roar_in(&World::new());
    }

    pub(crate) fn mainline_roar_in(&mut self, world: &World) {
        if self.food_mission().is_some() {
            return;
        }
        let p = self.player.pos;
        if self.chapter == 10 && self.campaign.sisters_joined && self.campaign.mainline_hold == 0. {
            self.begin_food_mission();
            if self.food_mission().is_some() {
                return;
            }
        }
        match self.chapter {
            23 if self.at_camp_summit() => self.mark_mainline(1),
            2 if p.dist(WATER) < 12. => {
                self.territories[0] = true;
                self.mark_mainline(1);
            }
            4 | 18 => {
                if self.animals.iter().any(|a| {
                    a.id == AMBUSH_ID
                        && a.active()
                        && a.pos.dist(p) <= 8.
                        && world.melee_clear(p, a.pos)
                }) {
                    self.mark_mainline(4);
                }
            }
            8 if p.dist(NARA_SHADE) < 20. && self.campaign.steps & 2 != 0 => self.mark_mainline(4),
            9 if p.dist(WEST_BOUNDARY) < 6. => self.mark_mainline(1),
            12 if p.dist(crate::west_threat::WEST_THREAT) < 8. && self.campaign.steps & 2 != 0 => {
                self.mark_mainline(1)
            }
            17 if self.border_claim_uncontested() && self.campaign.steps & 4 == 0 => {
                let target = self.border_claim_site().unwrap();
                if p.dist(target) < BORDER_CLAIM_RADIUS {
                    self.territories[2] = true;
                    if self.campaign.pact == WaterPact::Separate {
                        self.wild.secured[0] = true;
                    }
                    self.mark_mainline(4);
                    self.emit(Event::Claim, target);
                    self.notice(if self.campaign.pact == WaterPact::Shared {
                        Text(
                            "Border marked · The far bank stays open",
                            "边界已划定 · 对岸留给荆棘狮群",
                        )
                    } else {
                        Text(
                            "Border marked · Thorn hunting ground secured",
                            "边界已划定 · 荆棘猎场已守住",
                        )
                    });
                }
            }
            20 => {}
            5 | 19
                if self.campaign.raid_started
                    && !self.campaign.raid_done
                    && self.campaign.steps & 16 == 0
                    && self
                        .animals
                        .iter()
                        .any(|a| a.id == 152 && a.roar_vulnerable(p, world)) =>
            {
                self.scatter_wounded_predators_in(world);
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
                a.health = 28.;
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
        self.sync_thorn_guards();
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
            let guard = self.animals.iter().find(|a| a.id == 105);
            let wounded = guard.is_some_and(|a| a.health < a.species.health());
            let defeated = guard.map_or(self.campaign.steps & 4 != 0, |a| !a.active());
            if defeated {
                self.mark_mainline(1 | 2 | 4);
            }
            if self.campaign.steps & 1 != 0 && self.stats.dodges > self.story.start.dodges {
                self.mark_mainline(2);
            }
            if wounded {
                self.mark_mainline(4);
            }
        }
        if self.sena_drinking() && self.beside_sena() {
            self.campaign.sena_drink_clock =
                (self.campaign.sena_drink_clock + dt).min(SENA_DRINK_DURATION);
            if self.campaign.sena_drink_clock >= SENA_DRINK_DURATION {
                self.mark_mainline(2);
            }
        }
        if matches!(self.chapter, 4 | 18) {
            if self.animals.iter().any(|a| {
                a.id == AMBUSH_ID && a.alive() && a.pos.dist(p) < 15. && self.player.stalking
            }) {
                self.mark_mainline(2);
            }
        }
        if self.chapter == 8 && self.player.stalking && p.dist(NARA_SHADE) < 20. {
            self.mark_mainline(2);
        }
        if self.chapter == 16 {
            let withdrawn = p.dist(SPRING_BANK) > 8. && p.dist(SPRING) > 10.;
            if withdrawn {
                self.mark_mainline(1);
                let living: Vec<_> = self
                    .animals
                    .iter()
                    .filter(|a| crate::drinking::SPRING_GAZELLES.contains(&a.id) && a.active())
                    .collect();
                if self.narrative.spring_herd_released
                    && (living.is_empty()
                        || living.iter().any(|a| {
                            a.arrival.is_none()
                                && a.alert == 0.
                                && a.drinking.phase == crate::drinking::DrinkPhase::Drinking
                                && a.drinking.elapsed >= 1.5
                        }))
                {
                    self.mark_mainline(4);
                }
            }
        }
        if self.spring_standoff_active()
            && (self.campaign.steps & SPRING_ROAR_REPLY != 0
                || self.campaign.spring_standoff_clock > 0.
                || self.watching_spring_standoff() && self.spring_king_in_place())
        {
            if self.campaign.spring_standoff_clock == 0.
                && dt > 0.
                && self.campaign.steps & SPRING_ROAR_REPLY == 0
            {
                self.scatter_spring_herd();
                self.emit(crate::game::Event::Roar, SPRING_STANDOFF);
                self.save_due = true;
            }
            self.campaign.spring_standoff_clock =
                (self.campaign.spring_standoff_clock + dt).min(SPRING_ROAR_BEAT);
        }
        if self.chapter == 15 && self.mainline_enemies_clear(&[140, 141]) {
            self.mark_mainline(1);
            if self.campaign.steps & 2 != 0 && self.campaign.steps & 4 == 0 {
                // The cub walks in from the den at its own pace and must not
                // hold up the pride's drink.
                let ready = self.spring_arrival_hint().is_none() && self.at_spring_drink_site();
                if ready {
                    self.campaign.group_drink_clock =
                        (self.campaign.group_drink_clock + dt).min(3.);
                    if self.campaign.group_drink_clock >= 3. {
                        self.mark_mainline(4);
                        self.notice(Text(
                            "The pride has drunk · Leave the bank",
                            "狮群饮过水了 · 一起离开近岸",
                        ));
                    }
                }
            }
        }
        if matches!(self.chapter, 5 | 19) && (self.chapter == 5 || self.campaign.steps & 1 != 0) {
            if !self.campaign.raid_started && p.dist(CAMP) < 30. {
                self.campaign.raid_started = true;
                // The chapter's raid is the day's single camp check.
                if self.chapter == 5 && self.wild.raid_checked && self.narrative.crisis_resolved {
                    self.campaign.raid_done = true;
                } else {
                    self.wild.raid_checked = true;
                    self.campaign.raid_time = 180.;
                    self.mobilise_raid();
                    if self.chapter == 19 {
                        self.emit(crate::game::Event::Threat, CAMP);
                        self.notice(Text(
                            "Hyenas are attacking camp · Drive them off",
                            "鬣狗正在袭击营地 · 把它们赶走",
                        ));
                    }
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
                    if self.chapter == 5 || p.dist(CAMP) < 30. {
                        self.campaign.raid_time = (self.campaign.raid_time - dt).max(0.);
                    }
                    if self.mainline_enemies_clear(&[150, 151]) || self.campaign.raid_time == 0. {
                        if self.chapter == 19 {
                            self.steal_final_food();
                        } else if !self.mainline_enemies_clear(&[150, 151]) {
                            self.campaign.raid_loss = self.spend_food(FoodOut::Loss, 2);
                        }
                        for id in [150, 151] {
                            self.dismiss_animal(id);
                        }
                        self.campaign.raid_done = true;
                        self.narrative.crisis_resolved = true;
                        if self.chapter != 19 {
                            self.notice(if self.campaign.raid_loss == 0 {
                                Text("Stores safe.", "鬣狗退了，储备没有丢失。")
                            } else {
                                Text(
                                    "Raid loss: at most two portions.",
                                    "它们叼走残肉，本次损失至多两份。",
                                )
                            });
                        }
                        self.save_due = true;
                    }
                }
            }
        }
    }
    pub(crate) fn spring_king_in_place(&self) -> bool {
        self.animals.iter().any(|a| {
            a.id == 40 && a.active() && a.arrival.is_none() && a.pos.dist(SPRING_STANDOFF) < 1.5
        })
    }
    fn spring_standoff_active(&self) -> bool {
        self.chapter == 19 && self.food_mission().is_none() && self.campaign.steps & 1 == 0
    }
    fn watching_spring_standoff(&self) -> bool {
        self.player.pos.dist(SPRING_WATCH) < 5. || self.player.pos.dist(SPRING_BANK) < 6.
    }
    pub fn ridge_king_visible(&self) -> bool {
        self.spring_standoff_active()
            || self.chapter == 20 && self.campaign.searches == 3
            || self.chapter >= crate::campaign::BOSS_CHAPTER
    }
    pub fn spring_king_roaring(&self) -> bool {
        self.spring_standoff_active()
            && self.campaign.steps & SPRING_ROAR_REPLY == 0
            && (0. ..SPRING_ROAR_BEAT).contains(&self.campaign.spring_standoff_clock)
            && self.campaign.spring_standoff_clock > 0.
    }
    pub(crate) fn handle_spring_roar(&mut self) -> bool {
        if !self.spring_standoff_active() || self.player.pos.dist(SPRING_BANK) >= 6. {
            return false;
        }
        if self.campaign.steps & SPRING_ROAR_REPLY == 0
            && self.campaign.spring_standoff_clock >= SPRING_ROAR_BEAT
            && self.spring_king_in_place()
        {
            self.mark_mainline(SPRING_ROAR_REPLY);
            self.campaign.spring_standoff_clock = 0.;
            self.player.yaw = (SPRING_STANDOFF - self.player.pos).angle();
            self.player.roar = 7.;
            self.stats.roars += 1;
            self.emit(crate::game::Event::Roar, self.player.pos);
        }
        true
    }
    pub(crate) fn spring_escort(&self) -> bool {
        self.chapter == 19
            && !self.campaign.raid_done
            && (self.campaign.steps & 1 == 0 || self.player.pos.dist(CAMP) >= 30.)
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
                        if a.alive() && self.chapter == 0 {
                            Text(
                                "@l2@ · Stalk from the side or rear / @a@ · Pounce",
                                "@l2@ 从侧后潜行 · @a@ 扑击",
                            )
                        } else if a.alive() {
                            Text("@l2@ approach · @a@ pounce", "@l2@ 伏低接近 · @a@ 扑击")
                        } else {
                            Text("Collect · @x@", "@x@ 收集猎获")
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
                            "Dodge · @b@ / Counter · @a@ / Wounded · @y@",
                            "@b@ 侧闪 · @a@ 反击 · @y@ 吼退重伤目标",
                        ),
                    )
                })
                .or(at(pos, Text("Approach the marked area", "前往标记区域")))
        };
        match self.chapter {
            0 if steps & 1 == 0 || self.pride.stores == 0 && steps & 2 == 0 => {
                hunt(Some(0)).or_else(|| hunt(None))
            }
            0 if steps & 2 == 0 => {
                if let Some((water, reach)) = self.drinking_water() {
                    let away = if p.dist(water) > 0.01 {
                        (p - water).unit()
                    } else {
                        (CAMP - water).unit()
                    };
                    at(
                        water + away * (reach + 3.),
                        Text(
                            "Leave the bank · Then eat with @x@",
                            "离开水边，再按 @x@ 进食",
                        ),
                    )
                } else {
                    at(p, Text("Eat · @x@", "@x@ 进食，让身体撑住"))
                }
            }
            0 | 3 if self.chapter == 0 || steps & 4 != 0 => {
                at(CAMP, Text("Return to camp", "回到干河边营地"))
            }
            1 if steps & 1 == 0 => at(
                WATER + V2::new(-18., 8.),
                Text("Approach the waterhole patrol", "接近水边的鬣狗"),
            ),
            1 if self.needs_dodge_practice() => None,
            1 if steps & 7 == 7 => at(
                WATER + V2::new(-9., 0.),
                Text(
                    "Go to the bank · @y@ leave your scent",
                    "到河边 · @y@ 留下气味",
                ),
            ),
            1 => fight(&[105], WATER + V2::new(-18., 8.))
                .map(|(pos, _)| (pos, Text("@a@ · Strike the hyena", "@a@ 反击，击伤鬣狗"))),
            2 if steps & 1 == 0 => at(WATER + V2::new(-9., 0.), Text("Mark · @y@", "@y@ 留下气味")),
            2 if !self.beside_sena() => at(
                self.pride.pos,
                Text("Return to Sena at the bank", "回到岸边的塞娜身边"),
            ),
            2 => at(
                self.player.pos,
                Text("Wait for Sena to drink", "等待塞娜饮水"),
            ),
            3 if !self.pride.recruited => at(
                self.sena_meal_pos(),
                if self.sena_yield_ready() {
                    Text("@x@ · Let Sena eat first", "@x@ 让塞娜先吃")
                } else if p.dist(LOOKOUT) < 6. {
                    Text("Wait for Sena by the tree", "在树下等塞娜走近")
                } else {
                    SENA_CARRION
                },
            ),
            3 if self.sena_meal_elapsed().is_some() => None,
            3 => at(self.sena_meal_pos(), SENA_LEFTOVERS),
            18 => self.ambush_zebra().and_then(|(_, a)| {
                if a.active() {
                    at(a.pos, Text("Hunt the marked zebra", "猎取标记的斑马"))
                } else if a.corpse > 0. && a.food > 0 {
                    at(a.pos, Text("@x@ · Collect the zebra", "@x@ 收取斑马"))
                } else {
                    at(
                        crate::campaign::SPRING_ZEBRA,
                        Text("Watch for the zebra", "留意泉边的斑马"),
                    )
                }
            }),
            4 if steps & 4 == 0 => self
                .animals
                .iter()
                .find(|a| a.id == AMBUSH_ID && a.active())
                .map(|a| {
                    (
                        if a.alert > 0. || a.ambush_returning {
                            a.pos
                        } else {
                            a.pos + V2::new(0., -6.)
                        },
                        Text(
                            "@l2@ approach the marker · @y@ call Sena",
                            "@l2@ 沿标记接近 · @y@ 叫塞娜合围",
                        ),
                    )
                })
                .or_else(|| hunt(Some(AMBUSH_ID))),
            4 => hunt(Some(AMBUSH_ID)),
            5 if !self.campaign.raid_started => {
                at(CAMP, Text("Return to defend camp", "返回营地防守"))
            }
            5 if self.raid_lesson_pending() => fight(&[152], CAMP).map(|(pos, _)| {
                (
                    pos,
                    if p.dist(pos) <= 12. {
                        Text(
                            "@y@ · Roar the wounded scout away",
                            "@y@ 吼退重伤的探路鬣狗",
                        )
                    } else {
                        Text("Get closer to the wounded scout", "靠近重伤的探路鬣狗")
                    },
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
                Text("@x@ · Share at the painted stones", "彩绘岩 @x@ 共享猎物"),
            ),
            8 => at(
                NARA_SHADE,
                if steps & 2 == 0 {
                    Text("@l2@ · Lower your posture", "@l2@ 收低身体")
                } else if steps & 4 == 0 {
                    Text("@y@ · Call to Nara", "@y@ 向纳拉轻吼")
                } else {
                    Text("@x@ · Share a meal", "@x@ 留出进食的位置")
                },
            ),
            9 => at(
                WEST_BOUNDARY,
                if steps & 1 == 0 {
                    Text("@y@ · Mark the stone", "@y@ 在领地石留下气味")
                } else {
                    Text("@x@ · Inspect the stone", "@x@ 查看领地石")
                },
            ),
            10 => at(
                DRY_POOL_BANK,
                if !self.campaign.sisters_joined && p.dist(DRY_POOL_BANK) >= 12. {
                    Text("Go to the shallows for water", "去浅滩饮水")
                } else if !self.campaign.sisters_joined {
                    Text(
                        "Lionesses block the bank · @b@ dodge or @y@ call",
                        "雌狮挡住岸边 · @b@ 闪开或 @y@ 低吼",
                    )
                } else {
                    Text("@x@ · Inspect the dry shallows", "@x@ 查看干涸浅滩")
                },
            ),
            11 if steps & 1 != 0 && !self.territories[1] => at(
                STONES[1],
                Text("@y@ · Claim the second territory", "@y@ 宣示第二块领地"),
            ),
            11 => hunt(Some(crate::campaign::HERD_ID)).map(|(pos, prompt)| {
                (
                    pos,
                    if self
                        .animals
                        .iter()
                        .any(|a| a.id == crate::campaign::HERD_ID && a.alive())
                    {
                        if self.hunt_species() == Species::Giraffe {
                            Text(
                                "@b@ · Evade kicks / @a@ · Flank",
                                "@b@ 避开踢击 · @a@ 攻击侧身",
                            )
                        } else {
                            Text(
                                "@b@ · Evade stomp / @a@ · Flank",
                                "@b@ 避开重踏 · @a@ 攻击侧身",
                            )
                        }
                    } else {
                        prompt
                    },
                )
            }),
            12 => at(
                crate::west_threat::WEST_THREAT,
                if steps & 2 == 0 {
                    Text(
                        "Follow blood and male scent · @x@ Inspect",
                        "循血腥与雄狮气味 · @x@ 查看尸体",
                    )
                } else {
                    Text("@y@ · Mark your hunting ground", "@y@ 留下气味，守住猎场")
                },
            ),
            23 if self.campaign.flagged => {
                use crate::world::{CAMP_ASCENT_BASE, CAMP_ASCENT_CREST, CAMP_SUMMIT};
                let p = self.player.pos;
                let target = if p.z >= CAMP.z + 8. && p.x < CAMP.x + 7. {
                    CAMP_SUMMIT
                } else if (CAMP.x + 3.5..=CAMP.x + 7.).contains(&p.x)
                    && p.z >= CAMP_ASCENT_BASE.z - 1.
                {
                    CAMP_ASCENT_CREST
                } else {
                    CAMP_ASCENT_BASE
                };
                at(
                    target,
                    if self.at_camp_summit() {
                        if self.campaign.steps & 1 != 0 {
                            Text("Your roar carries over home", "狮吼响彻家园")
                        } else {
                            Text("@y@ · Roar from the summit", "@y@ 在岩顶狮吼")
                        }
                    } else {
                        Text(
                            "Walk up the side slope · Reach the summit",
                            "沿侧坡走上石顶",
                        )
                    },
                )
            }
            13 | 22 | 23 => self.mainline_escort(),
            14 => fight(&FORD_GUARDS, PAINTED_STONES).map(|(pos, _)| {
                (
                    pos,
                    Text(
                        "@b@ Dodge / @a@ Counter / @y@ Roar at wounded guards",
                        "@b@ 闪避 · @a@ 反击 · @y@ 吼退重伤守卫",
                    ),
                )
            }),
            16 if steps & 8 != 0 => at(
                SIDE_SPRING,
                Text(
                    "Return with the catch · Springbank grass",
                    "带猎获回到泉边草丛",
                ),
            ),
            16 if steps & 4 != 0 => {
                let target = self
                    .animals
                    .iter()
                    .filter(|a| {
                        crate::drinking::SPRING_GAZELLES.contains(&a.id)
                            && (a.active() || a.food > 0)
                    })
                    .min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)));
                target.map(|a| {
                    (
                        a.pos,
                        if a.active() {
                            Text("@l2@ · Stalk / @a@ · Pounce", "@l2@ 潜行靠近 / @a@ 扑击")
                        } else {
                            Text("@x@ · Collect the catch", "@x@ 收取伏击猎物")
                        },
                    )
                })
            }
            16 => at(
                SIDE_SPRING,
                if p.dist(SPRING_BANK) <= 8. || p.dist(SPRING) <= 10. {
                    Text(
                        "Move into the grass · Leave room to drink",
                        "退到草边，让动物来饮水",
                    )
                } else {
                    Text(
                        "Wait in the grass · Watch the herd drink",
                        "留在草边，等兽群低头饮水",
                    )
                },
            ),
            17 if self.campaign.pact == WaterPact::Undecided => at(
                SPRING,
                Text(
                    "Choose in the illustrated scene",
                    "在插图剧情中选择用水路线",
                ),
            ),
            17 if self.campaign.pact == WaterPact::Separate && !self.border_claim_uncontested() => {
                if self.animals.iter().any(|a| {
                    THORN_GUARDS.contains(&a.id)
                        && a.active()
                        && a.arrival.is_some()
                        && a.pos.dist(a.home) > 8.
                }) {
                    at(
                        STONES[2],
                        Text("Go to the Thorn hunting ground", "前往荆棘猎场"),
                    )
                } else {
                    fight(&THORN_GUARDS, STONES[2])
                }
            }
            17 => self
                .border_claim_site()
                .and_then(|site| at(site, Text("@y@ · Mark the border", "@y@ 划界"))),
            19 if steps & SPRING_ROAR_REPLY != 0 && steps & 1 == 0 => at(
                SPRING_BANK,
                Text("Your roar carries across the spring", "你的吼声越过泉水"),
            ),
            19 if steps & 1 == 0
                && self.spring_king_in_place()
                && self.campaign.spring_standoff_clock >= SPRING_ROAR_BEAT =>
            {
                at(
                    SPRING_BANK,
                    Text("@y@ · Answer his roar from the bank", "在近岸按 @y@ 回吼"),
                )
            }
            19 if steps & 1 == 0 => at(
                SPRING_WATCH,
                Text("Watch the spring from a distance", "在远处观察泉边"),
            ),
            19 if !self.campaign.raid_done
                && (!self.campaign.raid_started || p.dist(CAMP) >= 30.) =>
            {
                at(CAMP, Text("Return to camp", "返回营地"))
            }
            19 if !self.campaign.raid_done => fight(&[150, 151], CAMP),
            19 => at(
                CAMP,
                Text("The hyenas stole all the food", "鬣狗偷走了全部食物"),
            ),
            15 if self
                .animals
                .iter()
                .any(|a| matches!(a.id, 140 | 141) && a.active() && a.arrival.is_some()) =>
            {
                at(
                    SPRING_BANK,
                    Text("Follow the tracks to Splitrock", "沿蹄印前往裂石泉"),
                )
            }
            15 if !self.mainline_enemies_clear(&[140, 141]) => fight(&[140, 141], SPRING_BANK),
            15 => at(
                self.spring_drink_site(),
                if steps & 2 == 0 {
                    Text("@x@ · Drink together", "@x@ 一起饮水")
                } else if steps & 4 == 0 {
                    if self.at_spring_drink_site() {
                        self.spring_arrival_hint().unwrap_or(Text(
                            "Wait by the water for everyone",
                            "在水边等同伴一起喝完",
                        ))
                    } else {
                        Text(
                            "Return to the bank · Drink with the pride",
                            "回到岸边，和同伴一起饮水",
                        )
                    }
                } else {
                    Text("The pride has drunk", "狮群已饮过水")
                },
            ),
            20 if self.gathering_at_ridge()
                && p.dist(RIDGE_RENDEZVOUS) < 7.
                && let Some(member) = self.ridge_party_waiting() =>
            {
                at(
                    member,
                    Text("Wait for the pride at the ridge", "留在山脊，等同伴到齐"),
                )
            }
            21 if self.boss_dead => at(p, Text("The valley is quiet", "窄谷安静下来")),
            20 => at(
                if self.campaign.searches >= 2 {
                    self.final_chase_target()
                } else {
                    crate::final_hunt::EMPTY_HUNT_SITES
                        .get(self.campaign.searches as usize)
                        .copied()
                        .unwrap_or(self.boss_clue())
                },
                match self.campaign.searches {
                    0 => Text("Search Sungrass for prey", "在日辉草原寻找猎物"),
                    1 => Text(
                        "Search the eastern territory for prey",
                        "在东岸领地寻找猎物",
                    ),
                    2 => Text("Search the spring hunting ground", "在泉边猎场寻找猎物"),
                    _ => Text("Follow the fleeing gazelle", "追随逃走的瞪羚"),
                },
            ),
            21 => fight(&[40], self.boss_clue())
                .map(|(pos, _)| (pos, Text("Defeat the Ridge King", "战胜赤岩之王"))),
            _ => None,
        }
    }
    fn mainline_escort(&self) -> Option<(V2, Text)> {
        if let Some(member) = self.pending_return_hunter() {
            return Some((
                self.return_hunter_site(member),
                self.return_talk_prompt(member),
            ));
        }
        if self.chapter == 22 && self.campaign.return_speaker.is_some() {
            return Some((
                self.player.pos,
                Text("Wait for the head rub", "等待蹭颊回应"),
            ));
        }
        if self.finding_own_way() {
            return Some((
                self.story_route()
                    .get(self.forward_story_site())
                    .copied()
                    .unwrap_or(CAMP),
                if self.chapter == 23 && self.campaign.site >= 3 {
                    Text("@x@ · Reunite at camp", "@x@ 在营地相聚")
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
            return Some((HERD_TRACKS[0], Text("Inspect · @x@", "@x@ 查看新鲜蹄印")));
        }
        if self.chapter == 23 && from.dist(CAMP) < 9. {
            return Some((CAMP, Text("Reunite · @x@", "@x@ 在营地相聚")));
        }
        let gap = from.dist(self.player.pos);
        if self.guide_catching_up() {
            return Some((
                self.player.pos,
                Text("Wait for Nara to catch up", "稍候，让纳拉跟上"),
            ));
        }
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
    fn opening_meal_leaves_the_drinking_area_before_offering_x_to_eat() {
        for center in [WATER, SPRING] {
            for offset in [V2::default(), V2::new(-2., 0.)] {
                let mut g = Game::new(1);
                g.animals.clear();
                g.campaign.steps = 1;
                g.pride.stores = 2;
                g.player.pos = center + offset;
                g.player.hunger = 50.;
                g.player.health = g.player.max_health() - 12.;
                let saved = SaveData {
                    game: Some(g),
                    ..Default::default()
                };
                let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                    .unwrap()
                    .game
                    .unwrap();
                let (_, reach) = g.drinking_water().unwrap();
                let target = g.objective_pos();
                assert!(target.dist(center) > reach);
                assert_eq!(g.objective_hint().1, "离开水边，再按 @x@ 进食");
                assert_eq!(g.context().1, "@x@  饮水");
                g.interact();
                assert_eq!((g.campaign.meals, g.pride.stores), (0, 2));
                g.player.pos = target;
                assert!(g.drinking_water().is_none());
                assert_eq!(g.context().1, "@x@  进食");
                assert_eq!(g.objective_hint().1, "@x@ 进食，让身体撑住");
                g.interact();
                g.track_mainline(0.05);
                assert_eq!((g.campaign.meals, g.pride.stores), (1, 1));
                assert_eq!(g.campaign.steps & 2, 2);
            }
        }
    }

    #[test]
    fn distant_marked_river_save_guides_back_and_resumes_drinking() {
        let world = World::with_solids(vec![]);
        for far in [CAMP, WATER + V2::new(-26., -5.)] {
            let mut g = Game::new(1);
            g.chapter = 2;
            g.sync_story();
            g.campaign.steps = 1;
            g.campaign.sena_drink_clock = 1.;
            g.pride.pos = g
                .water_actor_site(crate::narrative::FieldRole::Sena)
                .unwrap();
            g.pride.speed = 0.;
            g.player.pos = far;
            g.player.invulnerable = 600.;
            g.wild.next_event = 600.;
            g.wild.raid_checked = true;
            let saved = SaveData {
                game: Some(g),
                ..Default::default()
            };
            let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert_eq!(g.objective_pos(), g.pride.pos);
            assert_eq!(g.objective_hint().1, "回到岸边的塞娜身边");
            g.track_mainline(1.);
            assert_eq!(g.campaign.sena_drink_clock, 1.);
            g.player.pos = g.objective_pos();
            assert_eq!(g.objective_hint().1, "等待塞娜饮水");
            for _ in 0..100 {
                g.update(0.05, Control::default(), &world);
                if g.chapter == 3 {
                    break;
                }
            }
            assert_eq!(g.chapter, 3);
        }
    }

    #[test]
    fn ridge_inspection_marker_matches_the_interaction_after_reload() {
        let mut g = Game::new(1);
        g.chapter = 13;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.sync_story();
        g.player.pos = crate::west_threat::WEST_THREAT;
        g.pride.companions[0].pos = g.player.pos;
        g.campaign.guide = g.player.pos;
        let saved = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut loaded = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(loaded.objective_pos(), HERD_TRACKS[0]);
        assert!(!loaded.story_interaction_ready());
        loaded.player.pos = loaded.objective_pos();
        assert!(loaded.story_interaction_ready());
        loaded.interact();
        assert!(loaded.campaign.flagged);
        assert_eq!(loaded.campaign.steps & 2, 2);
    }

    #[test]
    fn nara_leads_to_uninspected_tracks_and_the_saved_escort_finishes() {
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 13;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.sync_story();
        g.pride.companions[0].pos = crate::west_threat::WEST_THREAT;
        g.campaign.guide = g.pride.companions[0].pos;
        for _ in 0..6000 {
            let (from, to) = g.story_guide().unwrap();
            g.player.pos = from + (to - from).unit() * 2.;
            let before = from;
            g.track_story(0.05, &world);
            assert!(g.campaign.guide.dist(before) <= 7.5 * 0.05 + 0.01);
            assert_eq!(g.campaign.site, 0);
            if g.campaign.guide.dist(HERD_TRACKS[0]) < 3. {
                break;
            }
        }
        assert!(g.campaign.guide.dist(HERD_TRACKS[0]) < 3.);
        g.player.pos = g.objective_pos();
        g.interact();
        assert!(g.campaign.flagged);
        let saved = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        for _ in 0..6000 {
            let (from, to) = g.story_guide().unwrap();
            g.player.pos = from + (to - from).unit() * 2.;
            g.track_story(0.05, &world);
            if g.progress() == (1, 1) {
                break;
            }
        }
        assert_eq!(g.progress(), (1, 1));
        assert!(g.campaign.guide.dist(HERD_TRACKS[1]) < 7.);
    }

    #[test]
    fn escort_routes_never_revisit_passed_markers_after_loading() {
        let world = World::new();
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            for chapter in [7, 13] {
                let mut g = Game::new(1);
                g.chapter = chapter;
                g.campaign.pact = pact;
                g.campaign.instinct = Instinct::Restraint;
                g.campaign.nara_joined = chapter != 7;
                g.sync_story();
                g.campaign.flagged = true;
                let route = g.story_route();
                for i in 0..route.len() - 1 {
                    g.campaign.site = 0;
                    let pos = route[i] + (route[i + 1] - route[i]).unit() * 10.;
                    g.player.pos = pos;
                    g.pride.companions[0].pos = pos;
                    g.campaign.guide = pos;
                    let saved = SaveData {
                        game: Some(g.clone()),
                        ..Default::default()
                    };
                    let mut loaded = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                        .unwrap()
                        .game
                        .unwrap();
                    assert_eq!(
                        loaded.story_guide().unwrap().1,
                        route[i + 1],
                        "chapter {chapter}"
                    );
                    world.begin_navigation_frame();
                    loaded.track_story(0.05, &world);
                    assert!(loaded.campaign.site as usize > i);
                    let progress = loaded.campaign.site;
                    loaded.player.pos = route[0];
                    loaded.track_story(0.05, &world);
                    assert_eq!(loaded.campaign.site, progress);
                    g.pride.companions[0].pos = route[i] - (route[i + 1] - route[i]).unit() * 1.8;
                    g.campaign.guide = g.pride.companions[0].pos;
                    assert_eq!(
                        g.story_guide().unwrap().1,
                        route[i + 1],
                        "arrival tolerance must match the guide's stopping distance"
                    );
                }
            }
        }
    }

    #[test]
    fn returning_companions_follow_without_a_guide_or_hunting() {
        let world = World::new();
        for chapter in [22] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.campaign.pact = WaterPact::Shared;
            g.campaign.instinct = Instinct::Restraint;
            g.campaign.nara_joined = true;
            g.campaign.sisters_joined = true;
            g.pride.recruited = true;
            g.pride.stores = 0;
            g.sync_story();
            let route = g.story_route();
            let from = if chapter == 22 { BOSS } else { SPRING_BANK };
            let start = world.resolve_body(from, 0., crate::world::Body::LION.scaled(0.8));
            g.pride.companions[0].pos = start;
            g.campaign.guide = start;
            g.player.pos = start + (route[0] - start).unit() * 22.;
            g.player.stalking = true;
            g.animals = vec![crate::game::Animal::new(
                0,
                crate::game::Species::Gazelle,
                g.player.pos + V2::new(2., 0.),
                0.,
            )];
            assert!(g.story_guide().is_none());
            assert!(g.finding_own_way());
            assert!(!g.call_ambush());
            let before = start.dist(g.return_hunter_site(1));
            let mut closest = before;
            for _ in 0..180 {
                world.begin_navigation_frame();
                g.track_story(0.05, &world);
                g.update_pride(0.05, &world);
                closest = closest.min(g.pride.companions[0].pos.dist(g.return_hunter_site(1)));
            }
            assert!(
                closest < before - 8.,
                "{chapter}: closest {closest}, guide {:?}, player {:?}",
                g.campaign.guide,
                g.player.pos
            );
            assert!(g.hunt_plan.is_none());
            for hunter in 0..4 {
                assert!(g.mission_hunt(hunter));
            }
        }
    }

    #[test]
    fn final_reunion_requires_a_grounded_summit_and_survives_reload() {
        use crate::world::{CAMP_ASCENT_BASE, CAMP_ASCENT_CREST, CAMP_SUMMIT};
        let mut g = Game::new(1);
        g.chapter = 23;
        g.sync_story();
        g.campaign.site = 3;
        g.campaign.guide = CAMP;
        g.player.pos = CAMP_SUMMIT;
        assert_eq!(g.progress(), (1, 2), "the summit still requires a roar");
        g.player.pos = CAMP;
        assert!(!g.story_interact());
        assert_eq!(g.progress(), (1, 2));
        assert!(!g.story_interaction_ready());
        assert_eq!(g.objective().unwrap().0, CAMP_ASCENT_BASE);
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            g.campaign.instinct = instinct;
            assert_eq!(g.chapter_brief().0.1, "登上营地石块顶端");
        }
        checkpoint(&mut g, 23);
        assert!(g.campaign.flagged);
        assert_eq!(g.objective().unwrap().0, CAMP_ASCENT_BASE);
        g.player.pos = CAMP_ASCENT_BASE;
        assert_eq!(g.objective().unwrap().0, CAMP_ASCENT_CREST);
        g.player.pos = CAMP_ASCENT_CREST;
        assert_eq!(g.progress(), (1, 2), "upper slope is not the summit");
        assert_eq!(g.objective().unwrap().0, CAMP_SUMMIT);
        g.player.pos = CAMP_SUMMIT;
        g.player.jump = 0.1;
        assert_eq!(g.progress(), (1, 2));
        g.player.jump = 0.;
        g.player.ledge_jump = true;
        assert_eq!(g.progress(), (1, 2));
        g.player.ledge_jump = false;
        assert_eq!(g.progress(), (1, 2));
        g.mainline_roar();
        assert_eq!(g.progress(), (2, 2));
        let ending = STORY_SCENES.iter().find(|s| s.chapter == 23).unwrap();
        assert!(!g.story_unlocked(ending));
        g.wild.next_event = 600.;
        g.wild.raid_checked = true;
        g.update(0.05, Control::default(), &World::new());
        assert_eq!(g.chapter, 24);
        assert!(g.story_due(ending));
        checkpoint(&mut g, 24);
    }
    #[test]
    fn sena_eats_after_the_player_walks_around_her() {
        let world = World::new();
        let mut eligible = 0;
        for seed in 1..=500u32 {
            let mut g = Game::new(1);
            g.chapter = 3;
            g.update(0.05, Control::default(), &world);
            g.animals.retain(|a| a.id == SENA_MEAL_ID);
            g.player.pos = SENA_MEAL_SITE + V2::new(0., -5.);
            g.pride.pos = WATER + V2::new(-6., -8.);
            for _ in 0..300 {
                g.update(0.05, Control::default(), &world);
            }
            let mut rng = seed;
            let mut movement = V2::default();
            for frame in 0..200 {
                if frame % 15 == 0 {
                    rng = rng.wrapping_mul(1664525).wrapping_add(1013904223);
                    movement = V2::from_angle(rng as f32 / u32::MAX as f32 * std::f32::consts::TAU);
                    if g.player.pos.dist(SENA_MEAL_SITE) > 4. {
                        movement = (SENA_MEAL_SITE - g.player.pos).unit();
                    }
                }
                g.update(
                    0.05,
                    Control {
                        movement,
                        ..Default::default()
                    },
                    &world,
                );
            }
            if !g.story_interaction_ready() {
                continue;
            }
            eligible += 1;
            g.interact();
            let stores = g.pride.stores;
            let mut ate = false;
            for frame in 0..200 {
                let before = g.pride.pos;
                let player_before = g.player.pos;
                g.update(0.05, Control::default(), &world);
                assert!(
                    before.dist(g.pride.pos) <= 0.5,
                    "discontinuous motion: {seed}/{frame}: {}",
                    before.dist(g.pride.pos)
                );
                assert!(
                    player_before.dist(g.player.pos) <= 0.5,
                    "player motion: {seed}/{frame}"
                );
                ate |= g.sena_meal_pose().is_some_and(|(weight, _)| weight > 0.9);
                assert_eq!(g.pride.stores, stores);
                if frame == 20 {
                    g = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
                }
                if g.sena_meal_elapsed().is_none() {
                    break;
                }
            }
            assert!(ate, "Sena never ate after walking route {seed}");
            assert!(g.sena_meal_elapsed().is_none(), "staging stuck: {seed}");
        }
        assert!(
            eligible >= 257,
            "only {eligible} of 500 walking routes reached the meal"
        );
    }

    #[test]
    fn sena_eats_before_the_player_can_collect_and_resumes_after_loading() {
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 3;
        g.sync_story();
        g.player.pos = SENA_MEAL_SITE + V2::new(2.4, -0.4);
        g.pride.pos = LOOKOUT;
        let hunts = g.stats.hunts;
        g.update(0.05, Control::default(), &world);
        assert_eq!(g.sena_meal_pos(), SENA_MEAL_SITE);
        assert_eq!(g.campaign.mainline_hold, 0.);
        assert!(
            !g.animals
                .iter()
                .find(|a| a.id == SENA_MEAL_ID)
                .unwrap()
                .alive()
        );
        let start = g.player.pos;
        assert!(
            g.mainline_scene_caption()
                .unwrap()
                .1
                .1
                .contains("发现了腐肉")
        );
        g.interact();
        assert!(g.sena_meal_elapsed().is_some());
        let stores = g.pride.stores;
        for _ in 0..20 {
            g.interact();
            g.update(0.05, Control::default(), &world);
        }
        assert!(g.player.pos.dist(start) > 0.4);
        assert_eq!(g.pride.stores, stores);
        let data = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = SaveData::decode(&serde_json::to_vec(&data).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert!(g.sena_meal_elapsed().is_some());
        let mut ate = false;
        for _ in 0..60 {
            g.update(0.05, Control::default(), &world);
            ate |= g.sena_meal_pose().is_some_and(|(weight, _)| weight > 0.9);
            if g.sena_meal_elapsed().is_none() {
                break;
            }
        }
        assert!(ate, "Sena must reach the carcass and eat");
        assert_eq!(g.pride.stores, stores);
        g.player.pos = SENA_MEAL_SITE;
        assert_eq!(g.context(), SENA_LEFTOVERS);
        g.interact();
        assert_eq!(g.pride.stores, stores + 1);
        assert_eq!(g.stats.hunts, hunts);
        assert_eq!(g.campaign.steps & 4, 4);
    }
    #[test]
    fn required_catches_recover_after_the_target_is_missing_on_reload() {
        for (chapter, id) in [
            (3, 104),
            (4, 103),
            (11, crate::campaign::HERD_ID),
            (18, 103),
        ] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            if matches!(chapter, 4 | 18) {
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
            (18, 103, 8),
        ] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            if chapter == 11 {
                assert!(g.choose_story_route(11, 0));
                for member in 0..4 {
                    if g.hunter_available(member) {
                        assert!(g.assign_duty(member, crate::pride::Duty::Forage));
                    }
                }
            }
            g.campaign.steps = if matches!(chapter, 4 | 18) { 7 } else { 0 };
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
                g.context().1.starts_with("@x@"),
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
    fn collecting_an_early_zebra_kill_finishes_without_a_second_zebra() {
        for chapter in [4, 18] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            g.campaign.steps = 1;
            let i = g.animals.iter().position(|a| a.id == AMBUSH_ID).unwrap();
            g.player.pos = g.animals[i].pos;
            g.hurt_animal(i, 1000.);
            g.interact();
            assert_eq!(g.campaign.steps & 15, 15);
            g.update(1. / 60., Control::default(), &World::with_solids(vec![]));
            assert_eq!(g.chapter, chapter + 1);
            assert!(!g.animals.iter().any(|a| a.id == AMBUSH_ID && a.alive()));
        }
    }
    #[test]
    fn an_uncollected_hunt_survives_a_slow_return_and_reload() {
        for chapter in [4, 18] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.sync_story();
            g.campaign.steps = 7;
            let i = g.animals.iter().position(|a| a.id == AMBUSH_ID).unwrap();
            g.player.pos = g.animals[i].pos;
            let pos = g.animals[i].pos;
            g.hurt_animal(i, 1000.);
            g.player.pos = CAMP;
            let world = World::with_solids(vec![]);
            for _ in 0..1500 {
                g.update_animals(0.1, &world);
            }
            checkpoint(&mut g, chapter);
            let catch = g.animals.iter().find(|a| a.id == AMBUSH_ID).unwrap();
            assert!(!catch.alive());
            assert!(catch.corpse > 0. && catch.food > 0);
            assert_eq!(catch.pos, pos);
            g.player.pos = pos;
            g.interact();
            assert_eq!(g.campaign.steps & 15, 15);
        }
    }
    #[test]
    fn collected_hunt_saves_finish_and_other_prey_cannot_complete_them() {
        for chapter in [4, 18] {
            for steps in [9, 11, 13] {
                let mut g = Game::new(1);
                g.chapter = chapter;
                g.sync_story();
                g.campaign.steps = steps;
                g.animals.retain(|a| a.id != AMBUSH_ID);
                checkpoint(&mut g, chapter);
                assert_eq!(g.campaign.steps & 15, 15);
                assert!(!g.animals.iter().any(|a| a.id == AMBUSH_ID));
                g.update(0.01, Control::default(), &World::with_solids(vec![]));
                assert_eq!(g.chapter, chapter + 1);
            }
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.sync_story();
            g.campaign.steps = 1;
            g.mainline_collect(AMBUSH_ID, 0);
            g.mainline_collect(2, 1);
            assert_eq!(g.campaign.steps, 1);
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
            g.campaign.pact = if chapter >= 18 {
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
    fn a_collected_early_hunt_finishes_after_reload_without_adding_more_food() {
        let world = World::with_solids(vec![]);
        for chapter in [4, 18] {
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
            g.update(1. / 60., Control::default(), &world);
            assert_eq!(g.chapter, chapter + 1);
            checkpoint(&mut g, chapter + 1);
            assert_eq!(g.food_today().hunted, hunted);
            assert_eq!(g.food_today().closing(), g.pride.stores);
            assert!(g.pride.stores <= stock);
        }
    }
    #[test]
    fn south_slope_finishes_at_the_stone_after_marking_and_inspection() {
        let world = World::with_solids(vec![]);
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            let mut g = Game::new(1);
            g.chapter = 9;
            g.sync_story();
            g.campaign.instinct = instinct;
            g.campaign.food_missions_done = 7;
            g.wild.next_event = 600.;
            g.wild.raid_checked = true;
            g.player.pos = WEST_BOUNDARY;
            assert!(!g.story_interact(), "inspection alone cannot finish");
            act(&mut g, &world, WEST_BOUNDARY, false, true);
            assert_eq!(g.chapter, 9);
            assert_eq!(g.progress(), (0, 1));
            assert_eq!(g.objective_pos(), WEST_BOUNDARY);
            checkpoint(&mut g, 9);
            act(&mut g, &world, WEST_BOUNDARY, true, false);
            assert_eq!(g.chapter, 10);
            assert!(g.player.pos.dist(WEST_BOUNDARY) < 1.);
            assert!(g.story_due(&STORY_SCENES[5]));
            checkpoint(&mut g, 10);
        }
    }
    #[test]
    fn inspecting_the_ridge_tracks_hands_over_to_the_escort() {
        let world = World::with_solids(vec![]);
        for chapter in [12usize, 13] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.pride.recruited = true;
            g.campaign.nara_joined = true;
            g.sync_story();
            let site = if chapter == 12 {
                crate::west_threat::WEST_THREAT
            } else {
                HERD_TRACKS[0]
            };
            g.player.pos = site;
            assert!(g.story_interaction_ready(), "chapter {}", chapter + 1);
            act(&mut g, &world, site, true, false);
            assert_eq!(g.campaign.steps & 2, 2, "chapter {}", chapter + 1);
            assert!(
                !g.story_interaction_ready(),
                "chapter {} keeps offering the inspect prompt",
                chapter + 1
            );
        }
    }
    #[test]
    fn saved_south_slope_inspection_completes_without_a_departure_step() {
        for steps in [3, 7] {
            let mut g = Game::new(1);
            g.chapter = 9;
            g.sync_story();
            g.campaign.steps = steps;
            g.campaign.food_missions_done = 7;
            g.player.pos = WEST_BOUNDARY;
            g.wild.next_event = 600.;
            g.wild.raid_checked = true;
            checkpoint(&mut g, 9);
            g.update(0.05, Control::default(), &World::with_solids(vec![]));
            assert_eq!(g.chapter, 10);
            assert!(g.player.pos.dist(WEST_BOUNDARY) < 1.);
            assert!(g.story_due(&STORY_SCENES[5]));
        }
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
    fn both_routes_mark_the_correct_border_without_a_guide_after_reload() {
        let world = World::with_solids(Vec::new());
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            let mut g = Game::new(1);
            g.chapter = 17;
            g.campaign.pact = pact;
            g.campaign.nara_joined = true;
            g.campaign.sisters_joined = true;
            g.pride.recruited = true;
            g.sync_story();
            g.campaign.guide = CAMP;
            g.pride.companions[0].pos = CAMP;
            let site = g.border_claim_site().unwrap();
            assert!(site.dist(g.campaign.guide) > 50.);
            assert!(g.story_guide().is_none());
            assert!(g.field_actors().iter().all(|actor| !matches!(
                actor.role,
                crate::narrative::FieldRole::Sena
                    | crate::narrative::FieldRole::Nara
                    | crate::narrative::FieldRole::Imani
                    | crate::narrative::FieldRole::Kora
            )));
            let blocked = if pact == WaterPact::Shared {
                STONES[2]
            } else {
                site
            };
            act(&mut g, &world, blocked, false, true);
            assert!(!g.territories[2], "wrong or contested site must not claim");
            if pact == WaterPact::Separate {
                defeat(&mut g, &THORN_GUARDS);
            }
            checkpoint(&mut g, 17);
            assert_eq!(g.objective_pos(), site);
            act(&mut g, &world, site, false, true);
            assert!(g.territories[2]);
            assert_eq!(g.wild.secured[0], pact == WaterPact::Separate);
            checkpoint(&mut g, 18);
            assert!(g.territories[2] && g.campaign.nara_joined);
        }
    }
    #[test]
    fn separate_route_keeps_three_guards_and_rewards_only_the_full_victory() {
        use crate::{save::SaveData, wild::DenState};
        let mut g = Game::new(1);
        g.chapter = 17;
        g.campaign.pact = WaterPact::Separate;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.pride.stores = 0;
        g.sync_story();
        assert_eq!(
            g.animals
                .iter()
                .filter(|a| THORN_GUARDS.contains(&a.id) && a.active())
                .count(),
            3
        );
        assert_eq!(g.den_state(0), Some(DenState::Guarded(3)));
        assert_eq!(g.progress(), (0, 4));
        for (i, id) in THORN_GUARDS.into_iter().enumerate() {
            defeat(&mut g, &[id]);
            assert_eq!(g.pride.stores, if i == 2 { 8 } else { 0 });
            g.animals.retain(|a| a.id != id);
            let save = SaveData {
                game: Some(g),
                ..Default::default()
            };
            g = SaveData::decode(&serde_json::to_vec(&save).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert!(!g.animals.iter().any(|a| a.id == id));
            assert_eq!(
                g.animals
                    .iter()
                    .filter(|a| THORN_GUARDS.contains(&a.id) && a.active())
                    .count(),
                2 - i
            );
            assert_eq!(g.pride.stores, if i == 2 { 8 } else { 0 });
        }
        assert_eq!(g.progress(), (3, 4));
        assert_eq!(g.den_state(0), Some(DenState::Clear));
        g.mainline_guard_victory();
        assert_eq!(g.pride.stores, 8);
    }
    #[test]
    fn roaring_the_three_wounded_guards_away_settles_victory_during_play() {
        let mut g = Game::new(1);
        g.chapter = 17;
        g.campaign.pact = WaterPact::Separate;
        g.sync_story();
        g.player.pos = STONES[2];
        g.pride.stores = 0;
        for (i, a) in g
            .animals
            .iter_mut()
            .filter(|a| THORN_GUARDS.contains(&a.id))
            .enumerate()
        {
            a.pos = STONES[2] + V2::new(i as f32 * 2. - 2., 4.);
            a.health = 1.;
            a.arrival = None;
        }
        g.scatter_wounded_predators_in(&World::with_solids(vec![]));
        g.track_mainline(0.016);
        assert_eq!(g.pride.stores, 8);
        assert_ne!(g.campaign.steps & 256, 0);
    }
    #[test]
    fn saved_single_guard_preserves_wounds_and_settled_victories() {
        use crate::save::SaveData;
        for settled in [false, true] {
            let mut g = Game::new(1);
            g.chapter = 17;
            g.story.chapter = 17;
            g.player.pos = STONES[2];
            g.campaign.pact = WaterPact::Separate;
            g.campaign.steps = if settled { 768 } else { 0 };
            let mut guard = Animal::new(120, Species::Nomad, STONES[2] + V2::new(5., 3.), 0.);
            guard.health = 61.;
            let pos = guard.pos;
            g.animals = if settled { vec![] } else { vec![guard] };
            let save = SaveData {
                game: Some(g),
                ..Default::default()
            };
            let g = SaveData::decode(&serde_json::to_vec(&save).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert_eq!(
                g.animals
                    .iter()
                    .filter(|a| THORN_GUARDS.contains(&a.id))
                    .count(),
                if settled { 0 } else { 3 }
            );
            if !settled {
                let guard = g.animals.iter().find(|a| a.id == 120).unwrap();
                assert_eq!(guard.health, 61.);
                assert_eq!(guard.pos, pos);
                assert!(
                    g.animals
                        .iter()
                        .filter(|a| matches!(a.id, 121 | 122))
                        .all(|a| a.arrival.is_some())
                );
            }
            assert_eq!(g.pride.stores, 0);
        }
    }
    #[test]
    fn spring_observation_brief_does_not_name_the_approaching_king() {
        let mut g = Game::new(1);
        g.chapter = 19;
        g.campaign.steps = 0;
        g.player.pos = SPRING_WATCH;
        for zh in [false, true] {
            let (title, brief) = g.chapter_brief();
            for text in [title.get(zh), brief.get(zh), g.objective_hint().get(zh)] {
                assert!(!text.contains("Ridge King") && !text.contains("赤岩之王"));
            }
        }
    }
    #[test]
    fn guard_victory_adds_eight_food_once_and_alliance_adds_none() {
        for stores in [0, 5, 20, 41, 42, 43, 44, 45, 46, 47, 48] {
            for pact in [WaterPact::Shared, WaterPact::Separate] {
                let mut g = Game::new(1);
                g.chapter = 17;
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
                    defeat(&mut g, &THORN_GUARDS);
                } else {
                    g.campaign.guide = SPRING + V2::new(-8., 4.);
                    g.player.pos = g.campaign.guide;
                    g.mainline_roar();
                    assert_ne!(g.campaign.steps & 4, 0);
                }
                let reward = if pact == WaterPact::Separate {
                    (g.food_capacity() - stores).min(8)
                } else {
                    0
                };
                assert_eq!(g.pride.stores, stores + reward);
                assert_eq!(g.food_today().hunted, hunted + reward);
                if pact == WaterPact::Separate {
                    let notice = g.notices.last().unwrap().text;
                    assert!(notice.0.contains(&format!("{reward} portion")));
                    assert!(notice.1.contains(&format!("入库{reward}份")));
                }
                g.sync_story();
                checkpoint(&mut g, 17);
                g.sync_story();
                g.mainline_guard_victory();
                assert_eq!(g.pride.stores, stores + reward);
                assert_eq!(g.food_today().hunted, hunted + reward);
                if pact == WaterPact::Separate {
                    g.animals.retain(|a| !THORN_GUARDS.contains(&a.id));
                    g.sync_story();
                    assert_eq!(g.pride.stores, stores + reward);
                    g.player.pos = STONES[2];
                    g.campaign.guide = STONES[2];
                    g.mainline_roar();
                    assert!(g.wild.secured[0]);
                    checkpoint(&mut g, 17);
                    assert!(g.wild.secured[0]);
                }
            }
        }
    }
    #[test]
    fn defeated_slope_guard_stays_defeated_after_corpse_expiry_and_reload() {
        let mut g = Game::new(1);
        g.chapter = 17;
        g.sync_story();
        g.campaign.pact = WaterPact::Separate;
        g.sync_story();
        defeat(&mut g, &THORN_GUARDS);
        g.animals.retain(|a| !THORN_GUARDS.contains(&a.id));
        checkpoint(&mut g, 17);
        assert!(g.mainline_enemies_clear(&[120]));
        assert_ne!(g.campaign.steps & 256, 0);
    }
    #[test]
    fn completed_catches_are_not_recreated_after_reload() {
        for (chapter, id, steps) in [(3, 104, 4), (4, 103, 15), (11, 118, 1), (18, 103, 15)] {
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
    fn final_raid_finishes_without_eating_and_posts_the_theft() {
        let mut g = Game::new(1);
        g.chapter = 19;
        g.sync_story();
        g.campaign.steps = 1;
        g.campaign.raid_started = true;
        g.campaign.raid_done = true;
        g.pride.stores = 0;
        g.player.pos = CAMP;
        let target = g.objective().unwrap();
        assert_eq!(target.0, CAMP);
        assert!(target.1.1.contains("偷走"));
        assert_eq!(g.progress(), (1, 1));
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
        assert!(
            !g.animals[i].alive(),
            "guard health {}",
            g.animals[i].health
        );
        assert_eq!(
            g.campaign.steps, 5,
            "damage is recorded before corpse expiry"
        );
        g.animals[i].corpse = 0.;
        g.sync_story();
        assert_eq!(g.campaign.steps, 7, "completed guard state after sync");
        g.update(0.01, Control::default(), &world);
        checkpoint(&mut g, 2);
        assert!(g.player.pos.dist(WATER + V2::new(-18., 8.)) < 12.);
        assert_eq!(g.objective_pos(), WATER + V2::new(-9., 0.));
        assert!(g.objective_hint().1.contains("@y@"));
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
        assert_eq!(g.progress(), (1, 3));
        assert!(
            g.objective().is_none(),
            "the lesson happens where you stand"
        );
        assert_eq!(g.context().1, "原地侧推摇杆 + @b@，完成闪避");
        g.update(
            1. / 60.,
            Control {
                movement: V2::new(0., -1.),
                dodge: true,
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
        assert!(g.objective_hint().1.starts_with("@a@"));
        g.campaign.steps = 7;
        g.animals.retain(|a| a.id != 105);
        assert!(!g.animals.iter().any(|a| a.id == 105));
        assert_eq!(g.objective_pos(), WATER + V2::new(-9., 0.));
        g.update(0.01, Control::default(), &World::with_solids(vec![]));
        checkpoint(&mut g, 2);
    }
    #[test]
    fn chapter_two_hands_off_to_river_marking_without_leaving_the_fight() {
        let world = World::with_solids(vec![]);
        let site = WATER + V2::new(-18., 8.);
        let mut g = Game::new(1);
        g.chapter = 1;
        g.sync_story();
        g.player.pos = site;
        g.campaign.steps = 3;
        let i = g.animals.iter().position(|a| a.id == 105).unwrap();
        g.hurt_animal(i, 1.);
        assert!(g.animals[i].alive());
        g.update(0.01, Control::default(), &world);
        checkpoint(&mut g, 2);
        assert!(g.player.pos.dist(site) < 1.);
        assert_eq!(g.objective_pos(), WATER + V2::new(-9., 0.));
        assert!(
            g.animals
                .iter()
                .find(|a| a.id == 105)
                .is_none_or(|a| a.departure.is_some())
        );
        act(&mut g, &world, WATER + V2::new(-9., 0.), false, true);
        assert_eq!(g.chapter, 2, "marking must leave time for Sena to drink");
        g.player.invulnerable = 600.;
        g.wild.next_event = 600.;
        for _ in 0..600 {
            g.update(0.05, Control::default(), &world);
            if g.chapter == 3 {
                break;
            }
        }
        assert_eq!(g.chapter, 3);
        assert!(g.territories[0]);
        assert!(g.player.pos.dist(WATER) < 12.);
        checkpoint(&mut g, 3);
    }
    #[test]
    fn marked_riverbank_save_finishes_without_retreating() {
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 2;
        g.sync_story();
        g.campaign.steps = 1;
        g.player.pos = WATER + V2::new(-9., 0.);
        g.territories[0] = true;
        checkpoint(&mut g, 2);
        let position = g.player.pos;
        g.update(0.01, Control::default(), &world);
        assert_eq!(g.chapter, 2);
        assert_eq!(g.campaign.sena_drink_clock, 0.);
        g.pride.pos = g
            .water_actor_site(crate::narrative::FieldRole::Sena)
            .unwrap();
        g.pride.speed = 0.;
        g.update(1., Control::default(), &world);
        assert_eq!(g.chapter, 2);
        assert!(g.campaign.sena_drink_clock > 0.);
        checkpoint(&mut g, 2);
        for _ in 0..61 {
            g.update(0.05, Control::default(), &world);
        }
        assert_eq!(g.chapter, 3);
        assert!(g.player.pos.dist(position) < 0.1);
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
    #[test]
    fn shallows_reunion_is_nonlethal_and_precedes_reserves_and_inspection() {
        use crate::campaign::REUNION_SISTERS;
        let world = World::with_solids(vec![]);
        let mut g = Game::new(1);
        g.chapter = 10;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.sync_story();
        g.player.pos = DRY_POOL_BANK;
        g.pride.pos = DRY_POOL_BANK + V2::new(-3., 1.);
        g.pride.companions[0].pos = DRY_POOL_BANK + V2::new(3., 1.);
        assert!(!g.story_interaction_ready());
        for a in &mut g.animals {
            if let Some(i) = REUNION_SISTERS.iter().position(|&id| a.id == id) {
                a.pos = DRY_POOL_BANK + V2::new(if i == 0 { -3. } else { 3. }, 4.);
                a.arrival = None;
                a.alert = 5.;
            }
        }
        g.update_pride(0.01, &world);
        assert_eq!(g.pride.cooldown, 0.);
        assert_eq!(g.pride.companions[0].cooldown, 0.);
        assert_eq!(g.members(), 3);
        for id in REUNION_SISTERS {
            let a = g.animals.iter().find(|a| a.id == id).unwrap();
            assert!(a.health == a.max_health && a.active());
        }
        let hunts = g.stats.hunts;
        let sister = g
            .animals
            .iter()
            .position(|a| a.id == REUNION_SISTERS[0])
            .unwrap();
        g.hurt_animal(sister, 1000.);
        assert!(g.animals.iter().all(|a| !REUNION_SISTERS.contains(&a.id)));
        assert_eq!(g.stats.hunts, hunts);
        assert!(g.campaign.mainline_hold > 0.);
        act(&mut g, &world, DRY_POOL_BANK, false, false);
        checkpoint(&mut g, 10);
        assert_eq!(g.members(), 5);
        g.pride.stores = 20;
        act(&mut g, &world, DRY_POOL_BANK, false, false);
        act(&mut g, &world, DRY_POOL_BANK, true, false);
        checkpoint(&mut g, 11);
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
        if expected == 3 && g.chapter == 2 && g.campaign.steps & 1 != 0 {
            let world = World::with_solids(vec![]);
            for _ in 0..600 {
                g.update(0.05, Control::default(), &world);
                if g.chapter == expected {
                    break;
                }
            }
        }
        if g.campaign.instinct_performance > 0. || g.campaign.mainline_hold > 0. {
            let world = World::with_solids(vec![]);
            for _ in 0..180 {
                if g.campaign.instinct_performance == 0. && g.campaign.mainline_hold == 0. {
                    break;
                }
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
            if chapter == 22 {
                for member in crate::final_return::RETURN_ORDER {
                    let pos = g.return_hunter_site(member);
                    g.player.pos = pos;
                    if member == 0 {
                        g.pride.pos = pos;
                    } else {
                        g.pride.companions[member - 1].pos = pos;
                    }
                    g.interact();
                    assert_eq!(g.campaign.return_speaker, Some(member as u8));
                    g.tick_return_talk(5.);
                }
                act(g, world, crate::campaign::CAMP_APPROACH, false, false);
                return;
            }
            for &point in g.story_route() {
                act(g, world, point, false, false);
            }
            if chapter == 23 {
                act(g, world, CAMP, true, false);
                assert_eq!(g.progress(), (1, 2));
                act(g, world, crate::world::CAMP_SUMMIT, false, true);
                for _ in 0..30 {
                    g.update(0.05, Control::default(), world);
                }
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
                assert_eq!(g.progress(), (1, 2));
                act(g, world, crate::world::CAMP_SUMMIT, false, true);
                for _ in 0..30 {
                    g.update(0.05, Control::default(), world);
                }
                return;
            }
            let Some((from, to)) = g.story_guide() else {
                return;
            };
            g.player.pos = from + (to - from).unit() * 2.;
            g.update(0.05, Control::default(), world);
        }
        panic!("guide stalled {:?}", g.story_guide());
    }
    #[test]
    fn drought_pride_walks_to_water_and_only_an_existing_cub_joins() {
        let world = World::new();
        for cub in [false, true] {
            let mut g = Game::new(1);
            g.chapter = 15;
            g.pride.recruited = true;
            g.pride.cub = cub;
            g.pride.command = crate::pride::Duty::Idle;
            g.pride.home_duties = [
                crate::pride::Duty::Forage,
                crate::pride::Duty::Guard,
                crate::pride::Duty::Idle,
            ];
            g.pride.stores = 0;
            g.campaign.nara_joined = true;
            g.campaign.sisters_joined = true;
            g.campaign.instinct = Instinct::Restraint;
            let roles = [
                crate::narrative::FieldRole::Sena,
                crate::narrative::FieldRole::Nara,
                crate::narrative::FieldRole::Imani,
                crate::narrative::FieldRole::Kora,
            ];
            let sites = roles.map(|role| g.water_actor_site(role).unwrap());
            g.pride.pos = sites[0] + V2::new(0., 10.);
            for (c, site) in g.pride.companions.iter_mut().zip(&sites[1..]) {
                c.pos = *site + V2::new(0., 10.);
            }
            g.narrative.actors[0].pos = g.pride.companions[0].pos + V2::new(1.4, -1.);
            let before = g.pride.companions.clone().map(|c| c.pos);
            g.sync_story();
            assert_eq!(g.pride.companions.clone().map(|c| c.pos), before);
            assert_eq!(
                g.field_actors()
                    .iter()
                    .filter(|a| a.role == crate::narrative::FieldRole::Cub)
                    .count(),
                usize::from(cub)
            );
            defeat(&mut g, &[140, 141]);
            g.player.pos = g.spring_drink_site();
            g.interact();
            assert_eq!(g.campaign.steps & 2, 2);
            g.track_mainline(3.);
            assert_eq!(g.campaign.steps & 4, 0, "wait for the walking companions");
            for _ in 0..1200 {
                let old = g.pride.companions.clone().map(|c| c.pos);
                g.update_pride(1. / 30., &world);
                g.move_field_actors(1. / 30., &world);
                for (c, p) in g.pride.companions.iter().zip(old) {
                    assert!(c.pos.dist(p) <= 4.2 / 30. + 0.02, "continuous walking");
                }
                g.track_mainline(1. / 30.);
                if g.campaign.steps & 4 != 0 {
                    break;
                }
            }
            assert_eq!(
                g.campaign.steps & 4,
                4,
                "all adults and any existing cub finish drinking"
            );
            checkpoint(&mut g, 15);
            g.player.pos = SPRING_BANK + V2::new(0., 18.);
            assert_eq!(g.progress(), (1, 1));
        }
    }
    #[test]
    fn drought_reorders_saved_chapters_without_repeating_steps_or_water_rewards() {
        for (old, current) in [(15, 16), (16, 17), (17, 18), (18, 19), (20, 20)] {
            let mut g = Game::new(1);
            g.chapter = old;
            g.story.chapter = old;
            g.campaign.screenplay = 1;
            g.campaign.steps = 768;
            g.campaign.pact = WaterPact::Separate;
            g.campaign.scenes_seen = (1 << 8) | (1 << 9);
            g.narrative.learned = 1 << old;
            g.narrative.spoken_chapter = old;
            g.narrative.spoken = 7;
            g.pride.stores = 13;
            let pos = g.player.pos;
            g.migrate_drought();
            assert_eq!((g.chapter, g.story.chapter), (current, current));
            assert_eq!(g.campaign.steps, 768);
            assert_eq!(g.campaign.scenes_seen, (1 << 9) | (1 << 10));
            assert_eq!(g.narrative.learned, 1 << current);
            assert_eq!(g.narrative.spoken, 7);
            assert_eq!(g.pride.stores, 13);
            assert_eq!(g.player.pos, pos);
            g.migrate_drought();
            assert_eq!(g.chapter, current);
        }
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
                    g.player.invulnerable = 600.;
                    // The opening tutorial meal must heal a real gap now that
                    // eating stops at full health.
                    g.player.health = g.player.max_health() - crate::game::MEAL_HEALTH;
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
                            dodge: true,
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
                    act(&mut g, &world, LOOKOUT, false, false);
                    for _ in 0..300 {
                        if g.pride.pos.dist(LOOKOUT) < 3. {
                            break;
                        }
                        g.update(0.05, Control::default(), &world);
                    }
                    act(&mut g, &world, LOOKOUT, true, false);
                    for _ in 0..60 {
                        g.update(0.05, Control::default(), &world);
                    }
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
                    assert_eq!(g.members(), 2);
                    assert!(!g.assign_duty(1, Duty::Forage));
                    g.player.pos = NARA_SHADE;
                    g.player.stalking = true;
                    g.track_mainline(0.);
                    act(&mut g, &world, NARA_SHADE, false, true);
                    act(&mut g, &world, NARA_SHADE, true, false);
                    checkpoint(&mut g, 9);
                    assert_eq!(g.members(), 3);
                    assert_eq!(g.duty(1), Duty::Hunt);
                    supply_pride(&mut g, &world);
                    act(&mut g, &world, WEST_BOUNDARY, false, true);
                    act(&mut g, &world, WEST_BOUNDARY, true, false);
                    checkpoint(&mut g, 10);
                    g.update(0.01, Control::default(), &world);
                    let sister = g
                        .animals
                        .iter()
                        .position(|a| a.id == crate::campaign::REUNION_SISTERS[0])
                        .unwrap();
                    g.player.pos = DRY_POOL_BANK;
                    g.hurt_animal(sister, 1000.);
                    checkpoint(&mut g, 10);
                    g.pride.stores = 20;
                    act(&mut g, &world, DRY_POOL_BANK, false, false);
                    act(&mut g, &world, DRY_POOL_BANK, true, false);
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
                    assert_eq!(g.chapter, 11);
                    act(&mut g, &world, STONES[1], false, true);
                    checkpoint(&mut g, 12);
                    act(&mut g, &world, crate::west_threat::WEST_THREAT, true, false);
                    act(&mut g, &world, crate::west_threat::WEST_THREAT, false, true);
                    checkpoint(&mut g, 13);
                    act(&mut g, &world, HERD_TRACKS[0], true, false);
                    follow(&mut g, &world);
                    checkpoint(&mut g, 14);
                    defeat(&mut g, &FORD_GUARDS);
                    act(&mut g, &world, PAINTED_STONES, false, false);
                    checkpoint(&mut g, 15);
                    assert_eq!(g.members(), 5);
                    defeat(&mut g, &[140, 141]);
                    g.player.pos = SPRING_BANK;
                    let roles = [
                        crate::narrative::FieldRole::Sena,
                        crate::narrative::FieldRole::Nara,
                        crate::narrative::FieldRole::Imani,
                        crate::narrative::FieldRole::Kora,
                    ];
                    let drink_site = g.spring_drink_site();
                    g.player.pos = drink_site;
                    let sites = roles.map(|role| g.water_actor_site(role).unwrap());
                    g.pride.pos = sites[0];
                    for (c, site) in g.pride.companions.iter_mut().zip(&sites[1..]) {
                        c.pos = *site;
                    }
                    g.narrative.actors[0].pos = sites[1] + V2::new(1.4, -1.);
                    act(&mut g, &world, drink_site, true, false);
                    g.track_mainline(3.1);
                    act(&mut g, &world, drink_site, false, false);
                    checkpoint(&mut g, 16);
                    supply_pride(&mut g, &world);
                    assert_eq!(g.members(), 5);
                    act(&mut g, &world, SIDE_SPRING, false, false);
                    for _ in 0..4800 {
                        g.update_animals(1. / 30., &world);
                        g.track_mainline(1. / 30.);
                        if g.campaign.steps & 4 != 0 {
                            break;
                        }
                    }
                    assert_ne!(g.campaign.steps & 4, 0, "the herd must drink");
                    defeat(&mut g, &crate::drinking::SPRING_GAZELLES);
                    g.mainline_collect(96, 1);
                    act(&mut g, &world, SIDE_SPRING, false, false);
                    checkpoint(&mut g, 17);
                    assert!(g.choose_story_route(17, usize::from(pact == WaterPact::Separate)));
                    assert_eq!(g.chapter, 17, "selecting a route cannot finish it");
                    g.update(0.01, Control::default(), &world);
                    if pact == WaterPact::Separate {
                        defeat(&mut g, &THORN_GUARDS);
                    }
                    let gifts = g.food_today().gifts;
                    let border = g.border_claim_site().unwrap();
                    act(&mut g, &world, border, false, true);
                    checkpoint(&mut g, 18);
                    assert_eq!(g.food_today().gifts, gifts);
                    assert!(g.assign_duty(1, Duty::Forage));
                    for _ in 0..3600 {
                        if g.ambush_zebra()
                            .is_some_and(|(_, a)| a.active() && a.arrival.is_none())
                        {
                            break;
                        }
                        g.update(1. / 60., Control::default(), &world);
                    }
                    assert!(
                        g.ambush_zebra()
                            .is_some_and(|(_, a)| a.active() && a.arrival.is_none())
                    );
                    let zebra = g.animals.iter().find(|a| a.id == AMBUSH_ID).unwrap().pos;
                    g.player.pos = zebra + V2::new(0., -6.);
                    g.player.stalking = true;
                    g.track_mainline(0.);
                    let p = g.player.pos;
                    act(&mut g, &world, p, false, true);
                    defeat(&mut g, &[AMBUSH_ID]);
                    act(&mut g, &world, zebra, true, false);
                    checkpoint(&mut g, 19);
                    supply_pride(&mut g, &world);
                    g.player.pos = SPRING_BANK;
                    for _ in 0..1000 {
                        g.update(0.05, Control::default(), &world);
                        if g.campaign.spring_standoff_clock >= SPRING_ROAR_BEAT {
                            break;
                        }
                    }
                    act(&mut g, &world, SPRING_BANK, false, true);
                    g.track_mainline(SPRING_ROAR_BEAT);
                    let scene = STORY_SCENES.iter().find(|s| s.chapter == 19).unwrap();
                    assert!(g.story_due(scene));
                    g.finish_story_scene(scene);
                    assert_ne!(g.campaign.steps & 1, 0);
                    act(&mut g, &world, CAMP, false, false);
                    defeat(&mut g, &[150, 151]);
                    act(&mut g, &world, CAMP, false, false);
                    g.player.hunger = 50.;
                    g.player.health = g.player.max_health() - 12.;
                    act(&mut g, &world, CAMP, true, false);
                    checkpoint(&mut g, 20);
                    assert_eq!(g.pride.stores, 0);
                    g.animals.retain(|a| a.species.predator());
                    for site in crate::final_hunt::EMPTY_HUNT_SITES.into_iter().take(2) {
                        g.player.pos = site;
                        g.track_final_hunt(3., &world);
                    }
                    g.finish_final_chase_for_test(&world);
                    assert_eq!(g.campaign.searches, 3);
                    let clue = g.boss_clue();
                    let king = g.animals.iter_mut().find(|a| a.id == 40).unwrap();
                    king.arrival = None;
                    king.pos = clue;
                    act(&mut g, &world, BOSS + V2::new(0., 12.), false, false);
                    checkpoint(&mut g, 21);
                    defeat(&mut g, &[40]);
                    assert!(g.mainline_scene_caption().is_some());
                    act(&mut g, &world, BOSS, false, false);
                    checkpoint(&mut g, 22);
                    follow(&mut g, &world);
                    checkpoint(&mut g, 23);
                    follow(&mut g, &world);
                    checkpoint(&mut g, 24);
                    println!(
                        "Growth at ending: {instinct:?}/{pact:?}/hunt={hunt}, level={}, xp={}/{}, points={}, hunts={}",
                        g.player.level,
                        g.player.xp,
                        g.player.next_xp(),
                        g.player.points,
                        g.stats.hunts,
                    );
                    assert!((7..=8).contains(&g.player.level));
                    assert_eq!(g.player.points, g.player.level - 1);
                    assert!(g.player.points < 15, "the ending must leave skills to earn");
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
    fn reunion_illustration_follows_reunion_before_provisions_and_keeps_its_save_bit() {
        let scene = &STORY_SCENES[7];
        assert_eq!((scene.chapter, scene.id, scene.illustration), (10, 7, 7));
        assert!(!STORY_SCENES.iter().any(|s| s.chapter == 14));
        let mut g = Game::new(1);
        g.chapter = 10;
        assert!(!g.story_unlocked(scene));
        assert!(!g.story_due(scene));
        g.campaign.sisters_joined = true;
        g.campaign.mainline_hold = REUNION_HOLD;
        assert!(!g.story_due(scene));
        g.campaign.mainline_hold = 0.;
        g.campaign.food_mission = Some(2);
        assert_eq!(g.food_mission().unwrap().target, 20);
        assert!(g.story_due(scene));
        g.finish_story_scene(scene);
        assert!(!g.story_due(scene));
        assert_eq!(g.campaign.scenes_seen, 1 << 7);
        assert_eq!(g.chapter, 10);
        assert_eq!(g.campaign.food_mission, Some(2));
        assert_eq!(g.campaign.food_missions_done & 4, 0);
        let loaded = crate::save::SaveData::decode(
            &serde_json::to_vec(&crate::save::SaveData {
                game: Some(g.clone()),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap()
        .game
        .unwrap();
        assert!(!loaded.story_due(scene));
        assert!(loaded.food_mission().is_some());
        g.chapter = 15;
        assert!(!g.story_due(scene));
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
        g.chapter = 17;
        let choice = STORY_SCENES.iter().find(|s| s.chapter == 17).unwrap();
        let hunt = STORY_SCENES.iter().find(|s| s.chapter == 18).unwrap();
        assert!(g.story_unlocked(choice));
        assert!(!g.story_unlocked(hunt));
        g.chapter = 2;
        assert_eq!(
            g.field_actors()
                .iter()
                .filter(|a| a.role == crate::narrative::FieldRole::Cub)
                .count(),
            0
        );
    }
    #[test]
    fn guides_walk_the_real_terrain_and_wait_for_the_player() {
        let world = World::new();
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            for chapter in [7, 13] {
                let mut g = Game::new(1);
                g.chapter = chapter;
                g.pride.recruited = true;
                g.pride.cub = true;
                g.campaign.nara_joined = chapter != 7;
                g.campaign.pact = pact;
                g.sync_story();
                g.campaign.flagged = true;
                if chapter == 22 {
                    let start = world.resolve_body(BOSS, 0., crate::world::Body::LION.scaled(0.8));
                    g.campaign.guide = start;
                    g.pride.companions[0].pos = start;
                }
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
            (scout_health - 28.).abs() < 0.01,
            "the scout arrives already wounded"
        );
        // The scout never strikes while the lesson is open.
        for _ in 0..240 {
            g.update(1. / 60., Control::default(), &world);
        }
        assert_eq!(g.player.health, 100.);
        assert!(g.raid_lesson_pending());
        assert_eq!(g.objective_hint().1, "靠近重伤的探路鬣狗");
        // One roar sends it off; the pack takes over.
        g.player.pos = g.animals.iter().find(|a| a.id == 152).unwrap().pos + V2::new(3., 0.);
        assert_eq!(g.objective_hint().1, "@y@ 吼退重伤的探路鬣狗");
        g.player.stamina = g.player.max_stamina();
        g.mainline_roar_in(&world);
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
        g.mainline_roar_in(&world);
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
    #[test]
    fn seeing_the_king_does_not_skip_the_gazelle_kill_or_require_a_party_rendezvous() {
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 20;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.sync_story();
        g.steal_final_food();
        g.campaign.searches = 3;
        g.campaign.steps = 1;
        g.player.pos = RIDGE_RENDEZVOUS;
        g.pride.pos = RIDGE_RENDEZVOUS + V2::new(-3., 1.);
        g.pride.companions[0].pos = RIDGE_RENDEZVOUS + V2::new(3., 1.);
        g.pride.companions[1].pos = RIDGE_RENDEZVOUS + V2::new(-5., 1.);
        let wounded = &mut g.pride.companions[2];
        wounded.pos = RIDGE_RENDEZVOUS + V2::new(0., 15.);
        wounded.health = 15.;
        checkpoint(&mut g, 20);
        assert!(g.ridge_party_waiting().is_some());
        let king_pos = world.resolve_body(BOSS, 0., Species::Rival.body());
        g.player.pos = (0..16)
            .map(|i| {
                world.resolve_body(
                    king_pos + V2::from_angle(i as f32 * 0.4) * 10.,
                    0.,
                    Body::LION,
                )
            })
            .find(|p| world.melee_clear(*p, king_pos))
            .unwrap();
        let king = g.animals.iter_mut().find(|a| a.id == 40).unwrap();
        king.arrival = None;
        king.pos = king_pos;
        g.campaign.steps = 0;
        for _ in 0..240 {
            g.update(0.05, Control::default(), &world);
            if g.chapter != 20 {
                break;
            }
        }
        assert_eq!(g.chapter, 20);
        g.pride.companions[2].pos = CAMP;
        g.finish_final_chase_for_test(&world);
        g.update(0.05, Control::default(), &world);
        assert_eq!(g.chapter, 21);
        assert!(g.pride.companions[2].pos.dist(BOSS) > 8.);
    }
    #[test]
    fn ridge_king_is_hidden_between_his_story_appearances_and_after_reload() {
        let mut g = Game::new(1);
        for chapter in 0..=24 {
            g.chapter = chapter;
            g.campaign.steps = 0;
            g.campaign.food_mission = None;
            assert_eq!(g.ridge_king_visible(), chapter == 19 || chapter >= 21);
        }
        g.chapter = 19;
        g.sync_story();
        g.campaign.steps = 1;
        assert!(!g.ridge_king_visible(), "the standoff is over");
        checkpoint(&mut g, 19);
        assert!(!g.ridge_king_visible());
        g.campaign.steps = 0;
        g.campaign.food_mission = Some(2);
        assert!(
            !g.ridge_king_visible(),
            "food preparation precedes the standoff"
        );
        g.campaign.food_mission = None;
        assert!(g.ridge_king_visible());
        checkpoint(&mut g, 19);
        assert!(g.ridge_king_visible());
    }
    #[test]
    fn spring_standoff_and_camp_raid_walk_in_without_relocating_on_reload() {
        let mut branch = Game::new(1);
        branch.campaign.instinct = Instinct::Restraint;
        assert_eq!(
            branch.instinct_story(19, 3).unwrap().1,
            "不是今天。狩猎时间已过。"
        );
        branch.campaign.instinct = Instinct::Threat;
        assert_eq!(
            branch.instinct_story(19, 3).unwrap().1,
            "不是今天。狩猎时间已过。"
        );
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 18;
        g.animals.clear();
        g.pride.recruited = true;
        g.pride.stores = 6;
        g.player.pos = SPRING_BANK;
        g.sync_story();
        let king = |g: &Game| g.animals.iter().find(|a| a.id == 40).unwrap().clone();
        let first = king(&g);
        assert!(first.pos.dist(g.player.pos) > crate::continuity::VISIBLE_WILDLIFE_RADIUS);
        g.chapter = 19;
        g.sync_story();
        assert_eq!(king(&g).pos, first.pos);
        assert_eq!(king(&g).arrival, Some(BOSS));
        for frame in 0..1600 {
            let before = king(&g).pos;
            if frame == 90 {
                checkpoint(&mut g, 19);
                assert_eq!(king(&g).pos, before);
            }
            g.update(0.05, Control::default(), &world);
            assert!(king(&g).pos.dist(before) <= 0.18, "frame {frame}");
            if g.spring_king_in_place() {
                break;
            }
        }
        assert!(
            g.spring_king_in_place(),
            "king stopped at {:?}",
            king(&g).pos
        );
        assert!(!g.campaign.raid_started);
        let i = g.animals.iter().position(|a| a.id == 40).unwrap();
        g.hurt_animal(i, 2000.);
        assert_eq!(king(&g).health, first.health);
        assert_eq!(g.player.health, 100.);
        g.player.pos = SPRING_WATCH;
        g.campaign.spring_standoff_clock = 0.;
        assert_eq!(g.mainline_objective().unwrap().0, SPRING_WATCH);
        g.track_mainline(3.);
        assert_eq!(g.mainline_objective().unwrap().0, SPRING_BANK);
        assert!(!g.handle_spring_roar());
        let scene = STORY_SCENES.iter().find(|s| s.chapter == 19).unwrap();
        assert!(!g.story_due(scene) && !g.campaign.raid_started);
        assert!(g.objective_hint().1.contains("@y@"));
        g.player.pos = SPRING_BANK + V2::new(0., 8.);
        assert!(!g.handle_spring_roar());
        g.player.pos = SPRING_BANK;
        g.player.stamina = 0.;
        assert!(g.handle_spring_roar());
        assert_eq!(g.player.stamina, 0.);
        assert!(!g.story_due(scene));
        checkpoint(&mut g, 19);
        g.track_mainline(SPRING_ROAR_BEAT);
        assert!(g.story_due(scene) && !g.campaign.raid_started);
        g.finish_story_scene(scene);
        assert!(!g.campaign.raid_started);
        checkpoint(&mut g, 19);
        assert!(!g.story_due(scene));
        assert_ne!(g.campaign.scenes_seen & scene.bit(), 0);
        assert_eq!(g.mainline_objective().unwrap().0, CAMP);
        assert!(!g.animals.iter().any(|a| matches!(a.id, 150 | 151)));
        assert_eq!(g.objective_hint().1, "返回营地");
        assert!(!g.chapter_brief().1.1.contains("鬣狗"));
        assert_eq!(g.next_dialogue_line(19, 5), None);
        let before = king(&g).pos;
        g.update(0.05, Control::default(), &world);
        assert!(king(&g).pos.dist(before) <= 0.18);
        assert_eq!(king(&g).home, BOSS);
        g.player.pos = CAMP + V2::new(0., -20.);
        g.track_mainline(0.);
        assert!(g.campaign.raid_started);
        assert_eq!(g.campaign.raid_time, 180.);
        assert_eq!(g.next_dialogue_line(19, 5), None);
        for _ in 0..1000 {
            let before: Vec<_> = g
                .animals
                .iter()
                .filter(|a| matches!(a.id, 150 | 151))
                .map(|a| (a.id, a.pos, a.arrival.is_some()))
                .collect();
            if before.iter().all(|a| !a.2) {
                break;
            }
            g.update(0.05, Control::default(), &world);
            for (id, from, arriving) in before {
                if arriving {
                    let a = g.animals.iter().find(|a| a.id == id).unwrap();
                    assert!(a.pos.dist(from) <= 0.29);
                }
            }
        }
        assert!(
            g.animals
                .iter()
                .filter(|a| matches!(a.id, 150 | 151))
                .all(|a| a.arrival.is_none() && a.pos.dist(CAMP) < 22.)
        );
        defeat(&mut g, &[150, 151]);
        g.track_mainline(0.);
        assert!(g.campaign.raid_done);
    }
    #[test]
    fn spring_drinking_finishes_without_waiting_for_a_distant_cub() {
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 15;
        g.pride.recruited = true;
        g.pride.cub = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.campaign.instinct = Instinct::Restraint;
        g.pride.stores = 6;
        g.player.pos = PAINTED_STONES;
        g.pride.pos = PAINTED_STONES + V2::new(-2., -1.);
        g.pride.companions[0].pos = PAINTED_STONES + V2::new(2., -1.);
        g.pride.companions[1].pos = PAINTED_STONES + V2::new(-4., 1.);
        g.pride.companions[2].pos = PAINTED_STONES + V2::new(4., 1.);
        g.player.invulnerable = 600.;
        g.wild.next_event = 600.;
        g.wild.raid_checked = true;
        g.sync_story();
        g.narrative.actors[0].pos = CAMP;
        g.player.pos = g.spring_drink_site();
        g.player.yaw = 0.;
        g.pride.pos = SPRING_BANK + V2::new(-3., 10.);
        g.pride.companions[0].pos = SPRING_BANK + V2::new(0., 11.);
        g.pride.companions[1].pos = SPRING_BANK + V2::new(-5., 12.);
        g.pride.companions[2].pos = SPRING_BANK + V2::new(3., 12.);
        g.pride.home_duties = [
            crate::pride::Duty::Forage,
            crate::pride::Duty::Guard,
            crate::pride::Duty::Idle,
        ];
        defeat(&mut g, &[140, 141]);
        g.update(
            0.01,
            Control {
                interact: true,
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.campaign.steps & 2, 2);
        assert!(
            !g.story_interaction_ready(),
            "X stops offering a second drink"
        );
        let mut finished = None;
        for frame in 0..1200 {
            g.update(1. / 60., Control::default(), &world);
            if g.chapter == 16 {
                finished = Some(frame);
                break;
            }
        }
        let frame = finished.expect("the pride drinks without the distant cub");
        assert!(frame < 720, "drink took {} frames to finish", frame);
        assert!(
            g.narrative.actors[0].pos.dist(g.pride.companions[0].pos) > 3.,
            "the cub is still walking in rather than blocking the drink"
        );
        assert!(g.narrative.actors[0].pos.dist(CAMP) < CAMP.dist(SPRING_BANK));
    }
    #[test]
    fn distant_spring_wait_guides_back_and_resumes_drinking() {
        let world = World::new();
        let roles = [
            crate::narrative::FieldRole::Sena,
            crate::narrative::FieldRole::Nara,
            crate::narrative::FieldRole::Imani,
            crate::narrative::FieldRole::Kora,
        ];
        let mut g = Game::new(1);
        g.chapter = 15;
        g.pride.recruited = true;
        g.pride.cub = false;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.campaign.instinct = Instinct::Restraint;
        g.pride.stores = 6;
        g.player.invulnerable = 600.;
        g.wild.next_event = 600.;
        g.wild.raid_checked = true;
        g.sync_story();
        defeat(&mut g, &[140, 141]);
        let return_site = g.spring_drink_site();
        g.player.pos = return_site;
        let sites = roles.map(|role| g.water_actor_site(role).unwrap());
        g.pride.pos = sites[0];
        for (c, site) in g.pride.companions.iter_mut().zip(&sites[1..]) {
            c.pos = *site;
        }
        g.campaign.steps = 3;
        g.campaign.group_drink_clock = 1.;
        g.player.pos = SPRING_BANK + V2::new(0., 12.);
        let saved = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(g.objective_pos(), return_site);
        assert_eq!(g.objective_hint().1, "回到岸边，和同伴一起饮水");
        g.track_mainline(1.);
        assert_eq!(g.campaign.group_drink_clock, 1.);
        g.player.pos = return_site;
        assert_eq!(g.objective_hint().1, "在水边等同伴一起喝完");
        for _ in 0..240 {
            g.update(1. / 30., Control::default(), &world);
            if g.chapter == 16 {
                break;
            }
        }
        assert_eq!(
            g.chapter,
            16,
            "player {:?}, waiting for {:?}, drink clock {}",
            g.player.pos,
            g.spring_arrival_hint(),
            g.campaign.group_drink_clock
        );
        assert_eq!(g.objective_hint().1, "退到草边，让动物来饮水");
    }
    #[test]
    fn spring_withdrawal_requires_real_drinking_then_a_collected_catch() {
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 16;
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.player.pos = SPRING_BANK;
        g.player.invulnerable = 600.;
        g.wild.next_event = 600.;
        g.wild.raid_checked = true;
        g.sync_story();
        assert_eq!(g.objective_pos(), SIDE_SPRING);
        assert_eq!(g.objective_hint().1, "退到草边，让动物来饮水");
        assert!(!g.story_interact());
        g.track_mainline(0.);
        assert_eq!(g.progress(), (0, 2));
        assert!(!g.story_interaction_ready());
        g.player.pos = SIDE_SPRING;
        g.update_animals(1. / 30., &world);
        g.track_mainline(1. / 30.);
        assert_eq!(g.progress(), (0, 2), "walking away alone cannot finish");
        let saved = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(g.objective_hint().1, "留在草边，等兽群低头饮水");
        for _ in 0..4800 {
            let before: Vec<_> = g.animals.iter().map(|a| (a.id, a.pos)).collect();
            g.update_animals(1. / 30., &world);
            g.track_mainline(1. / 30.);
            for (id, pos) in before {
                if let Some(a) = g.animals.iter().find(|a| a.id == id) {
                    assert!(a.pos.dist(pos) < 0.7);
                }
            }
            if g.campaign.steps & 4 != 0 {
                break;
            }
        }
        assert_eq!(g.progress(), (1, 2));
        assert!(g.animals.iter().any(|a| {
            crate::drinking::SPRING_GAZELLES.contains(&a.id)
                && a.drinking.phase == crate::drinking::DrinkPhase::Drinking
                && a.drinking.elapsed >= 1.5
        }));
        assert_eq!(g.objective_hint().1, "@l2@ 潜行靠近 / @a@ 扑击");
        g.mainline_collect(1, 1);
        assert_eq!(g.progress(), (1, 2), "another catch is not the ambush");
        g.mainline_collect(96, 1);
        assert_eq!(g.progress(), (2, 2));
        g.player.pos = CAMP;
        assert_eq!(
            g.progress(),
            (1, 2),
            "bring the distant catch back before the next scene"
        );
        assert_eq!(g.objective_pos(), SIDE_SPRING);
        let saved = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(g.objective_hint().1, "带猎获回到泉边草丛");
        g.player.pos = SIDE_SPRING;
        assert_eq!(g.progress(), (2, 2));
    }
    #[test]
    fn spring_ambush_accepts_a_catch_when_stores_are_full() {
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 16;
        g.sync_story();
        g.campaign.steps = 5;
        g.pride.stores = g.food_capacity();
        g.animals.clear();
        let mut prey = Animal::new(96, Species::Gazelle, SIDE_SPRING, 0.);
        prey.health = 0.;
        prey.food = 1;
        prey.corpse = 1.;
        g.animals.push(prey);
        g.player.pos = SIDE_SPRING;
        g.update_animals(5., &world);
        assert!(g.animals[0].corpse > 0.);
        assert!(g.pending_mainline_catch(96));
        g.interact();
        assert_eq!(g.progress(), (2, 2));
        assert_eq!(g.pride.stores, g.food_capacity());
    }
    #[test]
    fn spring_zebra_hunt_context_matches_the_chosen_border() {
        let mut g = Game::new(1);
        g.chapter = 18;
        for (pact, words) in [
            (
                WaterPact::Shared,
                ["荆棘狮群守着对岸", "The Thorn pride holds the far bank"],
            ),
            (
                WaterPact::Separate,
                ["荆棘守卫已经退走", "The Thorn guards have withdrawn"],
            ),
        ] {
            g.campaign.pact = pact;
            let brief = g.chapter_brief();
            assert!(brief.1.1.contains(words[0]));
            assert!(brief.1.0.contains(words[1]));
            assert!(brief.0.1.contains("斑马"));
        }
    }
}
