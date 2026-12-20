use crate::{
    campaign::{OPEN_SLOPE, THORN_GUARDS, WaterPact},
    content::*,
    food::FoodOut,
    game::*,
    math::*,
    pride::Duty,
    world::*,
};
use serde::{Deserialize, Serialize};

pub struct RivalDen {
    pub pos: V2,
    pub name: Text,
    pub members: u32,
    driven_out_notice: Text,
}
pub const RIVAL_DENS: [RivalDen; 3] = [
    RivalDen {
        pos: THORN_DEN,
        name: Text("Thorn pride", "荆棘狮群"),
        members: 2,
        driven_out_notice: Text(
            "The Thorn pride has been driven from the territory.",
            "荆棘狮群已从领地驱离",
        ),
    },
    RivalDen {
        pos: REED_DEN,
        name: Text("Reed pride", "芦苇狮群"),
        members: 3,
        driven_out_notice: Text(
            "The Reed pride has been driven from the territory.",
            "芦苇狮群已从领地驱离",
        ),
    },
    RivalDen {
        pos: ASH_DEN,
        name: Text("Ash pride", "灰烬狮群"),
        members: 3,
        driven_out_notice: Text(
            "The Ash pride has been driven from the territory.",
            "灰烬狮群已从领地驱离",
        ),
    },
];
const DEN_CHAPTERS: [usize; 3] = [6, 10, 18];
const RAID_INTERVAL: f32 = 180.;
const RAID_TIMER_SAVE_MAX: f32 = 720.;
fn first_raid_delay() -> f32 {
    RAID_INTERVAL / 2.
}
const RAID_REACH: f32 = 90.;
pub const CACHE_MEALS: u32 = 3;
pub const CACHE_REMAINS_ID: u32 = 320;
const CAMP_MARK_RADIUS: f32 = 6.;
const SITE_GUARD_RADIUS: f32 = 15.;
const SITE_ESCAPE_RADIUS: f32 = 18.;
const ENCOUNTER_REACH: f32 = 6.;
const ENCOUNTER_STEALTH_GAP: f32 = 3.4;
pub const FIELD_TASK_ENTER: f32 = 26.;
pub const FIELD_TASK_EXIT: f32 = 38.;

fn encounter_animal(a: &Animal) -> bool {
    (300..310).contains(&a.id)
}

pub(crate) fn encounter_guard_returning(a: &Animal, player: V2, site: Option<V2>) -> bool {
    if !encounter_animal(a) {
        return false;
    }
    let site = site.unwrap_or(a.home);
    a.pos.dist(site) > SITE_GUARD_RADIUS || player.dist(site) > SITE_ESCAPE_RADIUS
}

fn encounter_guard(a: &Animal) -> bool {
    encounter_animal(a) && a.active()
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum EncounterKind {
    Rescue,
    Carcass,
    Raid,
    LionRaid,
}
impl EncounterKind {
    pub fn title(self) -> Text {
        match self {
            Self::Rescue => Text("Stranded lioness", "受困的雌狮"),
            Self::Carcass => Text("Contested hunt", "猎物争夺"),
            Self::Raid => Text("Hyenas at the den", "鬣狗来抢食物"),
            Self::LionRaid => Text("Rivals at the den", "敌对狮群来抢食物"),
        }
    }
    pub fn raid(self) -> bool {
        matches!(self, Self::Raid | Self::LionRaid)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DenState {
    Guarded(usize),
    Clear,
    Secured,
    Ally,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Encounter {
    pub kind: EncounterKind,
    pub pos: V2,
    pub seconds: f32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RescueLioness {
    pub pos: V2,
    pub yaw: f32,
    pub target: V2,
    pub leaving: bool,
    pub speed: f32,
    pub phase: f32,
    #[serde(skip)]
    pub navigation: Navigation,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Wild {
    pub initialized: bool,
    pub dens_seen: [bool; 3],
    pub safe_for: [f32; 3],
    pub secured: [bool; 3],
    pub encounter: Option<Encounter>,
    pub active_den: Option<usize>,
    pub rescue_lioness: Option<RescueLioness>,
    pub next_event: f32,
    pub serial: u32,
    pub completed: u32,
    pub failed: u32,
    pub upkeep: f32,
    pub meal_cooldown: f32,
    pub raid_checked: bool,
    #[serde(default = "first_raid_delay")]
    pub raid_timer: f32,
}
impl Default for Wild {
    fn default() -> Self {
        Self {
            initialized: false,
            dens_seen: [false; 3],
            safe_for: [0.; 3],
            secured: [false; 3],
            encounter: None,
            active_den: None,
            rescue_lioness: None,
            next_event: 0.,
            serial: 0,
            completed: 0,
            failed: 0,
            upkeep: 0.,
            meal_cooldown: 0.,
            raid_checked: false,
            raid_timer: first_raid_delay(),
        }
    }
}
impl Wild {
    pub fn valid(&self) -> bool {
        self.active_den.is_none_or(|i| i < RIVAL_DENS.len())
            && self
                .safe_for
                .iter()
                .all(|v| v.is_finite() && (0.0..=900.0).contains(v))
            && self.next_event.is_finite()
            && (0.0..=600.0).contains(&self.next_event)
            && self.upkeep.is_finite()
            && (0.0..=240.0).contains(&self.upkeep)
            && self.meal_cooldown.is_finite()
            && (0.0..=6.0).contains(&self.meal_cooldown)
            && self.raid_timer.is_finite()
            && (0.0..=RAID_TIMER_SAVE_MAX).contains(&self.raid_timer)
            && self.encounter.as_ref().is_none_or(|e| {
                e.pos.finite()
                    && e.pos.x.abs() < 85.
                    && e.pos.z.abs() < 80.
                    && e.seconds.is_finite()
                    && (0.0..=240.0).contains(&e.seconds)
            })
            && self.rescue_lioness.as_ref().is_none_or(|a| {
                a.pos.finite()
                    && a.target.finite()
                    && a.pos.x.abs() < 150.
                    && a.pos.z.abs() < 150.
                    && a.target.x.abs() < 150.
                    && a.target.z.abs() < 150.
                    && a.yaw.is_finite()
                    && a.speed.is_finite()
                    && a.phase.is_finite()
            })
    }
}
impl Game {
    pub fn encounter_pos(&self) -> Option<V2> {
        let e = self.wild.encounter.as_ref()?;
        Some(if e.kind == EncounterKind::Rescue {
            self.wild.rescue_lioness.as_ref().map_or(e.pos, |a| a.pos)
        } else {
            e.pos
        })
    }

    pub fn purple_target(&self) -> Option<V2> {
        self.encounter_pos()
            .or_else(|| self.wild.active_den.map(|i| self.den_pos(i)))
    }

    fn update_den_task(&mut self) {
        let eligible = |i| {
            matches!(
                self.den_state(i),
                Some(DenState::Guarded(_) | DenState::Clear)
            )
        };
        let current = self
            .wild
            .active_den
            .filter(|&i| eligible(i) && self.player.pos.dist(self.den_pos(i)) < FIELD_TASK_EXIT);
        let next = current.or_else(|| {
            (0..RIVAL_DENS.len())
                .filter(|&i| {
                    eligible(i) && self.player.pos.dist(self.den_pos(i)) <= FIELD_TASK_ENTER
                })
                .min_by(|&a, &b| {
                    self.player
                        .pos
                        .dist(self.den_pos(a))
                        .total_cmp(&self.player.pos.dist(self.den_pos(b)))
                })
        });
        if self.wild.active_den != next {
            self.wild.active_den = next;
            self.save_due = true;
        }
    }

    fn release_rescue_lioness(&mut self) {
        if let Some(a) = &mut self.wild.rescue_lioness {
            if !a.leaving {
                a.leaving = true;
                a.target = crate::continuity::wildlife_entry(
                    &World::new(),
                    self.player.pos,
                    a.pos,
                    a.yaw,
                    Body::LION.scaled(0.84),
                );
                a.navigation = Navigation::default();
            }
        }
    }
    pub fn raid_defender(&self) -> Option<(usize, V2, f32)> {
        if self.final_hunt_active() {
            return None;
        }
        let member = self.duty_holder(Duty::Guard, None)?;
        if self.active_duty(member) != Duty::Guard || self.hunter_on_mission(member) {
            return None;
        }
        let (health, pos, yaw) = if member == 0 {
            (self.pride.health, self.pride.pos, self.pride.yaw)
        } else {
            let guard = &self.pride.companions[member - 1];
            (guard.health, guard.pos, guard.yaw)
        };
        (health > 10. && pos.dist(CAMP) < 24.).then_some((member, pos, yaw))
    }

    pub(crate) fn raid_target(&self, pos: V2) -> Option<usize> {
        self.raid_defender()?;
        let access = self.access();
        self.animals
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.active()
                    && a.species.predator()
                    && a.pos.dist(CAMP) < 22.
                    && access.contains(a.pos)
                    && access.contains(a.home)
            })
            .min_by(|(_, a), (_, b)| a.pos.dist(pos).total_cmp(&b.pos.dist(pos)))
            .map(|(i, _)| i)
    }

    pub(crate) fn can_frighten_animals(&self, world: &World) -> bool {
        self.player.roar == 0.
            && self.player.stamina >= 20.
            && self
                .animals
                .iter()
                .any(|a| a.roar_vulnerable(self.player.pos, world))
    }
    pub(crate) fn scatter_wounded_predators_in(&mut self, world: &World) {
        let p = self.player.pos;
        let mut retreated = false;
        let eligible = |a: &Animal| a.species.predator() && a.roar_vulnerable(p, world);
        let thorn: Vec<_> = self
            .animals
            .iter()
            .filter(|a| eligible(a) && self.thorn_guard_defeat_bit(a.id).is_some())
            .map(|a| a.id)
            .collect();
        for id in thorn {
            self.retreat_thorn_guard(id);
            retreated = true;
        }
        let sisters: Vec<_> = self
            .animals
            .iter()
            .filter(|a| {
                self.chapter == 10
                    && crate::campaign::REUNION_SISTERS.contains(&a.id)
                    && eligible(a)
            })
            .map(|a| a.id)
            .collect();
        for id in sisters {
            self.finish_reunion(id);
            retreated = true;
        }
        let mut xp = 0;
        for a in self.animals.iter_mut().filter(|a| eligible(a)) {
            a.flee_defeated(world, p);
            self.stats.hunts += 1;
            if a.species == Species::Hyena {
                self.stats.hyenas += 1;
            }
            xp += a.species.xp();
            retreated = true;
        }
        if xp > 0 {
            self.gain_xp(xp);
        }
        if retreated {
            self.notice(Text("Wounded predators retreat.", "负伤的食肉动物撤离了。"));
            self.save_due = true;
        }
    }
    fn spawn_den(&mut self, index: usize, world: &World) {
        let den = &RIVAL_DENS[index];
        let base = 200 + index as u32 * 10;
        for i in 0..den.members {
            self.summon_animal(
                base + i,
                Species::Nomad,
                den.pos + V2::from_angle(i as f32 * 2.4) * 5.,
                i as f32 * 2.4,
            );
            if let Some(a) = self.animals.iter_mut().find(|a| a.id == base + i) {
                a.cooldown = i as f32 * 0.65;
            }
        }
        let _ = world;
    }
    pub fn rival_alive(&self, index: usize) -> usize {
        let base = 200 + index as u32 * 10;
        self.animals
            .iter()
            .filter(|a| (base..base + 10).contains(&a.id) && a.active())
            .count()
    }
    pub fn encounter_alive(&self) -> usize {
        if self.wild.encounter.is_some() {
            self.animals.iter().filter(|a| encounter_guard(a)).count()
        } else {
            0
        }
    }
    pub fn danger_den(&self) -> Option<usize> {
        RIVAL_DENS
            .iter()
            .enumerate()
            .map(|(i, _)| (i, self.player.pos.dist(self.den_pos(i))))
            .filter(|&(i, distance)| {
                distance < 26. && matches!(self.den_state(i), Some(DenState::Guarded(_)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }
    pub fn den_pos(&self, index: usize) -> V2 {
        if index == 0 && self.chapter == 17 && self.campaign.pact == WaterPact::Separate {
            THORN_HUNT_GROUND
        } else {
            RIVAL_DENS[index].pos
        }
    }
    pub fn den_state(&self, index: usize) -> Option<DenState> {
        if self.chapter < DEN_CHAPTERS[index] || !self.access().contains(self.den_pos(index)) {
            return None;
        }
        if index == 0 && self.campaign.pact == WaterPact::Shared {
            return Some(DenState::Ally);
        }
        if index == 0 && self.chapter == 17 && self.campaign.pact == WaterPact::Separate {
            let remaining = self
                .animals
                .iter()
                .filter(|a| THORN_GUARDS.contains(&a.id) && a.active())
                .count();
            return Some(if remaining == 0 {
                DenState::Clear
            } else {
                DenState::Guarded(remaining)
            });
        }
        if !self.wild.dens_seen[index] {
            return None;
        }
        if self.wild.secured[index] {
            return Some(DenState::Secured);
        }
        let guards = self.rival_alive(index);
        Some(if guards == 0 {
            DenState::Clear
        } else {
            DenState::Guarded(guards)
        })
    }
    pub(crate) fn local_den(&self) -> Option<(usize, DenState)> {
        RIVAL_DENS.iter().enumerate().find_map(|(index, _)| {
            (self.player.pos.dist(self.den_pos(index)) < CAMP_MARK_RADIUS)
                .then(|| self.den_state(index).map(|state| (index, state)))
                .flatten()
        })
    }
    pub(crate) fn secure_local_den(&mut self) -> bool {
        if self.chapter == 17 && self.player.pos.dist(THORN_HUNT_GROUND) < CAMP_MARK_RADIUS {
            return false;
        }
        let Some((index, DenState::Clear)) = self.local_den() else {
            return false;
        };
        self.wild.secured[index] = true;
        self.wild.safe_for[index] = 0.;
        self.gain_xp(45 + index as u32 * 15);
        self.emit(Event::Claim, RIVAL_DENS[index].pos);
        self.notice(Text(
            "Trail secured. This pride will not raid the den.",
            "通道已守住。这支狮群不会再来袭扰营地。",
        ));
        self.save_due = true;
        true
    }
    fn nearby_rivals(&self) -> impl Iterator<Item = &'static RivalDen> + '_ {
        RIVAL_DENS
            .iter()
            .enumerate()
            .filter(|&(i, den)| {
                den.pos.dist(CAMP) <= RAID_REACH
                    && matches!(self.den_state(i), Some(DenState::Guarded(_)))
            })
            .map(|(_, den)| den)
    }
    pub fn raid_chance(&self, proposed: Option<(usize, Duty)>) -> u32 {
        // Ten percent always invites hyenas; every hostile den adds a rival pride.
        let exposed = 10 + self.nearby_rivals().count() as u32 * 10;
        if !self.work_paused() && self.duty_holder(Duty::Guard, proposed).is_some() {
            exposed.div_ceil(3)
        } else {
            exposed
        }
    }
    /// The source that wins a successful raid roll: hyenas first, then a rival pride.
    fn raid_source(&self, roll: u32, chance: u32) -> EncounterKind {
        let dens = self.nearby_rivals().count() as u32;
        let base = 10 + dens * 10;
        let scaled = roll as f32 / chance as f32 * base as f32;
        if dens > 0 && scaled >= 10. {
            EncounterKind::LionRaid
        } else {
            EncounterKind::Raid
        }
    }
    pub fn wild_context(&self) -> Option<Text> {
        let e = self.wild.encounter.as_ref()?;
        if e.kind.raid() || self.player.pos.dist(self.encounter_pos()?) >= ENCOUNTER_REACH {
            return None;
        }
        let quiet_rescue = e.kind == EncounterKind::Rescue
            && self.player.stalking
            && self
                .animals
                .iter()
                .filter(|a| encounter_guard(a))
                .all(|a| a.alert == 0. && a.pos.dist(self.player.pos) > ENCOUNTER_STEALTH_GAP);
        if quiet_rescue || self.encounter_alive() == 0 {
            Some(match e.kind {
                EncounterKind::Rescue => Text("X  Rescue the lioness", "X  救援雌狮"),
                EncounterKind::Carcass if self.food_space() == 0 => {
                    Text("X  Claim XP · Food full", "X  获得经验 · 食物已满")
                }
                EncounterKind::Carcass => Text("X  Collect the carcass", "X  收集猎物"),
                EncounterKind::Raid | EncounterKind::LionRaid => unreachable!(),
            })
        } else {
            None
        }
    }
    pub fn wild_blocked_hint(&self) -> Option<Text> {
        let e = self.wild.encounter.as_ref()?;
        if self.player.pos.dist(self.encounter_pos()?) >= ENCOUNTER_REACH
            || self.wild_context().is_some()
        {
            return None;
        }
        match e.kind {
            EncounterKind::Rescue => Some(Text(
                "L2  Stay unseen, or drive off the hyenas",
                "L2 保持隐蔽，或击退鬣狗",
            )),
            EncounterKind::Carcass => {
                Some(Text("Drive off the scavengers first", "先击退猎物旁的鬣狗"))
            }
            EncounterKind::Raid | EncounterKind::LionRaid => None,
        }
    }
    pub(crate) fn resolve_wild_encounter(&mut self) -> bool {
        if self.wild_context().is_none() {
            return false;
        }
        self.finish_encounter();
        true
    }
    fn finish_encounter(&mut self) {
        let e = self.wild.encounter.take().unwrap();
        self.release_rescue_lioness();
        if e.kind == EncounterKind::Carcass {
            self.animals.retain(|a| a.id != CACHE_REMAINS_ID);
            let mut remains = Animal::new(CACHE_REMAINS_ID, Species::Zebra, e.pos, 0.6);
            remains.health = 0.;
            remains.corpse = 45.;
            self.animals.push(remains);
        }
        let notice = match e.kind {
            EncounterKind::Carcass => match self.collect_food(CACHE_MEALS) {
                0 => Text("Hunt complete. Food stores full.", "争夺结束。食物已满。"),
                1 => Text("Hunt complete · +1 meal", "争夺结束 · 获得一份食物"),
                2 => Text("Hunt complete · +2 meals", "争夺结束 · 获得两份食物"),
                _ => Text("Hunt complete · +3 meals", "争夺结束 · 获得三份食物"),
            },
            EncounterKind::Rescue => Text("The lioness escaped safely.", "雌狮已安全离开。"),
            EncounterKind::Raid => Text(
                "Hyenas repelled. Your stores are safe.",
                "鬣狗退走了，营地食物守住了。",
            ),
            EncounterKind::LionRaid => Text(
                "The rival pride withdrew. Your stores are safe.",
                "敌对狮群退走了，营地食物守住了。",
            ),
        };
        self.wild.completed += 1;
        self.wild.next_event = 150.;
        self.gain_xp(if e.kind == EncounterKind::Rescue {
            55
        } else {
            43
        });
        self.emit(Event::Quest, e.pos);
        self.notice(notice);
        if e.kind.raid() {
            self.narrative.crisis_resolved = true;
            self.remember_dialogue(16, true);
        }
        self.save_due = true;
    }
    pub(crate) fn start_encounter(&mut self, kind: EncounterKind, pos: V2, world: &World) {
        let access = self.access();
        let pos = access
            .move_body(world, pos, 0., pos, 0., Body::LION.scaled(0.84))
            .0;
        if kind == EncounterKind::Rescue {
            if let Some(a) = &mut self.wild.rescue_lioness {
                a.target = pos;
                a.leaving = false;
            } else {
                let start = crate::continuity::wildlife_entry(
                    world,
                    self.player.pos,
                    pos,
                    0.6,
                    Body::LION.scaled(0.84),
                );
                self.wild.rescue_lioness = Some(RescueLioness {
                    pos: start,
                    yaw: 0.6,
                    target: pos,
                    leaving: false,
                    speed: 0.,
                    phase: 0.,
                    navigation: Navigation::default(),
                });
            }
        }
        let opponents = if kind.raid() && self.chapter < OPEN_SLOPE {
            1
        } else {
            2
        };
        for i in 0..opponents {
            let species = if kind == EncounterKind::LionRaid {
                Species::Nomad
            } else {
                Species::Hyena
            };
            let spawn = world.resolve_body(
                pos + V2::from_angle(i as f32 * 3. + 0.7) * 5.,
                i as f32 * 3.,
                species.body(),
            );
            self.summon_animal(300 + i, species, spawn, i as f32 * 3.);
            if let Some(a) = self.animals.iter_mut().find(|a| a.id == 300 + i) {
                a.cooldown = i as f32 * 0.8;
            }
        }
        self.wild.encounter = Some(Encounter {
            kind,
            pos,
            seconds: if kind.raid() { 180. } else { 0. },
        });
        self.wild.serial += 1;
        self.notice(kind.title());
        self.emit(Event::Discover, pos);
        self.save_due = true;
    }
    pub(crate) fn update_wild(&mut self, dt: f32, world: &World) {
        if self.final_hunt_active() {
            return;
        }
        self.wild.raid_timer = (self.wild.raid_timer - dt).max(0.);
        let access = self.access();
        if let Some(a) = &mut self.wild.rescue_lioness {
            let before = a.pos;
            (a.pos, a.yaw) = world.navigate(
                access,
                &mut a.navigation,
                a.pos,
                a.yaw,
                a.target,
                (dt * 4.2).min(a.pos.dist(a.target)),
                Body::LION.scaled(0.84),
                dt,
                |_| true,
            );
            a.speed = a.pos.dist(before) / dt;
            crate::gait::advance(&mut a.phase, "lioness", a.speed, dt, 0.84, false);
        }
        if self
            .wild
            .rescue_lioness
            .as_ref()
            .is_some_and(|a| a.leaving && a.pos.dist(self.player.pos) > 66.)
        {
            self.wild.rescue_lioness = None;
        }
        self.wild.meal_cooldown = (self.wild.meal_cooldown - dt).max(0.);
        for (i, den) in RIVAL_DENS.iter().enumerate() {
            if i == 0 && self.chapter == 17 && self.campaign.pact == WaterPact::Separate {
                let leaving: Vec<_> = self
                    .animals
                    .iter()
                    .filter(|a| (200..210).contains(&a.id) && a.departure.is_none())
                    .map(|a| a.id)
                    .collect();
                for id in leaving {
                    self.dismiss_animal(id);
                }
                continue;
            }
            if self.chapter < DEN_CHAPTERS[i] {
                let base = 200 + i as u32 * 10;
                let leaving: Vec<_> = self
                    .animals
                    .iter()
                    .filter(|a| (base..base + 10).contains(&a.id))
                    .map(|a| a.id)
                    .collect();
                for id in leaving {
                    self.dismiss_animal(id);
                }
                self.wild.dens_seen[i] = false;
                self.wild.secured[i] = false;
                continue;
            }
            if self.wild.secured[i] || i == 0 && self.campaign.pact == WaterPact::Shared {
                continue;
            }
            if !self.wild.dens_seen[i] {
                self.spawn_den(i, world);
                self.wild.dens_seen[i] = true;
                self.save_due = true;
                continue;
            }
            if self.wild.safe_for[i] > 0. {
                self.wild.safe_for[i] = (self.wild.safe_for[i] - dt).max(0.);
                if self.wild.safe_for[i] == 0. {
                    let base = 200 + i as u32 * 10;
                    if self.player.pos.dist(den.pos) > 66.
                        && !self.animals.iter().any(|a| {
                            (base..base + 10).contains(&a.id)
                                && a.departure.is_some()
                                && a.pos.dist(self.player.pos) < 66.
                        })
                    {
                        self.spawn_den(i, world);
                        self.save_due = true;
                    } else {
                        self.wild.safe_for[i] = 1.;
                    }
                }
            } else if self.rival_alive(i) == 0 {
                self.wild.safe_for[i] = 600.;
                self.emit(Event::Quest, den.pos);
                if self.player.pos.dist(den.pos) <= 28. {
                    self.notice(den.driven_out_notice);
                }
                self.save_due = true;
            }
        }
        self.update_den_task();
        if self
            .wild
            .encounter
            .as_ref()
            .is_some_and(|e| !e.kind.raid() && self.player.pos.dist(e.pos) >= FIELD_TASK_EXIT)
        {
            self.wild.encounter = None;
            self.release_rescue_lioness();
            let leaving: Vec<_> = self
                .animals
                .iter()
                .filter(|a| encounter_animal(a))
                .map(|a| a.id)
                .collect();
            for id in leaving {
                self.dismiss_animal(id);
            }
            self.wild.next_event = 10.;
            self.save_due = true;
            return;
        }
        if self.wild.encounter.as_ref().is_some_and(|e| e.kind.raid())
            && self.encounter_alive() == 0
        {
            self.finish_encounter();
        }
        if let Some(e) = &mut self.wild.encounter {
            if e.kind.raid() {
                e.seconds = (e.seconds - dt).max(0.);
            }
            if e.kind.raid() && e.seconds == 0. {
                let e = self.wild.encounter.take().unwrap();
                self.release_rescue_lioness();
                self.wild.failed += 1;
                self.wild.next_event = 180.;
                if e.kind.raid() {
                    let loss = self.spend_food(FoodOut::Loss, 2);
                    let hyenas = e.kind == EncounterKind::Raid;
                    self.notice(match (hyenas, loss) {
                        (true, 0) => Text("The hyenas found no food.", "鬣狗没有抢到食物。"),
                        (true, 1) => Text("Hyenas took one meal.", "鬣狗抢走了一份食物。"),
                        (true, _) => Text("Hyenas took two meals.", "鬣狗抢走了两份食物。"),
                        (false, 0) => {
                            Text("The rival pride found no food.", "敌对狮群没有抢到食物。")
                        }
                        (false, 1) => {
                            Text("The rival pride took one meal.", "敌对狮群抢走了一份食物。")
                        }
                        (false, _) => Text(
                            "The rival pride took two meals.",
                            "敌对狮群抢走了两份食物。",
                        ),
                    });
                    self.narrative.crisis_resolved = true;
                    self.remember_dialogue(if loss > 0 { 15 } else { 16 }, true);
                } else {
                    self.notice(Text(
                        "The trail went cold. Other encounters await.",
                        "事件已结束，继续探索可寻找新的机会。",
                    ));
                }
                self.save_due = true;
            }
        } else {
            if matches!(self.chapter, 5 | 18 | 19) {
                return;
            }
            let player = self.player.pos;
            // Guards and remains stay in view when the encounter is resolved.
            let leaving: Vec<_> = self
                .animals
                .iter()
                .filter(|a| encounter_animal(a))
                .map(|a| a.id)
                .collect();
            for id in leaving {
                self.dismiss_animal(id);
            }
            self.animals
                .retain(|a| !encounter_animal(a) || a.pos.dist(player) < 66. || a.corpse > 0.);
            // Camp raids have their own saved timer, independent of a calendar
            // and of the player's distance from camp.
            if self.wild.raid_timer == 0. {
                self.wild.raid_timer = RAID_INTERVAL;
                self.wild.raid_checked = true;
                self.save_due = true;
                let chance = self.raid_chance(None);
                let mut rng = Rng(self.rng);
                let roll = rng.next_u32() % 100;
                self.rng = rng.0;
                if roll < chance {
                    let kind = self.raid_source(roll, chance);
                    let pos = if kind == EncounterKind::LionRaid {
                        self.nearby_rivals()
                            .min_by(|a, b| a.pos.dist(CAMP).total_cmp(&b.pos.dist(CAMP)))
                            .map_or(CAMP + V2::new(0., -24.), |rival| {
                                CAMP + (rival.pos - CAMP).unit() * 24.
                            })
                    } else {
                        CAMP + V2::new(0., -24.)
                    };
                    self.start_encounter(kind, pos, world);
                    return;
                }
            }
            if self.chapter < 9 {
                return;
            }
            self.wild.next_event = (self.wild.next_event - dt).max(0.);
            if self.wild.next_event == 0. && self.player.pos.dist(CAMP) > 20. {
                let mut rng = Rng(self.rng);
                let kind = match rng.next_u32() % 2 {
                    0 => EncounterKind::Rescue,
                    _ => EncounterKind::Carcass,
                };
                let sites = [
                    DISCOVERIES[2].0,
                    DISCOVERIES[3].0,
                    STONES[1] + V2::new(0., -9.),
                    V2::new(29., -38.),
                    V2::new(-89., -17.),
                    V2::new(14., 82.),
                    V2::new(92., 12.),
                    LOOKOUT + V2::new(-12., -15.),
                    CUB + V2::new(0., 12.),
                ];
                let start = (rng.float() * sites.len() as f32) as usize % sites.len();
                self.rng = rng.0;
                if let Some(pos) = (0..sites.len())
                    .map(|i| sites[(start + i) % sites.len()])
                    .find(|p| {
                        self.access().contains(*p)
                            && p.dist(self.player.pos) <= FIELD_TASK_ENTER
                            && self.objective().is_none_or(|o| p.dist(o.0) > 15.)
                    })
                {
                    self.start_encounter(kind, pos, world);
                } else {
                    self.wild.next_event = 0.;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn world() -> World {
        World::with_solids(vec![])
    }
    #[test]
    fn local_encounters_have_no_deadline_and_leave_without_penalty_after_reload() {
        for kind in [EncounterKind::Rescue, EncounterKind::Carcass] {
            let mut g = Game::new(1);
            g.chapter = 12;
            let site = LOOKOUT + V2::new(-11., -14.);
            g.start_encounter(kind, site, &world());
            let site = g.wild.encounter.as_ref().unwrap().pos;
            g.player.pos = site;
            g.pride.stores = 4;
            for _ in 0..200 {
                g.update_wild(1., &world());
            }
            assert!(g.wild.encounter.is_some(), "{kind:?} has no deadline");
            let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            g.player.pos = site + V2::new(FIELD_TASK_EXIT - 1., 0.);
            g.update_wild(0.05, &world());
            assert!(g.wild.encounter.is_some());
            g.player.pos = site + V2::new(FIELD_TASK_EXIT + 1., 0.);
            g.update_wild(0.05, &world());
            assert!(g.wild.encounter.is_none());
            assert_eq!((g.wild.failed, g.wild.completed, g.pride.stores), (0, 0, 4));
            assert!(
                g.animals
                    .iter()
                    .filter(|a| encounter_animal(a))
                    .all(|a| a.departure.is_some())
            );
            if kind == EncounterKind::Rescue {
                assert!(g.wild.rescue_lioness.as_ref().unwrap().leaving);
            }
        }
    }

    #[test]
    fn outpost_task_is_local_and_secured_progress_survives_leaving_and_reload() {
        let mut g = Game::new(1);
        g.chapter = 12;
        let pos = g.den_pos(0);
        g.player.pos = pos + V2::new(FIELD_TASK_ENTER + 1., 0.);
        g.update_wild(0.05, &world());
        assert_eq!(g.wild.active_den, None);
        g.player.pos = pos + V2::new(FIELD_TASK_ENTER - 1., 0.);
        g.update_wild(0.05, &world());
        assert_eq!(g.wild.active_den, Some(0));
        g.player.pos = pos + V2::new(FIELD_TASK_EXIT - 1., 0.);
        g.update_wild(0.05, &world());
        assert_eq!(g.wild.active_den, Some(0));
        g.player.pos = pos + V2::new(FIELD_TASK_EXIT + 1., 0.);
        g.update_wild(0.05, &world());
        assert_eq!(g.wild.active_den, None);
        g.animals.retain(|a| !(200..210).contains(&a.id));
        g.player.pos = pos;
        g.update_wild(0.05, &world());
        assert_eq!(g.wild.active_den, Some(0));
        assert!(g.secure_local_den());
        let chance = g.raid_chance(None);
        g.player.pos = CAMP;
        g.update_wild(0.05, &world());
        let g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        assert_eq!(g.wild.active_den, None);
        assert_eq!(g.den_state(0), Some(DenState::Secured));
        assert_eq!(g.raid_chance(None), chance);
    }

    #[test]
    fn rescue_guidance_and_interaction_follow_the_lioness() {
        let mut g = Game::new(1);
        g.chapter = 12;
        let site = LOOKOUT + V2::new(-11., -14.);
        g.start_encounter(EncounterKind::Rescue, site, &world());
        let pos = site + V2::new(9., 0.);
        g.wild.rescue_lioness.as_mut().unwrap().pos = pos;
        g.animals.retain(|a| !encounter_animal(a));
        g.player.pos = site;
        assert_eq!(g.purple_target(), Some(pos));
        assert!(g.wild_context().is_none());
        g.player.pos = pos;
        assert!(g.resolve_wild_encounter());
    }
    #[test]
    fn camp_raid_timer_triggers_away_from_camp_and_survives_reload() {
        let w = world();
        let mut g = Game::new(1);
        g.chapter = 24;
        g.story.chapter = 24;
        g.territories = [true; 3];
        g.wild.dens_seen = [true; 3];
        g.wild.secured = [true; 3];
        g.wild.next_event = 600.;
        g.player.pos = CAMP + V2::new(0., 40.);
        g.pride.stores = 12;
        g.wild.raid_timer = 0.1;
        g.update_wild(0.05, &w);
        assert!(g.wild.encounter.is_none());
        assert!((g.wild.raid_timer - 0.05).abs() < 0.001);
        let mut g = crate::save::SaveData::decode(
            &serde_json::to_vec(&crate::save::SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap()
        .game
        .unwrap();
        assert!((g.wild.raid_timer - 0.05).abs() < 0.001);
        g.rng = (1..).find(|r| Rng(*r).next_u32() % 100 == 0).unwrap();
        g.update_wild(0.05, &w);
        assert_eq!(g.wild.raid_timer, RAID_INTERVAL);
        assert_eq!(g.wild.encounter.as_ref().unwrap().kind, EncounterKind::Raid);
        assert_eq!(g.wild.encounter.as_ref().unwrap().seconds, 180.);
        g.update_wild(1., &w);
        assert_eq!(g.wild.encounter.as_ref().unwrap().seconds, 179.);
        let value = serde_json::to_value(&g).unwrap();
        assert!(value.get("day").is_none() && value.get("time").is_none());
        let mut legacy = serde_json::to_value(Wild::default()).unwrap();
        legacy.as_object_mut().unwrap().remove("raid_timer");
        assert_eq!(
            serde_json::from_value::<Wild>(legacy).unwrap().raid_timer,
            RAID_INTERVAL / 2.
        );
    }
    #[test]
    fn southern_dens_leave_mainline_routes_outside_guard_pursuit() {
        let w = World::new();
        let routes = [
            (CAMP, STONES[0]),
            (CAMP, crate::campaign::FORD_PATH),
            (crate::campaign::FORD_PATH, NACRE_FORD),
            (NACRE_FORD, STONES[1]),
            (STONES[1], MIGRATION_HUNT),
            (MIGRATION_HUNT, HERD_TRACKS[0]),
            (PAINTED_STONES, NARA_SHADE),
            (NARA_SHADE, WEST_BOUNDARY),
            (WEST_BOUNDARY, DRY_POOL_BANK),
            (DRY_POOL_BANK, STONES[1]),
            (PAINTED_STONES, SPRING_BANK),
            (SPRING_BANK, THORN_HUNT_GROUND),
            (SPRING_BANK, RIDGE_RENDEZVOUS),
        ];
        let mut g = Game::new(1);
        g.chapter = 24;
        g.animals.clear();
        g.update_wild(0.05, &w);
        for den in &RIVAL_DENS {
            assert!(den.pos.dist(SPRING) > 80.);
            for yaw in [0., 1.57, 3.14, 4.71] {
                assert!(w.body_clear(den.pos, yaw, Body::LION), "{:?}", den.pos);
            }
        }
        for guard in g.animals.iter().filter(|a| (200..230).contains(&a.id)) {
            assert!(w.body_clear(guard.home, guard.yaw, guard.species.body()));
            for (a, b) in routes {
                let steps = ((b - a).len() * 4.).ceil() as usize;
                for step in 0..=steps {
                    let p = a + (b - a) * (step as f32 / steps as f32);
                    assert!(
                        p.dist(guard.home) > 30.,
                        "route {a:?} → {b:?}: {:?}",
                        guard.home
                    );
                }
            }
        }
        assert_eq!(RIVAL_DENS[0].pos, THORN_DEN);
    }
    #[test]
    fn thorn_den_and_story_hunting_ground_have_separate_markers() {
        let mut g = Game::new(1);
        let w = World::new();
        for chapter in [8, 14, 15, 16, 17, 18, 24] {
            g.chapter = chapter;
            g.campaign.pact = WaterPact::Undecided;
            g.update_wild(0.05, &w);
            assert_eq!(g.den_pos(0), THORN_DEN);
            g.player.pos = SPRING_BANK;
            assert_eq!(g.danger_den(), None);
            assert_eq!(g.local_den(), None);
        }
        g.chapter = 17;
        g.campaign.pact = WaterPact::Separate;
        g.sync_story();
        assert_eq!(g.den_pos(0), THORN_HUNT_GROUND);
        g.player.pos = THORN_HUNT_GROUND;
        assert_eq!(g.local_den(), Some((0, DenState::Guarded(3))));
        g.player.pos = THORN_DEN;
        assert_eq!(g.local_den(), None);
    }
    #[test]
    fn saved_thorn_residents_walk_home_without_interrupting_spring_scenes() {
        let w = World::new();
        let mut g = Game::new(1);
        g.chapter = 16;
        g.campaign.geography = 3;
        g.wild.dens_seen[0] = true;
        g.wild.next_event = 600.;
        g.wild.raid_timer = 120.;
        g.player.pos = SPRING_BANK;
        g.animals.clear();
        let start = SPRING_BANK + V2::new(3., 0.);
        let mut guard = Animal::new(200, Species::Nomad, start, 0.);
        guard.home = THORN_HUNT_GROUND;
        guard.health = 41.;
        guard.alert = 6.;
        guard.windup = 0.1;
        g.animals.push(guard);
        g.migrate_campaign();
        let guard = &g.animals[0];
        assert_eq!(guard.pos, start);
        assert_eq!(guard.health, 41.);
        assert!(guard.home.dist(THORN_DEN) < 8.);
        assert_eq!(guard.arrival, Some(guard.home));
        assert_eq!((guard.alert, guard.windup, guard.charge), (0., 0., 0.));
        let health = g.player.health;
        let mut previous = start;
        for _ in 0..120 {
            g.update_animals(1. / 30., &w);
            let guard = g.animals.iter().find(|a| a.id == 200).unwrap();
            assert!(guard.pos.dist(previous) < 0.7);
            previous = guard.pos;
        }
        assert!(previous.dist(start) > 1.);
        assert_eq!(g.player.health, health);
        let bytes = serde_json::to_vec(&crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        })
        .unwrap();
        let loaded = crate::save::SaveData::decode(&bytes).unwrap().game.unwrap();
        let guard = loaded.animals.iter().find(|a| a.id == 200).unwrap();
        assert_eq!(guard.pos, previous);
        assert_eq!(guard.health, 41.);
        assert!(guard.home.dist(THORN_DEN) < 8.);
    }
    #[test]
    fn ford_claim_and_southern_reed_claim_are_independent() {
        let w = World::new();
        let mut g = Game::new(1);
        g.chapter = 14;
        g.sync_story();
        g.update_wild(0.05, &w);
        assert_eq!(g.rival_alive(1), 3);
        assert!(crate::campaign::FORD_GUARDS.iter().all(|id| {
            g.animals
                .iter()
                .any(|a| a.id == *id && a.home.dist(PAINTED_STONES) < 8.)
        }));
        for a in &mut g.animals {
            if crate::campaign::FORD_GUARDS.contains(&a.id) {
                a.health = 0.;
                a.corpse = 0.;
            }
        }
        g.sync_story();
        assert_eq!(g.progress(), (3, 3));
        g.animals
            .retain(|a| !crate::campaign::FORD_GUARDS.contains(&a.id));
        g.sync_story();
        assert!(
            !g.animals
                .iter()
                .any(|a| crate::campaign::FORD_GUARDS.contains(&a.id))
        );
        g.player.pos = STONES[1];
        g.chapter = 11;
        g.story.chapter = 11;
        g.campaign.steps = 1;
        g.update(
            0.05,
            Control {
                roar: true,
                ..Control::default()
            },
            &w,
        );
        assert!(g.territories[1]);
        assert!(!g.wild.secured[1]);
        assert_eq!(g.rival_alive(1), 3);
        g.animals.retain(|a| !(210..220).contains(&a.id));
        g.player.pos = REED_DEN;
        assert!(g.secure_local_den());
        assert!(g.wild.secured[1]);
        assert!(g.territories[1]);
    }
    #[test]
    fn unmarked_outposts_repopulate_but_claimed_trails_stay_safe_after_reload() {
        let w = world();
        let mut g = Game::new(1);
        g.chapter = 18;
        g.update(0.05, Control::default(), &w);
        assert_eq!(
            (g.rival_alive(0), g.rival_alive(1), g.rival_alive(2)),
            (2, 3, 3)
        );
        assert_eq!(g.raid_chance(None), 40);
        g.player.pos = RIVAL_DENS[0].pos;
        g.update(
            0.05,
            Control {
                roar: true,
                ..Control::default()
            },
            &w,
        );
        assert!(!g.wild.secured[0]);
        let ids: Vec<_> = g
            .animals
            .iter()
            .enumerate()
            .filter(|(_, a)| (200..210).contains(&a.id))
            .map(|(i, _)| i)
            .collect();
        for i in ids {
            g.hurt_animal(i, 1000.);
        }
        g.update_wild(0.05, &w);
        assert_eq!(g.den_state(0), Some(DenState::Clear));
        assert_eq!(g.raid_chance(None), 30);
        assert!(g.wild.safe_for[0] >= 599.);
        let mut left_unmarked = g.clone();
        left_unmarked.wild.safe_for[0] = 0.01;
        left_unmarked.update_wild(0.05, &w);
        assert_eq!(left_unmarked.rival_alive(0), 0);
        left_unmarked.player.pos = V2::new(50., 30.);
        for a in &mut left_unmarked.animals {
            if (200..210).contains(&a.id) {
                a.corpse = 0.;
            }
        }
        left_unmarked.update_wild(1.01, &w);
        assert_eq!(left_unmarked.rival_alive(0), 2);
        assert_eq!(left_unmarked.raid_chance(None), 40);

        g.player.roar = 0.;
        assert_eq!(g.context().0, "Y  Secure the outpost");
        g.update(
            0.05,
            Control {
                roar: true,
                ..Control::default()
            },
            &w,
        );
        let bytes = serde_json::to_vec(&crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        })
        .unwrap();
        let mut marked = crate::save::SaveData::decode(&bytes).unwrap().game.unwrap();
        marked.player.pos = CAMP;
        marked.update_wild(601., &w);
        assert_eq!(marked.rival_alive(0), 0);
        assert_eq!(marked.den_state(0), Some(DenState::Secured));
        assert_eq!(marked.raid_chance(None), 30);
        assert!(marked.validate());
    }
    #[test]
    fn hyenas_come_even_without_a_hostile_den_but_lions_need_one() {
        let w = world();
        let mut g = Game::new(1);
        g.chapter = 1;
        g.campaign.sisters_joined = true;
        g.pride.stores = 12;
        assert_eq!(g.raid_chance(None), 10);
        assert_eq!(g.raid_chance(Some((3, Duty::Guard))), 4);
        assert_eq!(g.raid_source(0, 10), EncounterKind::Raid);
        g.chapter = 6;
        g.update_wild(0.05, &w);
        assert!(g.wild.dens_seen[0]);
        assert_eq!(g.raid_chance(None), 20);
        assert_eq!(g.raid_source(9, 20), EncounterKind::Raid);
        assert_eq!(g.raid_source(10, 20), EncounterKind::LionRaid);
    }
    #[test]
    fn each_hostile_outpost_contributes_to_risk_but_an_ally_never_does() {
        let w = world();
        let mut g = Game::new(1);
        g.chapter = 24;
        g.campaign.sisters_joined = true;
        g.campaign.pact = WaterPact::Shared;
        g.pride.stores = 12;
        g.update_wild(0.05, &w);
        assert_eq!(g.den_state(0), Some(DenState::Ally));
        assert_eq!(g.raid_chance(None), 30);
        assert_eq!(g.raid_chance(Some((3, Duty::Guard))), 10);
        g.player.pos = RIVAL_DENS[0].pos;
        assert!(!g.secure_local_den());
        g.animals.retain(|a| !(220..230).contains(&a.id));
        g.update_wild(0.05, &w);
        assert_eq!(g.raid_chance(None), 20);
        assert_eq!(g.raid_chance(Some((3, Duty::Guard))), 7);
        g.animals.retain(|a| !(210..220).contains(&a.id));
        assert_eq!(g.raid_chance(None), 10);
        assert_eq!(g.raid_chance(Some((3, Duty::Guard))), 4);
    }
    #[test]
    fn thorn_alliance_stops_existing_guards_and_leaves_ash_hostile_after_reload() {
        let w = world();
        let mut g = Game::new(1);
        g.chapter = 24;
        g.campaign.pact = WaterPact::Shared;
        g.player.pos = THORN_HUNT_GROUND;
        g.animals.clear();
        let mut guard = Animal::new(200, Species::Nomad, g.player.pos + V2::new(2., 0.), 0.);
        guard.alert = 1.;
        guard.windup = 0.1;
        g.animals.push(guard);
        let mut g = crate::save::SaveData::decode(
            &serde_json::to_vec(&crate::save::SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap()
        .game
        .unwrap();
        let health = g.player.health;
        for _ in 0..90 {
            g.update(1. / 30., Control::default(), &w);
        }
        assert_eq!(g.player.health, health);
        assert_eq!(g.den_state(0), Some(DenState::Ally));
        assert!(matches!(g.den_state(2), Some(DenState::Guarded(_))));
        let guard = g.animals.iter().find(|a| a.id == 200).unwrap();
        assert_eq!((guard.alert, guard.windup, guard.charge), (0., 0., 0.));
    }
    #[test]
    fn wounded_encounter_predators_count_as_defeated_before_they_leave_view() {
        for kind in [
            EncounterKind::Rescue,
            EncounterKind::Carcass,
            EncounterKind::Raid,
            EncounterKind::LionRaid,
        ] {
            let w = world();
            let mut g = Game::new(1);
            g.chapter = 8;
            g.update_wild(0.05, &w);
            g.start_encounter(kind, DISCOVERIES[2].0, &w);
            g.player.pos = g.wild.encounter.as_ref().unwrap().pos;
            if let Some(a) = &mut g.wild.rescue_lioness {
                a.pos = g.player.pos;
            }
            for a in &mut g.animals {
                if encounter_animal(a) {
                    a.health = 28.;
                    a.pos = g.player.pos + V2::new(3., 0.);
                    a.arrival = None;
                }
            }
            assert!(g.encounter_alive() > 0);
            g.scatter_wounded_predators_in(&w);
            assert_eq!(g.encounter_alive(), 0);
            assert!(
                g.animals.iter().filter(|a| encounter_animal(a)).all(|a| {
                    a.alive() && a.departure.is_some() && a.pos.dist(g.player.pos) < 16.
                })
            );
            let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            if kind.raid() {
                g.update_wild(0.05, &w);
            } else {
                assert!(g.resolve_wild_encounter());
            }
            assert_eq!(g.wild.completed, 1, "{kind:?}");
            let xp = g.player.xp;
            let hunts = g.stats.hunts;
            g.scatter_wounded_predators_in(&w);
            assert!(!g.resolve_wild_encounter());
            assert_eq!(
                (g.wild.completed, g.player.xp, g.stats.hunts),
                (1, xp, hunts)
            );
        }
    }

    #[test]
    fn clearing_an_encounter_pays_once() {
        for kind in [
            EncounterKind::Rescue,
            EncounterKind::Carcass,
            EncounterKind::Raid,
        ] {
            let mut g = Game::new(1);
            g.chapter = 8;
            g.update_wild(0.05, &world());
            let pos = DISCOVERIES[2].0;
            g.start_encounter(kind, pos, &world());
            g.player.pos = pos;
            if let Some(a) = &mut g.wild.rescue_lioness {
                a.pos = pos;
            }
            assert!(!g.resolve_wild_encounter());
            let ids: Vec<_> = g
                .animals
                .iter()
                .enumerate()
                .filter(|(_, a)| a.id >= 300)
                .map(|(i, _)| i)
                .collect();
            for i in ids {
                g.hurt_animal(i, 1000.);
            }
            let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            if kind.raid() {
                g.update_wild(0.05, &world());
            } else {
                assert!(g.resolve_wild_encounter());
            }
            assert_eq!(g.wild.completed, 1);
            assert_eq!(
                g.pride.stores,
                if kind == EncounterKind::Carcass { 3 } else { 0 }
            );
            assert!(!g.resolve_wild_encounter());
            assert!(g.validate());
        }
    }
    #[test]
    fn rescue_can_be_reached_by_stealth_but_not_when_spotted() {
        let w = World::new();
        let mut g = Game::new(1);
        g.chapter = 12;
        let site = LOOKOUT + V2::new(-11., -14.);
        g.start_encounter(EncounterKind::Rescue, site, &w);
        g.player.pos = g.wild.encounter.as_ref().unwrap().pos;
        g.wild.rescue_lioness.as_mut().unwrap().pos = g.player.pos;
        g.pride.stores = 1;
        assert_eq!(g.encounter_alive(), 2);
        assert!(g.wild_blocked_hint().is_some());
        g.interact();
        assert_eq!(g.pride.stores, 1, "failed rescue must not spend a meal");
        g.player.stalking = true;
        let guard = g.animals.iter_mut().find(|a| a.id == 300).unwrap();
        guard.alert = 2.;
        assert!(!g.resolve_wild_encounter());
        let guard = g.animals.iter_mut().find(|a| a.id == 300).unwrap();
        guard.alert = 0.;
        assert!(g.resolve_wild_encounter());
        assert_eq!(g.wild.completed, 1);
        assert_eq!(g.stats.hunts, 0);
        assert!(!g.resolve_wild_encounter());
    }
    #[test]
    fn won_carcass_stays_ready_nearby_and_awards_food_that_fits() {
        let w = world();
        let mut g = Game::new(1);
        g.chapter = 12;
        let site = LOOKOUT + V2::new(-11., -14.);
        g.start_encounter(EncounterKind::Carcass, site, &w);
        g.player.pos = g.wild.encounter.as_ref().unwrap().pos;
        g.wild.encounter.as_mut().unwrap().seconds = 0.01;
        g.animals.retain(|a| a.id < 300);
        g.update_wild(0.05, &w);
        assert!(g.wild.encounter.is_some());
        assert_eq!(g.wild.failed, 0);
        for space in [1, 0] {
            let mut game = g.clone();
            game.pride.stores = game.food_capacity() - space;
            let before = game.stats.food;
            assert!(game.resolve_wild_encounter());
            assert_eq!(game.pride.stores, game.food_capacity());
            assert_eq!(game.stats.food - before, space);
            assert_eq!(game.wild.completed, 1);
            assert!(!game.resolve_wild_encounter());
        }
        g.player.pos = CAMP;
        g.update_wild(0.05, &w);
        assert!(
            g.wild.encounter.is_none(),
            "walking away ends the local task"
        );
    }
    #[test]
    fn leaving_a_contested_carcass_keeps_the_ridge_meeting_safe() {
        let w = world();
        let mut g = Game::default();
        g.chapter = 20;
        g.territories = [true; 3];
        g.player.health = 24.;
        g.player.hunger = 64.;
        g.pride.stores = 14;
        g.wild.secured = [true; 3];
        g.wild.dens_seen = [true; 3];
        g.animals.clear();
        g.start_encounter(EncounterKind::Carcass, STONES[2] + V2::new(8., 0.), &w);
        let site = g.wild.encounter.as_ref().unwrap().pos;
        g.player.pos = RIDGE_RENDEZVOUS + V2::new(5.5, 1.5);
        g.animals[0].pos = g.player.pos + V2::new(1., 5.);
        g.animals[0].arrival = None;
        g.animals[0].alert = 5.;
        let before = g.animals[0].pos.dist(site);
        for _ in 0..180 {
            g.update(1. / 60., Control::default(), &w);
        }
        assert_eq!(g.player.health, 24.);
        assert_eq!(g.objective_pos(), crate::final_hunt::EMPTY_HUNT_SITES[0]);
        assert!(g.animals[0].departure.is_some() || g.animals[0].pos.dist(site) <= before - 8.);
        assert!(g.animals.iter().all(|a| a.alive() && a.alert == 0.));
        assert_eq!(g.encounter_alive(), 2);
    }
    #[test]
    fn event_expiry_and_generation_are_bounded_and_saveable() {
        let mut g = Game::new(1);
        g.chapter = 15;
        g.player.pos = LOOKOUT + V2::new(-11., -14.);
        g.wild.next_event = 0.;
        g.update(0.05, Control::default(), &world());
        assert!(g.wild.encounter.is_some());
        let e = g.wild.encounter.as_mut().unwrap();
        assert!(e.pos.dist(g.player.pos) <= FIELD_TASK_ENTER);
        e.kind = EncounterKind::Raid;
        e.seconds = 0.01;
        g.pride.stores = 1;
        g.update_wild(0.05, &world());
        assert_eq!(g.pride.stores, 0);
        assert_eq!(g.wild.failed, 1);
        assert_eq!(g.encounter_alive(), 0);
        assert!(g.wild.next_event > 0. && g.animals.len() <= 60 && g.validate());
    }
    #[test]
    fn supplies_have_costs_and_levels_do_not_heal() {
        let mut g = Game::new(1);
        g.player.pos = CAMP;
        g.player.health = 20.;
        g.gain_xp(200);
        assert_eq!(g.player.health, 20.);
        g.pride.stores = 4;
        assert!(g.eat());
        assert!(!g.eat());
        assert_eq!(g.pride.stores, 3);
        g.pride.recruited = true;
        g.pride.cub = true;
        g.campaign.supply_cost = 0.99999;
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 2);
    }
    #[test]
    fn camp_guards_fight_raiders_without_the_player_and_resume_after_loading() {
        let terrain = World::new();
        for member in 0..4 {
            for player in [CAMP, V2::new(48., 40.)] {
                let mut g = Game::new(1);
                g.chapter = 24;
                g.campaign.nara_joined = true;
                g.campaign.sisters_joined = true;
                g.pride.recruited = true;
                g.pride.stores = 30;
                g.player.hunger = 100.;
                g.player.pos = player;
                g.player.skills[2] = 3;
                g.player.health = g.player.max_health();
                g.wild.secured = [true; 3];
                g.wild.raid_timer = 360.;
                assert!(g.assign_duty(member, Duty::Guard));
                g.pride.pos = CAMP + V2::new(-3., -8.);
                for guard in &mut g.pride.companions {
                    guard.pos = CAMP + V2::new(4., -8.);
                    guard.health = 156.;
                }
                g.pride.health = 156.;
                g.animals.clear();
                g.start_encounter(EncounterKind::Raid, CAMP + V2::new(0., -24.), &terrain);
                g.wild.raid_checked = true;
                let initial = g.animals.iter().map(|a| a.health).sum::<f32>();
                let mut lowest_health: f32 = 156.;
                for _ in 0..600 {
                    g.update(0.05, Control::default(), &terrain);
                    lowest_health = lowest_health.min(if member == 0 {
                        g.pride.health
                    } else {
                        g.pride.companions[member - 1].health
                    });
                }
                let remaining = g
                    .animals
                    .iter()
                    .filter(|a| encounter_animal(a))
                    .map(|a| a.health)
                    .sum::<f32>();
                assert!(remaining < initial, "member {member}, player {player:?}");
                assert!(lowest_health < 156., "raiders must strike the defender");
                let mut loaded: Game =
                    serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
                assert_eq!(loaded.duty(member), Duty::Guard);
                for _ in 0..3600 {
                    loaded.update(0.05, Control::default(), &terrain);
                    if loaded.wild.encounter.is_none() {
                        break;
                    }
                }
                assert!(
                    loaded.wild.encounter.is_none(),
                    "member {member}, player {player:?}, retreat {:?}, remaining {:?}, completed {}, failed {}",
                    loaded.retreat,
                    loaded.wild.encounter,
                    loaded.wild.completed,
                    loaded.wild.failed
                );
                assert_eq!(loaded.wild.completed + loaded.wild.failed, 1);
                assert_eq!(loaded.duty(member), Duty::Guard);
                assert!(loaded.food_today().lost <= 2);
                loaded.wild.next_event = 600.;
                for _ in 0..200 {
                    loaded.update(0.05, Control::default(), &terrain);
                }
                let (pos, health, post) = if member == 0 {
                    (
                        loaded.pride.pos,
                        loaded.pride.health,
                        CAMP + V2::new(-3., -8.),
                    )
                } else {
                    let guard = &loaded.pride.companions[member - 1];
                    (guard.pos, guard.health, CAMP + V2::new(4., -8.))
                };
                assert!(
                    pos.dist(CAMP + V2::new(0., -8.)) < 8. && health > 10.,
                    "{pos:?}, {post:?}"
                );
                if player != CAMP {
                    assert_eq!(loaded.player.health, loaded.player.max_health());
                    assert_eq!(loaded.player.pos, player);
                }
            }
        }
    }

    #[test]
    fn a_guard_needs_food_and_recovery_before_fighting_a_remote_raid() {
        let terrain = World::new();
        for (food, health) in [(0, 120.), (20, 10.)] {
            let mut g = Game::new(1);
            g.chapter = 24;
            g.campaign.sisters_joined = true;
            g.pride.recruited = true;
            g.pride.stores = food;
            g.player.hunger = 100.;
            g.player.pos = V2::new(48., 40.);
            g.wild.secured = [true; 3];
            assert!(g.assign_duty(3, Duty::Guard));
            g.pride.companions[2].health = health;
            g.pride.companions[2].pos = CAMP + V2::new(4., -8.);
            g.animals.clear();
            g.start_encounter(EncounterKind::Raid, CAMP + V2::new(0., -24.), &terrain);
            assert!(g.raid_defender().is_none());
            for _ in 0..200 {
                let can_defend = g.raid_defender().is_some();
                let before = g.animals.iter().map(|a| a.health).sum::<f32>();
                g.update(0.05, Control::default(), &terrain);
                let after = g.animals.iter().map(|a| a.health).sum::<f32>();
                if after < before {
                    assert!(can_defend || g.raid_defender().is_some());
                    assert!(g.pride.companions[2].health > 10.);
                    assert!(g.pride.stores > 0);
                }
            }
            assert!(
                food > 0
                    || g.animals
                        .iter()
                        .filter(|a| a.species == Species::Hyena)
                        .all(|a| a.health == Species::Hyena.health())
            );
            assert_eq!(g.duty(3), Duty::Guard);
        }
    }

    #[test]
    fn guard_changes_the_daily_raid_roll_without_changing_the_loss() {
        let w = world();
        let mut g = Game::new(1);
        g.chapter = 24;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.pride.recruited = true;
        g.pride.cub = true;
        g.pride.stores = 12;
        assert_eq!(g.raid_chance(None), 10);
        g.update_wild(0.05, &w); // Populate the hostile dens.
        assert_eq!(g.raid_chance(None), 40);
        assert_eq!(g.raid_chance(Some((3, Duty::Guard))), 14);
        let mut hungry = g.clone();
        assert!(hungry.assign_duty(3, Duty::Guard));
        hungry.pride.stores = 0;
        assert_eq!(hungry.raid_chance(None), 40);
        hungry.collect_food(1);
        assert_eq!(hungry.raid_chance(None), 14);
        let seed = |target| (1..).find(|r| Rng(*r).next_u32() % 100 == target).unwrap();
        assert_eq!(g.raid_source(0, 40), EncounterKind::Raid);
        assert_eq!(g.raid_source(20, 40), EncounterKind::LionRaid);
        assert_eq!(g.raid_source(3, 14), EncounterKind::Raid);
        g.start_encounter(EncounterKind::LionRaid, CAMP + V2::new(0., -24.), &w);
        assert!(
            g.animals
                .iter()
                .filter(|a| a.id >= 300)
                .all(|a| a.species == Species::Nomad)
        );
        let mut repelled = g.clone();
        for i in 0..repelled.animals.len() {
            if repelled.animals[i].id >= 300 {
                repelled.hurt_animal(i, 1000.);
            }
        }
        repelled.update_wild(0.05, &w);
        assert!(repelled.wild.encounter.is_none());
        assert_eq!(repelled.pride.stores, 12);
        assert_eq!(repelled.wild.completed, 1);
        g.wild.encounter.as_mut().unwrap().seconds = 0.01;
        g.update_wild(0.05, &w);
        assert_eq!(g.pride.stores, 10);
        assert_eq!((g.food_today().opening, g.food_today().lost), (12, 2));
        let mut saved: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        saved.rng = seed(0);
        saved.update_wild(0.05, &w);
        assert!(saved.wild.encounter.is_none());
        saved.player.pos = CAMP + V2::new(0., 40.);
        saved.update_wild(0.05, &w);
        assert!(saved.wild.raid_timer > 0.);
        saved.wild.raid_timer = 0.;
        assert!(saved.assign_duty(3, Duty::Guard));
        saved.rng = seed(2);
        saved.update_wild(0.05, &w);
        assert_eq!(
            saved.wild.encounter.as_ref().unwrap().kind,
            EncounterKind::Raid
        );
        saved.wild.encounter.as_mut().unwrap().seconds = 0.01;
        saved.update_wild(0.05, &w);
        assert_eq!(saved.pride.stores, 8);
    }
}
