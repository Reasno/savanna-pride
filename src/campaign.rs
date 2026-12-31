use crate::mainline::{SENA_MEAL_HOLD, SENA_MEAL_ID, SENA_MEAL_SITE, VICTORY_HOLD};
use crate::{content::*, food::FoodOut, game::*, math::V2, world::*};
use serde::{Deserialize, Serialize};

pub const EAST_GATE: f32 = 31.;
pub const SOUTH_SLOPE: f32 = -34.;
pub const NORTH_GATE: f32 = -57.;
pub const OPEN_EAST: usize = 6;
pub const OPEN_SLOPE: usize = 8;
pub const OPEN_NORTH: usize = 15;
pub const CUB_RESCUE_CHAPTER: usize = 6;
pub(crate) const CUB_PURSUERS: [u32; 2] = [4, 5];
pub(crate) const CUB_RESCUE_REACH: f32 = 6.;
pub(crate) const CUB_CHASE_LIMIT: f32 = 21.;
pub const BOSS_CHAPTER: usize = 21;
pub(crate) const AMBUSH_ID: u32 = 103;
pub(crate) const AMBUSH_ESCAPE_RADIUS: f32 = 14.;
pub(crate) const AMBUSH_HUNT_RADIUS: f32 = 18.;
pub(crate) const AMBUSH_LEAVE_RADIUS: f32 = 24.;
pub(crate) const AMBUSH_ZEBRA: V2 = V2::new(-32., 9.);
#[cfg(test)]
pub(crate) const AMBUSH_APPROACH: V2 = V2::new(-30., -7.);
pub(crate) const AMBUSH_SWEEP: V2 = V2::new(-38., 3.);
pub(crate) const AMBUSH_FLANK: V2 = V2::new(-36., 15.);
const SUNGRASS_GUARD: u32 = 105;
pub const HERD_ID: u32 = 118;
pub const REUNION_SISTERS: [u32; 2] = [154, 155];
pub(crate) const REUNION_RETREAT_HEALTH: f32 = 32.;
const THORN_GUARD: u32 = 120;
pub const THORN_GUARDS: [u32; 3] = [120, 121, 122];
pub const BORDER_CLAIM_RADIUS: f32 = 6.;
pub(crate) const FORD_GUARDS: [u32; 3] = [160, 161, 162];
pub(crate) const SPRING_ZEBRA: V2 = V2::new(SPRING.x + 8., SPRING.z + 13.);
const SPRING_GUARDS: [(u32, V2); 2] = [
    (140, V2::new(SPRING_BANK.x, SPRING_BANK.z - 4.)),
    (141, V2::new(SPRING_BANK.x, SPRING_BANK.z + 4.)),
];
const SPRING_HUNT: [(u32, V2); 1] = [(AMBUSH_ID, SPRING_ZEBRA)];
const FEEDING_INTERVAL: f64 = 720.;
pub const CAMP_APPROACH: V2 = V2::new(0., 4.);
pub const EAST_BANK_TRAIL: [V2; 3] = [
    V2::new(STONES[0].x + 3.5, STONES[0].z - 3.),
    V2::new(EAST_GATE, 20.),
    V2::new(WATER.x - 5., WATER.z + 11.),
];
pub const FORD_PATH: V2 = V2::new(18., 11.);
pub const CUB_PATH: [V2; 3] = [V2::new(-19., -39.), LOOKOUT, CAMP_APPROACH];
pub const HERD_START: V2 = V2::new(SPRING.x + 9., SPRING.z + 2.);
pub const EAST_WATER_TRAIL: [V2; 3] = [
    SPRING_BANK,
    V2::new(SPRING.x + 8., SPRING.z + 7.),
    SIDE_SPRING,
];
pub const SPRING_NORTH_APPROACH: V2 = V2::new(SPRING.x + 10., SPRING.z - 9.);
const HERD_WALK_MAX: f32 = 4.7;
const GUIDE_RANGE: f32 = 18.;

#[derive(Clone, Copy)]
pub(crate) enum CubRescue {
    Approach,
    Stalk,
    Spotted,
    Ready,
}

impl CubRescue {
    pub(crate) fn prompt(self) -> Text {
        match self {
            Self::Approach => Text("Follow the pawprints", "沿小爪印前进"),
            Self::Stalk => Text("@l2@ · Stalk toward the cub", "按住 @l2@ 潜行靠近幼狮"),
            Self::Spotted => Text(
                "Spotted · Fall back or fight",
                "被发现 · 退回水边或击退追兵",
            ),
            Self::Ready => Text("@x@  Rescue the cub", "@x@  救援幼狮"),
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaterPact {
    #[default]
    Undecided,
    Shared,
    Separate,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum HuntTarget {
    Undecided,
    #[default]
    Elephant,
    Giraffe,
}
impl WaterPact {
    pub fn preview(self) -> Text {
        match self {
            Self::Shared => Text("Share the spring · Ally", "泉边共饮 · 结盟"),
            Self::Separate => Text(
                "Claim hunting ground · Guard fight, +8 food",
                "独占猎场 · 战守卫，胜利+8份",
            ),
            Self::Undecided => Text("Choose a water agreement", "选择用水协议"),
        }
    }
}

pub(crate) fn herd_rear_zone(player: V2, zebra: V2) -> bool {
    let rear = zebra - player;
    (2.9..=7.4).contains(&rear.len()) && rear.unit().dot((HERD_BEND - zebra).unit()) >= 0.52
}

pub(crate) fn herd_can_advance(player: &Player, zebra: V2) -> bool {
    herd_rear_zone(player.pos, zebra) && player.speed <= HERD_WALK_MAX && player.attack == 0.
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Campaign {
    pub active: bool,
    pub site: u8,
    pub flagged: bool,
    pub pact: WaterPact,
    pub hunt_target: HuntTarget,
    pub supply_cost: f64,
    pub cub_food_clock: f64,
    pub meals: u32,
    pub guide: V2,
    #[serde(skip)]
    pub guide_navigation: Navigation,
    pub scenes_seen: u32,
    pub screenplay: u8,
    pub outline: u8,
    pub geography: u8,
    pub steps: u32,
    pub sena_drink_clock: f32,
    pub group_drink_clock: f32,
    pub spring_standoff_clock: f32,
    pub mainline_hold: f32,
    pub reunion_retreat: u8,
    pub instinct: Instinct,
    pub instinct_performance: f32,
    pub instinct_camp_seen: u8,
    pub instinct_camp_remaining: f32,
    pub nara_joined: bool,
    pub sisters_joined: bool,
    pub food_mission: Option<u8>,
    pub food_missions_done: u8,
    pub raid_started: bool,
    pub raid_done: bool,
    pub raid_loss: u32,
    pub raid_time: f32,
    pub food_stolen: bool,
    pub stolen_food: u32,
    pub absent_prey: Vec<Animal>,
    pub seasonal_prey: Vec<Animal>,
    pub thorn_defeated: u8,
    pub searches: u8,
    pub search_clock: f32,
    pub final_chase: u8,
    pub final_kill_clock: f32,
    pub return_talks: u8,
    pub return_speaker: Option<u8>,
    pub return_talk_clock: f32,
    pub growth_hint: bool,
    pub pride_hint: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Instinct {
    #[default]
    Undecided,
    Restraint,
    Threat,
}

#[derive(Clone, Copy)]
pub struct Access {
    pub east: f32,
    pub north: f32,
}
const EAST_RIDGE_POINTS: usize = 79;
const NORTH_RIDGE_POINTS: usize = 87;

fn east_ridge_profile(z: f32) -> f32 {
    EAST_GATE
        - 0.7
        - (0.5 + 0.5 * (z * 0.105 + 0.6).sin()) * 2.4
        - (0.5 + 0.5 * (z * 0.041 - 1.2).sin()) * 1.2
}

fn north_ridge_profile(x: f32, base: f32) -> f32 {
    let bend = 0.6
        + (0.5 + 0.5 * (x * 0.112 + base * 0.09).sin()) * 2.5
        + (0.5 + 0.5 * (x * 0.049 + 0.8).sin()) * 1.1;
    // The cub's ravine retains its approach and guard positions.
    let ravine = if base == SOUTH_SLOPE {
        ((x - CUB.x).abs() / 14.).clamp(0., 1.)
    } else {
        1.
    };
    base + bend * ravine
}

fn ridge_corner(base: f32) -> V2 {
    let mut p = V2::new(EAST_GATE, base);
    for _ in 0..6 {
        p = V2::new(east_ridge_profile(p.z), north_ridge_profile(p.x, base));
    }
    p + V2::new(-6., 6.)
}

fn east_ridge() -> &'static [V2; EAST_RIDGE_POINTS] {
    static RIDGE: std::sync::OnceLock<[V2; EAST_RIDGE_POINTS]> = std::sync::OnceLock::new();
    RIDGE.get_or_init(|| {
        let corner = ridge_corner(SOUTH_SLOPE);
        std::array::from_fn(|i| {
            let z =
                PLAY_Z_NEG + (PLAY_Z_POS - PLAY_Z_NEG) * i as f32 / (EAST_RIDGE_POINTS - 1) as f32;
            let mut x = east_ridge_profile(z);
            if (corner.z - 6.0..corner.z).contains(&z) {
                x = x.min(corner.x + (36. - (z - corner.z).powi(2)).max(0.).sqrt());
            }
            V2::new(x, z)
        })
    })
}

fn north_ridge(base: f32, east_locked: bool) -> &'static [V2; NORTH_RIDGE_POINTS] {
    static SOUTH: std::sync::OnceLock<[V2; NORTH_RIDGE_POINTS]> = std::sync::OnceLock::new();
    static SOUTH_CORNER: std::sync::OnceLock<[V2; NORTH_RIDGE_POINTS]> = std::sync::OnceLock::new();
    static NORTH: std::sync::OnceLock<[V2; NORTH_RIDGE_POINTS]> = std::sync::OnceLock::new();
    let store = if base == NORTH_GATE {
        &NORTH
    } else if east_locked {
        &SOUTH_CORNER
    } else {
        &SOUTH
    };
    store.get_or_init(|| {
        let corner = ridge_corner(base);
        std::array::from_fn(|i| {
            let x = -PLAY_X + 2. * PLAY_X * i as f32 / (NORTH_RIDGE_POINTS - 1) as f32;
            let mut z = north_ridge_profile(x, base);
            if east_locked && (corner.x..corner.x + 6.).contains(&x) {
                z = z.max(corner.z - (36. - (x - corner.x).powi(2)).max(0.).sqrt());
            }
            V2::new(x, z)
        })
    })
}

fn ridge_value(points: &[V2], coordinate: f32, east: bool) -> f32 {
    let parallel = |p: V2| if east { p.z } else { p.x };
    let index = ((coordinate - parallel(points[0]))
        / (parallel(points[points.len() - 1]) - parallel(points[0]))
        * (points.len() - 1) as f32)
        .clamp(0., (points.len() - 1) as f32);
    let low = index.floor() as usize;
    let high = (low + 1).min(points.len() - 1);
    let p = points[low] + (points[high] - points[low]) * (index - low as f32);
    if east { p.x } else { p.z }
}

impl Access {
    pub const FULL: Self = Self {
        east: PLAY_X,
        north: PLAY_Z_NEG,
    };
    pub fn for_chapter(_chapter: usize) -> Self {
        Self::FULL
    }
    pub fn contains(self, p: V2) -> bool {
        p.x <= self.east_at(p.z) + 0.001 && p.z >= self.north_at(p.x) - 0.001
    }
    pub fn ridges(self) -> [Option<&'static [V2]>; 2] {
        [
            if self.east < PLAY_X {
                Some(east_ridge().as_slice())
            } else {
                None
            },
            if self.north > PLAY_Z_NEG {
                Some(north_ridge(self.north, self.east < PLAY_X).as_slice())
            } else {
                None
            },
        ]
    }
    pub fn east_at(self, z: f32) -> f32 {
        if self.east < PLAY_X {
            ridge_value(east_ridge(), z, true)
        } else {
            PLAY_X
        }
    }
    pub fn north_at(self, x: f32) -> f32 {
        if self.north > PLAY_Z_NEG {
            ridge_value(north_ridge(self.north, self.east < PLAY_X), x, false)
        } else {
            PLAY_Z_NEG
        }
    }
    fn body_limits(self, p: V2, lo: V2, hi: V2) -> (f32, f32) {
        let mut east = self.east_at(p.z + lo.z).min(self.east_at(p.z + hi.z));
        let mut north = self.north_at(p.x + lo.x).max(self.north_at(p.x + hi.x));
        for (i, ridge) in self.ridges().into_iter().enumerate() {
            let Some(ridge) = ridge else {
                continue;
            };
            let (low, high, origin, span) = if i == 0 {
                (p.z + lo.z, p.z + hi.z, PLAY_Z_NEG, PLAY_Z_POS - PLAY_Z_NEG)
            } else {
                (p.x + lo.x, p.x + hi.x, -PLAY_X, 2. * PLAY_X)
            };
            let first = (((low - origin) / span) * (ridge.len() - 1) as f32)
                .ceil()
                .max(0.) as usize;
            let last = ((((high - origin) / span) * (ridge.len() - 1) as f32).floor() as isize)
                .min(ridge.len() as isize - 1);
            if last < first as isize {
                continue;
            }
            for point in &ridge[first..=last as usize] {
                if i == 0 {
                    east = east.min(point.x);
                } else {
                    north = north.max(point.z);
                }
            }
        }
        (east, north)
    }
    pub(crate) fn body_clear(self, p: V2, yaw: f32, body: Body) -> bool {
        if self.east == PLAY_X && self.north == PLAY_Z_NEG {
            return true;
        }
        let (lo, hi) = body.extents(yaw);
        let (east, north) = self.body_limits(p, lo, hi);
        p.x + hi.x <= east + 0.001 && p.z + lo.z >= north - 0.001
    }
    pub(crate) fn constrain_body(self, mut p: V2, yaw: f32, body: Body) -> V2 {
        if self.east == PLAY_X && self.north == PLAY_Z_NEG {
            return p;
        }
        let (lo, hi) = body.extents(yaw);
        for _ in 0..8 {
            let before = p;
            let (east, north) = self.body_limits(p, lo, hi);
            p.x = p.x.min(east - hi.x);
            p.z = p.z.max(north - lo.z);
            if p.dist(before) < 0.0001 {
                break;
            }
        }
        p
    }
    pub fn ridge_segments(self) -> Vec<(V2, V2)> {
        let mut segments = Vec::new();
        for (i, ridge) in self.ridges().into_iter().enumerate() {
            let Some(ridge) = ridge else {
                continue;
            };
            let inward = if i == 0 {
                V2::new(-0.02, 0.)
            } else {
                V2::new(0., 0.02)
            };
            for pair in ridge.windows(2) {
                let [a, b] = [pair[0], pair[1]];
                let [inside_a, inside_b] = [self.contains(a + inward), self.contains(b + inward)];
                if !inside_a && !inside_b {
                    continue;
                }
                if inside_a == inside_b {
                    segments.push((a, b));
                    continue;
                }
                let mut low = 0.;
                let mut high = 1.;
                for _ in 0..12 {
                    let mid = (low + high) * 0.5;
                    if self.contains(a + (b - a) * mid + inward) == inside_a {
                        low = mid;
                    } else {
                        high = mid;
                    }
                }
                let edge = a + (b - a) * ((low + high) * 0.5);
                segments.push(if inside_a { (a, edge) } else { (edge, b) });
            }
        }
        segments
    }
    pub fn camera_clear(self, world: &World, p: V2, y: f32) -> bool {
        self.body_clear(
            p,
            0.,
            Body {
                back: 0.,
                front: 0.,
                radius: 0.3,
            },
        ) && !world.camera_blocked(p, y)
    }
    pub(crate) fn separate_body(self, world: &World, from: V2, yaw: f32, to: V2, body: Body) -> V2 {
        let to = from + (to - from).unit() * from.dist(to).min(0.03);
        let p = world.resolve_body_with_limits(to, yaw, body, self.east, self.north);
        if p.dist(from) <= 0.031 && self.body_clear(p, yaw, body) && world.body_clear(p, yaw, body)
        {
            p
        } else {
            from
        }
    }
    pub fn move_body(
        self,
        world: &World,
        from: V2,
        yaw: f32,
        to: V2,
        facing: f32,
        b: Body,
    ) -> (V2, f32) {
        world.move_body_with_limits(from, yaw, to, facing, b, self)
    }
}

impl Campaign {
    pub fn valid(&self) -> bool {
        self.site <= 4
            && (0.0..=3.2).contains(&self.instinct_performance)
            && self.instinct_camp_seen < 8
            && (0.0..=12.0).contains(&self.instinct_camp_remaining)
            && self.food_mission.is_none_or(|id| id < 3)
            && self.food_missions_done < 8
            && self.scenes_seen < STORY_SCENES.last().map_or(1, |scene| scene.bit() << 1)
            && self.steps < 1 << 16
            && (0.0..=3.).contains(&self.sena_drink_clock)
            && (0.0..=3.1).contains(&self.group_drink_clock)
            && (0.0..=3.).contains(&self.spring_standoff_clock)
            && (0.0..=VICTORY_HOLD).contains(&self.mainline_hold)
            && self.reunion_retreat < 2
            && self.raid_loss <= 1021
            && self.stolen_food <= 1021
            && self.absent_prey.len() <= 60
            && self.seasonal_prey.len() <= 60
            && self
                .seasonal_prey
                .iter()
                .all(|a| !a.species.predator() && a.valid())
            && self.thorn_defeated < 8
            && self
                .absent_prey
                .iter()
                .all(|a| !a.species.predator() && a.valid())
            && self.searches <= 3
            && self.final_chase <= 3
            && (0.0..=crate::final_hunt::FINAL_KILL_DURATION).contains(&self.final_kill_clock)
            && (0.0..=3.).contains(&self.search_clock)
            && (0.0..=180.0).contains(&self.raid_time)
            && self.return_talks < 16
            && self.return_speaker.is_none_or(|member| member < 4)
            && (0.0..=4.5).contains(&self.return_talk_clock)
            && self.guide.finite()
            && self.guide.x.abs() <= PLAY_X + 2.
            && (PLAY_Z_NEG - 2. ..=PLAY_Z_POS + 2.).contains(&self.guide.z)
            && [self.supply_cost, self.cub_food_clock]
                .iter()
                .all(|v| (0.0..1.01).contains(v))
    }
}

impl Game {
    pub(crate) fn thorn_guard_defeat_bit(&self, id: u32) -> Option<u32> {
        match self.chapter {
            14 => FORD_GUARDS
                .iter()
                .position(|&guard| guard == id)
                .map(|i| 16 << i),
            17 if self.campaign.pact == WaterPact::Separate => THORN_GUARDS
                .iter()
                .position(|&guard| guard == id)
                .map(|i| 1 << (10 + i)),
            _ => None,
        }
    }

    pub(crate) fn retreat_thorn_guard(&mut self, id: u32) {
        let Some(bit) = self.thorn_guard_defeat_bit(id) else {
            return;
        };
        if self.campaign.steps & bit != 0 {
            return;
        }
        let Some(a) = self.animals.iter_mut().find(|a| a.id == id) else {
            return;
        };
        let xp = a.species.xp();
        a.flee_defeated(&World::new(), self.player.pos);
        self.mark_mainline(bit);
        self.gain_xp(xp);
        self.mainline_guard_victory();
    }

    pub(crate) fn sync_thorn_guards(&mut self) {
        if self.chapter != 17 || self.campaign.pact != WaterPact::Separate {
            return;
        }
        if self.campaign.steps & 256 != 0 {
            self.mainline_guard_victory();
            return;
        }
        for (i, id) in THORN_GUARDS.into_iter().enumerate() {
            let defeated = 1 << (10 + i);
            if self.animals.iter().any(|a| a.id == id && !a.active()) {
                self.mark_mainline(defeated);
            }
            if self.campaign.steps & defeated == 0 && !self.animals.iter().any(|a| a.id == id) {
                let offset = [V2::new(5., 3.), V2::new(-4., 4.), V2::new(1., -5.)][i];
                self.summon_animal(id, Species::Nomad, STONES[2] + offset, i as f32 * 2.4);
                if let Some(a) = self.animals.iter_mut().find(|a| a.id == id) {
                    a.cooldown = i as f32 * 0.65;
                }
                self.save_due = true;
            }
        }
        self.mainline_guard_victory();
    }

    pub(crate) fn relocate_saved_landmark_animals(&mut self) {
        // Preserve wounds and settled rewards while aligning checkpoint actors
        // with their current landmarks.
        for animal in self.animals.iter_mut().filter(|a| a.alive()) {
            let home = match (self.chapter, animal.id) {
                (10, id) if REUNION_SISTERS.contains(&id) && animal.home.dist(NACRE_FORD) < 9. => {
                    DRY_POOL_BANK + V2::new(if id == REUNION_SISTERS[0] { -3. } else { 3. }, 3.)
                }
                (17, THORN_GUARD)
                    if animal.home.dist(V2::new(-21., -45.)) < 6.
                        || animal.home.dist(WEST_BOUNDARY + V2::new(5., 3.)) < 6.
                        || animal.home.dist(V2::new(-13., -78.)) < 9. =>
                {
                    STONES[2] + V2::new(5., 3.)
                }
                (14, id)
                    if REUNION_SISTERS.contains(&id)
                        && animal.home.dist(V2::new(4., -38.)) < 9. =>
                {
                    PAINTED_STONES + V2::new(if id == REUNION_SISTERS[0] { -3. } else { 3. }, 3.)
                }
                (11, HERD_ID) if animal.home.dist(AMBUSH_ZEBRA + V2::new(-3., 6.)) < 5. => {
                    MIGRATION_HUNT
                }
                (21, 40) if animal.home.dist(V2::new(-48., -67.)) < 9. => {
                    BOSS + if self.campaign.pact == WaterPact::Separate {
                        V2::new(5., 4.)
                    } else {
                        V2::default()
                    }
                }
                _ => continue,
            };
            let home = World::new().resolve_body(home, animal.yaw, animal.species.body());
            animal.home = home;
            if animal.id == THORN_GUARD {
                animal.pos = home;
                animal.arrival = None;
                animal.alert = 0.;
                animal.windup = 0.;
                animal.charge = 0.;
                animal.strike_path = None;
                animal.speed = 0.;
            } else {
                animal.arrival = Some(home);
            }
            animal.navigation = Navigation::default();
            self.save_due = true;
        }
        let previous_spring = V2::new(-10., -46.);
        let destinations: &[(u32, V2)] = match self.chapter {
            15 => &SPRING_GUARDS,
            18 => &SPRING_HUNT,
            _ => return,
        };
        for animal in self.animals.iter_mut().filter(|animal| animal.active()) {
            if let Some((_, home)) = destinations.iter().find(|(id, _)| *id == animal.id)
                && animal.home.dist(previous_spring) < 21.
            {
                animal.home = *home;
                animal.arrival = Some(*home);
                animal.stop_drinking();
            }
        }
    }

    fn restore_mainline_catch(&mut self) {
        if matches!(self.chapter, 4 | 18) && self.campaign.steps & 8 != 0 {
            self.mark_mainline(2 | 4);
            return;
        }
        let (id, species, pos, remains) = match self.chapter {
            3 if self.campaign.steps & 4 == 0 => {
                (SENA_MEAL_ID, Species::Gazelle, SENA_MEAL_SITE, true)
            }
            4 | 18 if self.campaign.steps & 14 != 14 => (
                AMBUSH_ID,
                Species::Zebra,
                if self.chapter == 4 {
                    AMBUSH_ZEBRA
                } else {
                    SPRING_ZEBRA
                },
                false,
            ),
            11 if self.pending_mainline_catch(HERD_ID) => {
                (HERD_ID, self.hunt_species(), MIGRATION_HUNT, false)
            }
            _ => return,
        };
        let slot = self.animals.iter().position(|a| a.id == id);
        if slot.is_some_and(|i| {
            self.animals[i].active() || self.animals[i].corpse > 0. && self.animals[i].food > 0
        }) {
            return;
        }
        if !remains {
            self.summon_animal(id, species, pos, 1.);
            return;
        }
        let mut animal = slot.map_or_else(
            || Animal::new(id, species, pos, 1.),
            |i| self.animals[i].clone(),
        );
        if remains {
            animal.health = 0.;
            animal.food = 1;
            animal.corpse = 180.;
        }
        if let Some(i) = slot {
            self.animals[i] = animal;
        } else {
            self.animals.push(animal);
        }
        self.save_due = true;
    }
    pub fn access(&self) -> Access {
        Access::for_chapter(self.chapter)
    }
    /// The final rival answers the skills and setting the player brings.
    pub fn rival_max_health(&self) -> f32 {
        let growth =
            (1. + self.player.skills.iter().sum::<u32>() as f32 * RIVAL_SKILL_GROWTH).min(1.5);
        let tier = match self.difficulty {
            0 => 0.95,
            2 => 1.75,
            _ => 1.3,
        };
        Species::Rival.health() * growth * tier
    }
    /// Match the rival's health ceiling while preserving its remaining fraction.
    pub(crate) fn scale_saved_rival(&mut self) {
        if self.chapter < BOSS_CHAPTER {
            return;
        }
        let cap = self.rival_max_health();
        let base = Species::Rival.health();
        for a in &mut self.animals {
            if a.id != 40 || !a.alive() || a.max_health == cap {
                continue;
            }
            let previous_cap = if a.max_health > 0. {
                a.max_health
            } else {
                base
            };
            a.health = (a.health / previous_cap * cap).clamp(0., cap);
            a.max_health = cap;
            self.save_due = true;
        }
    }
    pub(crate) fn on_story_crossing(&self) -> bool {
        let player = self.player.pos;
        match self.chapter {
            13..=17 => player.dist(SPRING) < 18. || player.dist(HERD_BEND) < 11.,
            19 => {
                player.dist(SPRING) < 20.
                    || [
                        SPRING_NORTH_APPROACH,
                        HERD_TRACKS[0],
                        HERD_TRACKS[1],
                        RIDGE_RENDEZVOUS,
                    ]
                    .windows(2)
                    .any(|pair| distance_to_segment(player, pair[0], pair[1]) < 9.)
            }
            20 => [
                SPRING_NORTH_APPROACH,
                HERD_TRACKS[0],
                HERD_TRACKS[1],
                RIDGE_RENDEZVOUS,
            ]
            .windows(2)
            .any(|pair| distance_to_segment(player, pair[0], pair[1]) < 9.),
            _ => false,
        }
    }
    pub fn waters(&self) -> u32 {
        if self.chapter >= 18 {
            2
        } else {
            u32::from(self.territories[0])
        }
    }
    /// The rains return with the final chapter: the plains stay green.
    pub fn wet_season(&self) -> bool {
        self.chapter >= CHAPTERS.len()
    }
    pub(crate) fn eastern_pool_dry(&self) -> bool {
        self.chapter >= 10 && !self.wet_season()
    }
    /// The eastern pool dries as the pride reaches Pearl Shallows.
    /// Splitrock keeps its spring water throughout the journey.
    pub fn water_levels(&self) -> [Option<f32>; 2] {
        [
            if !self.eastern_pool_dry() {
                Some(-0.72 + 0.12 + self.water_offset(0))
            } else {
                None
            },
            Some(SPRING_WATER_LEVEL + 0.10 + self.water_offset(1)),
        ]
    }
    /// Surface recovery at Pearl and Splitrock; secured supply is counted by waters().
    pub fn landscape(&self) -> [f32; 2] {
        let mut recovery = if self.chapter >= 19 {
            let progress = self.water_recovery();
            [0.55 + 0.45 * progress, 0.5 + 0.5 * progress]
        } else {
            [
                if self.chapter >= 7 { 0.55 } else { 0. },
                if self.chapter >= 18 { 0.5 } else { 0. },
            ]
        };
        if self.eastern_pool_dry() {
            recovery[0] = 0.;
        }
        recovery
    }
    /// Both pools rise within their authored shore footprint.
    pub fn water_offset(&self, pool: usize) -> f32 {
        if self.wet_season() {
            0.
        } else {
            -[0.12, 0.10][pool] - (1. - self.landscape()[pool]) * [0.32, 0.30][pool]
        }
    }
    pub fn cub_killed(&self) -> bool {
        self.campaign.instinct == Instinct::Threat
    }
    #[allow(dead_code)] // Called from the main binary; lib-only analysis does not see it.
    pub fn story_narration_variant(&self, chapter: usize, page: usize) -> u8 {
        match (chapter, page) {
            (7, _) if self.cub_killed() => 1,
            (10, 2) if self.cub_killed() => 1,
            (12, 1) if self.intruder_kill_species() == Species::Elephant => 1,
            (12, 3) if self.discoveries[4] => 1,
            (21, 0)
                if self.campaign.pact == WaterPact::Separate
                    && self.animals.iter().any(|a| {
                        crate::final_hunt::THORN_REINFORCEMENTS.contains(&a.id)
                            && a.active()
                            && a.arrival.is_none()
                            && a.pos.dist(self.player.pos) < 18.
                    }) =>
            {
                1
            }
            (21, 1) if self.cub_killed() => 1,
            (21, 2) if self.intruder_kill_species() == Species::Elephant => 1,
            _ => 0,
        }
    }
    pub fn finding_own_way(&self) -> bool {
        matches!(self.chapter, 22 | 23)
    }
    pub fn members(&self) -> u32 {
        1 + u32::from(self.pride.recruited)
            + (1..4).filter(|&i| self.hunter_available(i)).count() as u32
    }
    pub fn food_plan(&self) -> (u32, u32) {
        self.forecast(None)
    }
    pub fn food_capacity(&self) -> u32 {
        self.food_plan().1 * 3 + 12 + self.player.skills[2] * 2
    }
    pub fn boss_clue(&self) -> V2 {
        if self.campaign.pact == WaterPact::Separate {
            BOSS + V2::new(5., 4.)
        } else {
            BOSS
        }
    }
    pub(crate) fn migrate_drought(&mut self) {
        if self.campaign.screenplay == 1 {
            let chapter = |c| match c {
                15..=18 => c + 1,
                19 => 15,
                _ => c,
            };
            let mask = |bits: u64| {
                let mut remapped = bits & !(((1 << 5) - 1) << 15);
                for old in 15..=19 {
                    if bits & (1 << old) != 0 {
                        remapped |= 1 << chapter(old);
                    }
                }
                remapped
            };
            self.chapter = chapter(self.chapter);
            self.story.chapter = chapter(self.story.chapter);
            self.narrative.spoken_chapter = chapter(self.narrative.spoken_chapter);
            self.narrative.learned = mask(self.narrative.learned);
            if let Some(subtitle) = &mut self.narrative.subtitle {
                subtitle.dialogue = chapter(subtitle.dialogue);
            }
            if let Some(scout) = &mut self.narrative.scout {
                scout.chapter = chapter(scout.chapter);
            }
            let old = self.campaign.scenes_seen;
            self.campaign.scenes_seen &= !(0xf << 8);
            for (from, to) in [(8, 9), (9, 10), (10, 11), (11, 8)] {
                if old & (1 << from) != 0 {
                    self.campaign.scenes_seen |= 1 << to;
                }
            }
            if self.chapter == 15 {
                self.campaign.steps &= !2;
                self.campaign.group_drink_clock = 0.;
                self.animals.retain(|a| !matches!(a.id, 140 | 141));
                self.story.chapter = usize::MAX;
                self.narrative.spoken = 0;
                self.narrative.next_line = 0;
                self.narrative.subtitle = None;
            }
            self.campaign.screenplay = 2;
        }
    }
    pub(crate) fn migrate_campaign(&mut self) {
        if self.campaign.geography == 0 {
            self.discoveries[1] |= self.discoveries[2];
            self.discoveries[2] = false;
            self.campaign.geography = 1;
            self.save_due = true;
        }
        if self.campaign.geography < 2 {
            self.discoveries[2] = false;
            if self.territories[2] && self.campaign.pact == WaterPact::Separate {
                self.wild.secured[0] = true;
            }
            self.campaign.geography = 2;
            self.save_due = true;
        }
        if self.campaign.geography < 3 {
            let world = World::new();
            for animal in &mut self.animals {
                let (old, mut new) = match animal.id {
                    210..=219 => (V2::new(56., 0.), REED_DEN),
                    220..=229 => (V2::new(14., -58.), ASH_DEN),
                    _ => continue,
                };
                if self.chapter == 10 && (210..=212).contains(&animal.id) {
                    animal.id = FORD_GUARDS[(animal.id - 210) as usize];
                    new = STONES[1];
                    let offset = V2::from_angle((animal.id - 160) as f32 * 2.4) * 5.;
                    animal.home =
                        world.resolve_body(STONES[1] + offset, animal.yaw, animal.species.body());
                    animal.pos = animal.home;
                } else {
                    animal.home = world.resolve_body(
                        new + (animal.home - old),
                        animal.yaw,
                        animal.species.body(),
                    );
                    animal.pos = world.resolve_body(
                        new + (animal.pos - old),
                        animal.yaw,
                        animal.species.body(),
                    );
                }
                if let Some(target) = &mut animal.departure {
                    *target = world.resolve_body(
                        new + (*target - old),
                        animal.yaw,
                        animal.species.body(),
                    );
                }
                animal.arrival = None;
                animal.alert = 0.;
                animal.windup = 0.;
                animal.charge = 0.;
                animal.strike_path = None;
                animal.speed = 0.;
                animal.navigation = Navigation::default();
            }
            if self.chapter == 10 {
                self.wild.dens_seen[1] = false;
                self.wild.safe_for[1] = 0.;
            }
            self.campaign.geography = 3;
            self.save_due = true;
        }
        if self.campaign.geography < 4 {
            let world = World::new();
            for animal in &mut self.animals {
                if !(200..210).contains(&animal.id) {
                    continue;
                }
                let target = world.resolve_body(
                    THORN_DEN + V2::from_angle((animal.id - 200) as f32 * 2.4) * 5.,
                    animal.yaw,
                    animal.species.body(),
                );
                animal.home = target;
                if animal.alive() && animal.departure.is_none() {
                    animal.arrival = Some(target);
                    if let Some(pos) = crate::continuity::unseen_relocation(
                        &world,
                        self.player.pos,
                        animal.pos,
                        target,
                        animal.yaw,
                        animal.species.body(),
                    ) {
                        animal.pos = pos;
                        animal.arrival = None;
                    }
                    animal.alert = 0.;
                    animal.windup = 0.;
                    animal.charge = 0.;
                    animal.strike_path = None;
                    animal.navigation = Navigation::default();
                }
            }
            self.campaign.geography = 4;
            self.save_due = true;
        }
        self.migrate_drought();
        if self.campaign.outline == 0 {
            if self.chapter > 10 {
                self.campaign.sisters_joined = true;
                self.campaign.food_missions_done |= 4;
                self.campaign.food_mission = self.campaign.food_mission.filter(|&id| id != 2);
            } else if self.chapter == 10 {
                self.campaign.steps &= !2;
            }
            if self.chapter == 14 {
                self.campaign.steps = 0;
                self.campaign.mainline_hold = 0.;
            }
            self.campaign.outline = 1;
            self.save_due = true;
        }
        if self.chapter < 11 {
            self.campaign.hunt_target = HuntTarget::Undecided;
        }
        if self.cub_killed() {
            self.pride.cub = false;
            self.pride.cub_fed = 0;
            self.campaign.cub_food_clock = 0.;
        }
        if self.campaign.screenplay != 2 {
            self.campaign.screenplay = 2;
            self.campaign.nara_joined = self.chapter >= 9;
            self.campaign.sisters_joined = self.chapter >= 11;
            self.campaign.instinct = if self.chapter >= 7 {
                Instinct::Restraint
            } else {
                Instinct::Undecided
            };
            self.campaign.scenes_seen = STORY_SCENES
                .iter()
                .filter(|s| s.chapter < self.chapter)
                .fold(0, |mask, s| mask | s.bit());
            self.campaign.steps = 0;
            self.story.chapter = usize::MAX;
            self.narrative.learned = 0;
            self.narrative.scout = None;
            self.narrative.water_scene = None;
        }
        if self.chapter < 8 || self.chapter == 8 && self.campaign.steps & 14 != 14 {
            self.campaign.nara_joined = false;
            if self.chapter == 8 {
                self.campaign.steps &= !1;
            }
        }
        if self.campaign.active {
            self.campaign.scenes_seen &= STORY_SCENES
                .iter()
                .filter(|s| self.story_unlocked(s))
                .fold(0, |mask, s| mask | s.bit());
            return;
        }
        let old = self.chapter;
        self.chapter = if old >= 24 {
            24
        } else if old >= 12 || self.territories[2] {
            12
        } else if self.pride.cub || self.territories[1] {
            10
        } else if self.territories[0] {
            6
        } else if self.pride.recruited {
            3
        } else if old > 0 {
            2
        } else {
            0
        };
        if self.chapter >= 6 {
            self.territories[0] = true;
        }
        if self.chapter >= 12 {
            self.territories[1] = true;
        }
        if self.chapter == 24 {
            self.territories = [true; 3];
            self.campaign.pact = WaterPact::Shared;
        }
        self.animals.retain(|a| !(100..200).contains(&a.id));
        self.campaign.active = true;
        self.campaign.scenes_seen = STORY_SCENES
            .iter()
            .filter(|s| s.chapter < self.chapter)
            .fold(0, |mask, s| mask | s.bit());
        self.story.chapter = usize::MAX;
        if !self.access().contains(self.player.pos) {
            self.player.pos = CAMP + V2::new(0., -6.);
        }
    }
    pub(crate) fn sync_story(&mut self) {
        self.restore_intruder_kill();
        if self.chapter == 22 {
            let mut completed = 0;
            for member in crate::final_return::RETURN_ORDER {
                if self.campaign.return_talks & (1 << member) == 0 {
                    break;
                }
                completed |= 1 << member;
            }
            self.campaign.return_talks = completed;
            if let Some(member) = self.campaign.return_speaker {
                let next = crate::final_return::RETURN_ORDER
                    .into_iter()
                    .find(|&i| completed & (1 << i) == 0);
                if next != Some(member as usize) {
                    self.campaign.return_speaker = None;
                    self.campaign.return_talk_clock = 0.;
                }
            }
        }
        if self.chapter == 23 {
            self.campaign.flagged = true;
        }
        if self.return_staging() {
            self.player.stamina = 0.;
        }
        self.finish_food_mission();
        if self.chapter == 10 && self.campaign.sisters_joined && self.campaign.mainline_hold == 0. {
            self.begin_food_mission();
            self.finish_food_mission();
        }
        if self.food_mission().is_some() {
            return;
        }
        self.opening_prey_health();
        if self.chapter == 10 && !self.campaign.sisters_joined {
            for (i, id) in REUNION_SISTERS.into_iter().enumerate() {
                if !self.animals.iter().any(|a| a.id == id) {
                    let facing = 0.;
                    let site = DRY_POOL_BANK + V2::new(if i == 0 { -3. } else { 3. }, 3.);
                    let site = World::new().resolve_body(site, facing, Species::Nomad.body());
                    self.summon_animal(id, Species::Nomad, site, facing);
                    if let Some(sister) = self.animals.iter_mut().find(|a| a.id == id) {
                        sister.health = 72.;
                        sister.max_health = 72.;
                    }
                }
            }
        } else {
            for id in REUNION_SISTERS {
                self.dismiss_animal(id);
            }
        }
        if self.chapter == 11 {
            for a in &mut self.animals {
                let species = if self.campaign.hunt_target == HuntTarget::Giraffe {
                    Species::Giraffe
                } else {
                    Species::Elephant
                };
                if a.id == HERD_ID && a.alive() && a.species != species {
                    a.health = a.health / a.species.health() * species.health();
                    a.max_health = species.health();
                    a.species = species;
                    self.save_due = true;
                }
            }
        }
        // Chapter changes give existing actors an exit route.
        let leaving: Vec<u32> = self
            .animals
            .iter()
            .filter(|a| !match a.id {
                4 | 5 => matches!(self.chapter, 6 | 7),
                40 => self.chapter >= 18,
                AMBUSH_ID => matches!(self.chapter, 4 | 18),
                SUNGRASS_GUARD => self.chapter == 1,
                HERD_ID => self.chapter == 11,
                120..=122 => self.chapter == 17 && self.campaign.pact == WaterPact::Separate,
                160..=162 => self.chapter == 14,
                130 => false,
                140 | 141 => self.chapter == 15,
                150 | 151 => matches!(self.chapter, 5 | 19) && !self.campaign.raid_done,
                152 => {
                    self.chapter == 5 && self.campaign.steps & 16 == 0 && !self.campaign.raid_done
                }
                _ => true,
            })
            .map(|a| a.id)
            .collect();
        for id in leaving {
            self.dismiss_animal(id);
        }
        if self.chapter == 14 {
            for (i, id) in FORD_GUARDS.into_iter().enumerate() {
                let defeated_bit = 16 << i;
                if self.animals.iter().any(|a| a.id == id && !a.active()) {
                    self.campaign.steps |= defeated_bit;
                }
                if self.campaign.steps & defeated_bit == 0
                    && !self.animals.iter().any(|a| a.id == id)
                {
                    self.summon_animal(
                        id,
                        Species::Nomad,
                        PAINTED_STONES + V2::from_angle(i as f32 * 2.4) * 5.,
                        i as f32 * 2.4,
                    );
                    if let Some(a) = self.animals.iter_mut().find(|a| a.id == id) {
                        a.cooldown = i as f32 * 0.65;
                    }
                    self.save_due = true;
                }
            }
        }
        if self.chapter < BOSS_CHAPTER {
            self.boss_dead = false;
        }
        if matches!(self.chapter, 18..=20) {
            let home = if self.chapter == 20 && self.final_hunt_active() {
                self.boss_clue()
            } else if self.chapter == 19
                && (self.story.chapter != 19 || self.campaign.steps & 1 == 0)
            {
                SPRING_STANDOFF
            } else {
                BOSS
            };
            let species = Species::Rival;
            let yaw = (SPRING_BANK - SPRING_STANDOFF).angle();
            if let Some(king) = self.animals.iter_mut().find(|a| a.id == 40 && a.alive()) {
                let still_on_northern_leg = home == SPRING_STANDOFF
                    && king.arrival.is_some_and(|point| point.dist(BOSS) < 1.5);
                if !still_on_northern_leg
                    && (king.home.dist(home) > 1.5 || king.departure.is_some())
                {
                    let home = World::new().resolve_body(home, yaw, species.body());
                    king.home = home;
                    king.departure = None;
                    king.arrival = (king.pos.dist(home) > 0.6).then_some(home);
                    king.navigation = Navigation::default();
                    self.save_due = true;
                }
            } else {
                let world = World::new();
                let start =
                    crate::continuity::animal_entry(&world, self.player.pos, BOSS, yaw, species);
                let home = world.resolve_body(BOSS, yaw, species.body());
                self.animals.retain(|a| a.id != 40);
                let mut king = Animal::new(40, species, start, yaw);
                king.home = home;
                king.arrival = (start.dist(home) > 0.6).then_some(home);
                self.animals.push(king);
                self.save_due = true;
            }
        }
        if self.chapter == CUB_RESCUE_CHAPTER
            && (self.story.chapter != self.chapter || self.campaign.steps & 1 == 0)
        {
            for (id, offset) in CUB_PURSUERS
                .into_iter()
                .zip([V2::new(-4., -2.), V2::new(4., 2.)])
            {
                if !self.animals.iter().any(|a| a.id == id)
                    || self.animals.iter().any(|a| {
                        a.id == id && a.alive() && a.departure.is_some() && !a.final_departure
                    })
                {
                    self.summon_animal(id, Species::Hyena, CUB + offset, id as f32);
                }
            }
        }
        if self.chapter == BOSS_CHAPTER && !self.boss_dead {
            if self
                .animals
                .iter()
                .any(|a| a.id == 40 && a.alive() && a.departure.is_some())
            {
                self.summon_animal(40, Species::Rival, self.boss_clue(), 3.);
            }
        }
        if self.chapter == BOSS_CHAPTER
            && !self.boss_dead
            && !self.animals.iter().any(|a| a.id == 40)
        {
            let cap = self.rival_max_health();
            self.summon_animal(40, Species::Rival, self.boss_clue(), 3.);
            if let Some(king) = self.animals.iter_mut().find(|a| a.id == 40) {
                king.max_health = cap;
                king.health = cap;
            }
        }
        self.scale_saved_rival();
        if self.story.chapter == self.chapter {
            self.arrange_story_hunters();
            self.restore_mainline_catch();
            self.sync_thorn_guards();
            if self.chapter == 1 {
                if self.campaign.steps & 4 != 0
                    && self
                        .animals
                        .iter()
                        .find(|a| a.id == SUNGRASS_GUARD)
                        .is_none_or(|a| !a.active())
                {
                    self.mark_mainline(1);
                    self.mark_mainline(2);
                }
                if self
                    .animals
                    .iter()
                    .any(|a| a.id == SUNGRASS_GUARD && a.health < a.species.health())
                {
                    self.mark_mainline(4);
                }
                if self.campaign.steps & 4 == 0
                    && !self.animals.iter().any(|a| a.id == SUNGRASS_GUARD)
                {
                    self.summon_animal(
                        SUNGRASS_GUARD,
                        Species::Hyena,
                        WATER + V2::new(-18., 8.),
                        1.,
                    );
                    self.save_due = true;
                }
            }
            return;
        }
        self.story = StoryState {
            chapter: self.chapter,
            start: self.stats.clone(),
            visited: 0,
        };
        self.campaign.flagged = self.chapter == 23;
        self.campaign.site = 0;
        self.campaign.steps = 0;
        self.campaign.sena_drink_clock = 0.;
        self.campaign.group_drink_clock = 0.;
        self.campaign.spring_standoff_clock = 0.;
        self.campaign.mainline_hold = 0.;
        self.campaign.raid_started = false;
        self.campaign.raid_done = false;
        self.campaign.raid_time = 0.;
        self.campaign.raid_loss = 0;
        self.campaign.guide = self.pride.companions[0].pos;
        match self.chapter {
            4 | 18 => {
                self.summon_animal(
                    AMBUSH_ID,
                    Species::Zebra,
                    if self.chapter == 4 {
                        AMBUSH_ZEBRA
                    } else {
                        SPRING_ZEBRA
                    },
                    1.,
                );
            }
            1 => self.summon_animal(
                SUNGRASS_GUARD,
                Species::Hyena,
                WATER + V2::new(-18., 8.),
                1.,
            ),
            11 => self.summon_animal(HERD_ID, self.hunt_species(), MIGRATION_HUNT, 2.),
            15 => {
                for (id, home) in SPRING_GUARDS {
                    self.summon_animal(id, Species::Hyena, home, 2.);
                }
            }
            21 => {
                if !self.boss_dead {
                    let clue = self.boss_clue();
                    if let Some(boss) = self
                        .animals
                        .iter_mut()
                        .find(|a| a.species == Species::Rival)
                    {
                        boss.home = clue;
                        if boss.pos.dist(clue) > 0.6 {
                            boss.arrival = Some(clue);
                        }
                    }
                }
            }
            _ => {}
        }
        self.sync_thorn_guards();
        // A guide waits at the chapter's meeting point. She is only moved
        // there while she is beyond the draw distance, so a visible lioness
        // is never relocated.
        if matches!(self.chapter, 7 | 13 | 22 | 23) {
            let start = self.campaign.guide;
            let guide = &mut self.pride.companions[0];
            if guide.pos.dist(self.player.pos) > 66. {
                guide.pos = start;
                guide.navigation = Navigation::default();
                guide.speed = 0.;
            }
        }
        self.save_due = true;
        self.restore_mainline_catch();
        self.arrange_story_hunters();
    }
    pub fn story_route(&self) -> &'static [V2] {
        const SPRING_ROUTE: [V2; 2] = [SPRING_NORTH_APPROACH, SPRING_BANK];
        const EAST_RETURN: [V2; 2] = [SPRING_NORTH_APPROACH, EAST_WATER_TRAIL[1]];
        const MOTHER_ROUTE: [V2; 4] = [
            CUB_TRACK,
            V2::new(35., -24.),
            V2::new(8., -24.),
            PAINTED_STONES,
        ];
        match self.chapter {
            7 => &MOTHER_ROUTE,
            13 => &HERD_TRACKS,
            22 => {
                if self.campaign.pact == WaterPact::Shared {
                    &SPRING_ROUTE
                } else {
                    &EAST_RETURN
                }
            }
            23 => &CUB_PATH,
            _ => &[],
        }
    }
    pub(crate) fn ambush_zebra(&self) -> Option<(usize, &Animal)> {
        (matches!(self.chapter, 4 | 18))
            .then(|| {
                self.animals
                    .iter()
                    .enumerate()
                    .find(|(_, a)| a.id == AMBUSH_ID)
            })
            .flatten()
    }
    pub(crate) fn cub_rescue(&self) -> Option<CubRescue> {
        if self.chapter != CUB_RESCUE_CHAPTER || self.campaign.steps & 1 != 0 {
            return None;
        }
        let p = self.player.pos;
        let mut guards_near = false;
        for a in self
            .animals
            .iter()
            .filter(|a| a.active() && CUB_PURSUERS.contains(&a.id))
        {
            if a.pos.dist(CUB) < 16. {
                guards_near = true;
                if a.alert > 0. && a.pos.dist(p) < 7. {
                    return Some(CubRescue::Spotted);
                }
            }
        }
        Some(
            if p.dist(CUB) < CUB_RESCUE_REACH && (!guards_near || self.player.stalking) {
                CubRescue::Ready
            } else if guards_near {
                CubRescue::Stalk
            } else {
                CubRescue::Approach
            },
        )
    }
    pub fn story_interaction_ready(&self) -> bool {
        if self.campaign.instinct_performance > 0. {
            return false;
        }
        if self.food_mission().is_some() {
            return false;
        }
        let p = self.player.pos;
        match self.chapter {
            3 => {
                self.sena_yield_ready()
                    && self.player.jump == 0.
                    && self.player.jump_prepare == 0.
                    && self.player.evade == 0.
                    && self.player.attack == 0.
            }
            6 => false,
            7 => {
                p.dist(PAINTED_STONES) < 6.
                    && self.campaign.guide.dist(PAINTED_STONES) < 8.
                    && !self.animals.iter().any(|a| {
                        CUB_PURSUERS.contains(&a.id)
                            && a.active()
                            && a.pos.dist(PAINTED_STONES) < 18.
                    })
            }
            8 => p.dist(NARA_SHADE) < 6. && self.campaign.steps & 6 == 6,
            9 => self.campaign.steps & 1 != 0 && p.dist(WEST_BOUNDARY) < 6.,
            10 => {
                self.campaign.sisters_joined
                    && self.campaign.food_missions_done & 4 != 0
                    && p.dist(DRY_POOL_BANK) < 7.
            }
            12 => self.campaign.steps & 2 == 0 && p.dist(crate::west_threat::WEST_THREAT) < 6.,
            13 => {
                self.campaign.steps & 2 == 0
                    && self.campaign.site == 0
                    && p.dist(HERD_TRACKS[0]) < 6.
            }
            16 => false,
            17 => false,
            15 => {
                self.campaign.steps & 2 == 0
                    && p.dist(SPRING_BANK) < 7.
                    && self.mainline_enemies_clear(&[140, 141])
            }
            23 => false,
            _ => false,
        }
    }
    pub fn choosing_water(&self) -> bool {
        self.chapter == 17 && self.campaign.pact == WaterPact::Undecided
    }
    pub fn border_claim_site(&self) -> Option<V2> {
        if self.chapter != 17 {
            return None;
        }
        match self.campaign.pact {
            WaterPact::Shared => Some(SPRING + V2::new(-8., 4.)),
            WaterPact::Separate => Some(STONES[2]),
            WaterPact::Undecided => None,
        }
    }
    pub fn border_claim_uncontested(&self) -> bool {
        self.border_claim_site().is_some()
            && (self.campaign.pact == WaterPact::Shared
                || self.campaign.steps & 256 != 0 && self.mainline_enemies_clear(&THORN_GUARDS))
    }
    /// Context prompt for the Growth or Pride page after a level-up or new member.
    pub fn journal_hint(&self) -> Option<(usize, Text)> {
        if self.campaign.growth_hint {
            Some((2, Text("@select@  Open Growth", "@select@  进入成长")))
        } else if self.campaign.pride_hint {
            Some((3, Text("@select@  Open Pride", "@select@  进入狮群")))
        } else {
            None
        }
    }
    pub fn clear_journal_hint(&mut self, tab: usize) -> bool {
        let pending = match tab {
            2 => &mut self.campaign.growth_hint,
            3 => &mut self.campaign.pride_hint,
            _ => return false,
        };
        if !*pending {
            return false;
        }
        *pending = false;
        self.save_due = true;
        true
    }
    pub(crate) fn story_interact(&mut self) -> bool {
        if !self.story_interaction_ready() {
            return false;
        }
        match self.chapter {
            3 => {
                self.pride.recruited = true;
                self.campaign.pride_hint = true;
                self.pride.command = crate::pride::Duty::Hunt;
                self.campaign.mainline_hold = SENA_MEAL_HOLD;
                self.restore_mainline_catch();
            }
            8 => {
                self.mark_mainline(8);
                self.campaign.nara_joined = true;
                self.campaign.pride_hint = true;
                self.pride.home_duties[0] = crate::pride::Duty::Hunt;
                self.arrange_story_hunters();
                self.notice(Text(
                    "Nara joins the pride · Follows you to hunt",
                    "纳拉加入狮群 · 自动随行打猎",
                ));
            }
            13 => self.notice(Text(
                "Nara reads the water trail · Follow her to the lookout",
                "纳拉辨认通往水源的兽迹 · 跟她到观察处查看",
            )),
            _ => {}
        }
        self.campaign.steps |= 2;
        self.campaign.flagged = true;
        self.save_due = true;
        true
    }
    pub fn story_guide(&self) -> Option<(V2, V2)> {
        if self.finding_own_way() {
            return None;
        }
        match self.chapter {
            7 | 13 | 22 | 23 => Some((
                self.campaign.guide,
                self.story_route()
                    .get(self.forward_story_site())
                    .copied()
                    .unwrap_or_else(|| {
                        if self.chapter == 23 {
                            CAMP
                        } else {
                            self.story_route().last().copied().unwrap_or(CAMP)
                        }
                    }),
            )),
            _ => None,
        }
    }
    /// Intermediate travel markers are passed once both travellers have
    /// joined a later segment. The final gathering still requires arrival.
    fn story_site_at(&self, pos: V2) -> usize {
        let route = self.story_route();
        let mut site = self.campaign.site as usize;
        if self.chapter == 13 && !self.campaign.flagged {
            return site;
        }
        for i in site..route.len().saturating_sub(1) {
            let from = route[i];
            let to = route[i + 1];
            if pos.dist(from) < 2.5
                || (pos - from).dot((to - from).unit()) >= 0.
                    && distance_to_segment(pos, from, to) < 8.
            {
                site = i + 1;
            }
        }
        site
    }
    pub(crate) fn forward_story_site(&self) -> usize {
        let player = self.story_site_at(self.player.pos);
        if self.finding_own_way() {
            player
        } else {
            player.min(self.story_site_at(self.pride.companions[0].pos))
        }
    }
    pub(crate) fn guide_catching_up(&self) -> bool {
        self.story_guide().is_some_and(|(from, to)| {
            let player = self.player.pos;
            from.dist(player) >= GUIDE_RANGE
                && (self.story_site_at(player) > self.story_site_at(from)
                    || (player - from).dot((to - from).unit()) > 0.
                        && distance_to_segment(player, from, to) < 8.)
        })
    }
    pub fn guide_walking(&self) -> bool {
        self.story_guide().is_some_and(|(_, to)| {
            let from = self.pride.companions[0].pos;
            from.dist(to) > 2.
                && (from.dist(self.player.pos) < GUIDE_RANGE || self.guide_catching_up())
        })
    }
    pub fn sneaking_to_cub(&self) -> bool {
        self.chapter == CUB_RESCUE_CHAPTER
            && self.player.stalking
            && self.player.pos.dist(CUB) < CUB_CHASE_LIMIT + 2.
    }
    pub fn herd_route(&self) -> Option<(V2, V2, V2)> {
        None
    }
    pub(crate) fn herd_hint(&self, zebra: V2) -> Text {
        if self.player.pos.dist(zebra) < 2.9 {
            Text("Give the zebra room", "退一点，给斑马留出距离")
        } else if !herd_rear_zone(self.player.pos, zebra) {
            Text("Move to the ! behind the zebra", "绕到斑马身后的感叹号")
        } else if !herd_can_advance(&self.player, zebra) {
            Text(
                "Walk with the zebra · release sprint",
                "松开冲刺 · 跟在斑马后方",
            )
        } else {
            Text("Keep pace behind the zebra", "跟住斑马，慢慢赶向河湾")
        }
    }
    pub(crate) fn track_story(&mut self, dt: f32, world: &World) {
        self.tick_return_talk(dt);
        if self.food_mission().is_some() {
            return;
        }
        self.track_mainline(dt);
        let forward = self.forward_story_site() as u8;
        if forward > self.campaign.site {
            self.campaign.site = forward;
            self.pride.companions[0].navigation = Navigation::default();
            self.save_due = true;
        }
        let p = self.player.pos;
        let destination = self.story_route().get(self.campaign.site as usize).copied();
        if let Some(point) = destination {
            if p.dist(point) < 6.
                && (self.finding_own_way() || self.campaign.guide.dist(point) < 7.)
                && (self.chapter != 13 || self.campaign.flagged)
            {
                self.campaign.site += 1;
                self.emit(Event::Discover, point);
                self.save_due = true;
            }
        }
        if let Some((_, to)) = self.story_guide() {
            let body = Body::LION.scaled(0.8);
            let walking = self.guide_walking();
            let speed = if self.guide_catching_up() { 7.5 } else { 4.2 };
            let access = self.access();
            let before = self.pride.companions[0].pos;
            let guide = &mut self.pride.companions[0];
            // A lioness left inside an obstacle steps back onto open ground
            // first; the correction is a body width, not a relocation.
            if !world.body_clear(guide.pos, guide.yaw, body) {
                guide.pos = world.resolve_body(guide.pos, guide.yaw, body);
            }
            if walking {
                let yaw = guide.yaw;
                (guide.pos, guide.yaw) = world.navigate(
                    access,
                    &mut guide.navigation,
                    guide.pos,
                    yaw,
                    to,
                    (dt * speed).min(guide.pos.dist(to)),
                    body,
                    dt,
                    |_| true,
                );
                guide.speed = guide.pos.dist(before) / dt;
                crate::gait::advance(
                    &mut guide.stride_phase,
                    "lioness",
                    guide.speed,
                    dt,
                    0.8,
                    false,
                );
            } else {
                guide.speed = 0.;
            }
        }
        self.campaign.guide = self.pride.companions[0].pos;
        let _ = world;
    }
    pub(crate) fn at_camp_summit(&self) -> bool {
        self.player.pos.dist(CAMP_SUMMIT) < 1.8
            && self.player.movement_action_idle()
            && camp_rock_height(self.player.pos).is_some_and(|y| y > terrain_height(CAMP) + 4.8)
    }
    pub fn progress(&self) -> (u32, u32) {
        if let Some(mission) = self.food_mission() {
            let complete = self
                .campaign
                .food_mission
                .is_some_and(|id| self.campaign.food_missions_done & (1 << id) != 0);
            return (
                if complete {
                    mission.target
                } else {
                    self.pride.stores.min(mission.target)
                },
                mission.target,
            );
        }
        let flag = |v| (u32::from(v), 1);
        let steps = self.campaign.steps;
        match self.chapter {
            0 => flag(steps & 7 == 7 && self.at_den()),
            1 => ((steps & 7).count_ones(), 3),
            2 => flag(steps & 3 == 3),
            3 => flag(self.pride.recruited && steps & 4 != 0 && self.at_den()),
            4 => ((steps & 15).count_ones(), 4),
            18 => flag(steps & 8 != 0),
            5 => flag(self.campaign.raid_done),
            6 => flag(steps & 1 != 0 && self.campaign.instinct != Instinct::Undecided),
            7 => flag(steps & 2 != 0),
            8 => flag(steps & 15 == 15),
            9 => flag(steps & 3 == 3),
            10 => (
                u32::from(self.campaign.sisters_joined)
                    + u32::from(self.campaign.food_missions_done & 4 != 0)
                    + u32::from(steps & 2 != 0),
                3,
            ),
            11 => (
                u32::from(steps & 1 != 0) + u32::from(self.territories[1]),
                2,
            ),
            12 => flag(steps & 3 == 3),
            13 => flag(self.campaign.flagged && self.campaign.site >= 2),
            14 => (
                FORD_GUARDS
                    .iter()
                    .enumerate()
                    .filter(|&(i, &id)| {
                        steps & (16 << i) != 0
                            || self.animals.iter().any(|a| a.id == id && !a.active())
                    })
                    .count() as u32,
                3,
            ),
            16 => (
                u32::from(steps & 4 != 0)
                    + u32::from(steps & 8 != 0 && self.player.pos.dist(SPRING) < 18.),
                2,
            ),
            17 if self.campaign.pact == WaterPact::Separate => (
                if steps & 256 != 0 {
                    3
                } else {
                    (steps & (7 << 10)).count_ones()
                } + u32::from(steps & 4 != 0),
                4,
            ),
            17 => flag(self.campaign.pact != WaterPact::Undecided && steps & 4 != 0),
            19 => flag(steps & 1 != 0 && self.campaign.raid_done),
            15 => flag(steps & 7 == 7),
            20 => flag(self.campaign.searches == 3 && steps & 1 != 0),
            21 => flag(self.boss_dead && self.campaign.mainline_hold == 0.),
            22 => ((self.campaign.return_talks & 15).count_ones(), 4),
            23 => (
                u32::from(self.campaign.flagged)
                    + u32::from(
                        self.campaign.flagged
                            && self.campaign.steps & 1 != 0
                            && self.player.roar <= 5.8
                            && self.at_camp_summit(),
                    ),
                2,
            ),
            _ => (1, 1),
        }
    }
    pub fn objective(&self) -> Option<(V2, Text)> {
        if self.raid_lesson_pending() {
            return self.mainline_objective();
        }
        if self.food_mission().is_some() {
            return Some(self.food_mission_objective());
        }
        self.mainline_objective()
    }
    pub fn objective_hint(&self) -> Text {
        if self.sena_meal_elapsed().is_some() {
            return Text("Give Sena a moment", "等塞娜吃一口");
        }
        if self.chapter == BOSS_CHAPTER && self.thorn_final_battle() {
            return Text(
                "Defeat the Ridge King · Thorn pride fights beside him",
                "战胜赤岩之王 · 荆棘狮群与他并肩作战",
            );
        }
        if self.needs_dodge_practice() {
            return Text(
                "Side stick + @b@ · Practice a dodge here",
                "原地侧推摇杆 + @b@，完成闪避",
            );
        }
        self.objective().map(|o| o.1).unwrap_or_else(|| {
            CHAPTERS.get(self.chapter).map_or(
                Text("Follow new tracks into the wild", "沿着新的足迹探索旷野"),
                |chapter| chapter.hint,
            )
        })
    }
    pub fn objective_pos(&self) -> V2 {
        self.objective().map_or(self.player.pos, |o| o.0)
    }
    pub(crate) fn blocks_claim(&self, a: &Animal, stone: usize) -> bool {
        if !a.active() {
            return false;
        }
        match stone {
            0 => a.id == SUNGRASS_GUARD,
            1 => !self.campaign.sisters_joined && REUNION_SISTERS.contains(&a.id),
            _ => false,
        }
    }
    pub(crate) fn story_reward(&mut self, chapter: usize) {
        match chapter {
            7 => self.notice(Text(
                "Nara is safe beneath the rocks.",
                "纳拉已在岩壁下暂歇。",
            )),
            10 => self.notice(Text("Five adult scents.", "五头成年狮的脚印，落在一起。")),
            21 => self.notice(Text(
                "The king lies still.",
                "赤岩之王倒在窄谷岩壁下。他的身体不再起伏。",
            )),
            _ => {}
        }
    }
    pub(crate) fn update_supplies(&mut self, dt: f32) {
        let (_, need) = self.food_plan();
        self.sync_food_log();
        self.motion_phase = (self.motion_phase + dt).rem_euclid(720.);
        let cub_ration = u32::from(self.pride.cub);
        self.campaign.supply_cost += dt as f64 * (need - 3 - cub_ration) as f64 / FEEDING_INTERVAL;
        self.campaign.cub_food_clock += dt as f64 * cub_ration as f64 / FEEDING_INTERVAL;
        if self.campaign.supply_cost >= 1. {
            self.campaign.supply_cost -= 1.;
            self.spend_food(FoodOut::Pride, 1);
            self.save_due = true;
        }
        if self.campaign.cub_food_clock >= 1. {
            self.campaign.cub_food_clock -= 1.;
            if self.pride.stores > 0 {
                self.feed_cub(1);
                self.spend_food(FoodOut::Pride, 1);
            }
            self.save_due = true;
        }
        if self.waters() == 2 && !self.at_den() && self.player.hunger < 36. && self.pride.stores > 0
        {
            self.consume_meal();
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn narration_variant_matches_branch_conditions() {
        let mut g = Game::new(1);
        g.campaign.instinct = Instinct::Threat;
        assert_eq!(g.story_narration_variant(7, 0), 1);
        assert_eq!(g.story_narration_variant(10, 2), 1);
        assert_eq!(g.story_narration_variant(21, 1), 1);

        g.discoveries[4] = true;
        assert_eq!(g.story_narration_variant(12, 3), 1);

        g.campaign.hunt_target = HuntTarget::Giraffe;
        assert_eq!(g.story_narration_variant(12, 1), 1);
        assert_eq!(g.story_narration_variant(21, 2), 1);
        assert_eq!(g.story_narration_variant(0, 0), 0);
    }

    #[test]
    fn old_reunion_checkpoint_keeps_wounds_and_walks_to_the_painted_stones_once() {
        let mut g = super::Game::new(1);
        g.chapter = 14;
        let old = super::V2::new(1., -35.);
        let mut sister =
            super::Animal::new(super::REUNION_SISTERS[0], super::Species::Nomad, old, 0.);
        sister.health = 51.;
        g.animals = vec![sister];
        g.relocate_saved_landmark_animals();
        let a = &g.animals[0];
        assert_eq!((a.pos, a.health), (old, 51.));
        assert_eq!(a.arrival, Some(a.home));
        assert!(a.home.dist(super::PAINTED_STONES) < 7.);
        g.animals[0].arrival = None;
        g.relocate_saved_landmark_animals();
        assert!(g.animals[0].arrival.is_none());
    }
    use super::*;

    #[test]
    fn reunion_and_dry_water_inspection_share_the_pool_bank_after_reload() {
        let mut g = Game::new(1);
        g.chapter = 10;
        g.story.chapter = 10;
        g.sync_story();
        for a in g
            .animals
            .iter_mut()
            .filter(|a| REUNION_SISTERS.contains(&a.id))
        {
            assert!(a.home.dist(DRY_POOL_BANK) < 6.);
            a.home = NACRE_FORD + V2::new(3., 3.);
            a.pos = a.home;
            a.health = 47.;
            a.arrival = None;
        }
        g.player.pos = NACRE_FORD;
        let saved = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        for a in g.animals.iter().filter(|a| REUNION_SISTERS.contains(&a.id)) {
            assert_eq!(a.pos, NACRE_FORD + V2::new(3., 3.));
            assert_eq!(a.health, 47.);
            assert!(a.home.dist(DRY_POOL_BANK) < 6.);
            assert_eq!(a.arrival, Some(a.home));
        }
        g.campaign.sisters_joined = true;
        g.campaign.food_missions_done |= 4;
        assert!(!g.story_interaction_ready());
        g.player.pos = DRY_POOL_BANK;
        assert!(g.story_interaction_ready());
        assert!(g.player.pos.dist(WATER) < 10.);
    }

    #[test]
    fn third_act_thorn_defeats_flee_continuously_and_survive_reload() {
        use crate::save::SaveData;
        let world = World::new();
        for (chapter, ids, site) in [
            (14, FORD_GUARDS, PAINTED_STONES),
            (17, THORN_GUARDS, STONES[2]),
        ] {
            for hunter in [false, true] {
                for id in ids {
                    let mut g = Game::new(1);
                    g.chapter = chapter;
                    g.story.chapter = chapter;
                    g.campaign.pact = WaterPact::Separate;
                    g.sync_story();
                    g.player.pos = site;
                    g.animals.retain(|a| ids.contains(&a.id));
                    for a in &mut g.animals {
                        a.pos = world.resolve_body(a.home, a.yaw, a.species.body());
                        a.arrival = None;
                    }
                    let index = g.animals.iter().position(|a| a.id == id).unwrap();
                    let origin = g.animals[index].pos;
                    let health = g.animals[index].health;
                    let hunts = g.stats.hunts;
                    let experience = g.player.xp;
                    let front = origin + V2::from_angle(g.animals[index].yaw) * 4.;
                    g.hurt_animal_from(index, health - 1., front, hunter);
                    assert!(g.animals[index].active());
                    g.hurt_animal_from(index, 1., front, hunter);
                    let a = &g.animals[index];
                    assert!(a.alive() && !a.active());
                    assert_eq!(a.pos, origin);
                    assert_eq!((a.corpse, a.food), (0., 0));
                    assert!(a.departure.unwrap().dist(site) > 66.);
                    assert_eq!(g.stats.hunts, hunts);
                    assert_eq!(g.player.xp, experience + Species::Nomad.xp());
                    let bit = g.thorn_guard_defeat_bit(id).unwrap();
                    assert_ne!(g.campaign.steps & bit, 0);
                    let after_xp = g.player.xp;
                    g.hurt_animal_from(index, 2000., site, hunter);
                    assert_eq!(g.player.xp, after_xp);
                    let saved = SaveData {
                        game: Some(g),
                        ..Default::default()
                    };
                    let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
                        .unwrap()
                        .game
                        .unwrap();
                    let a = g.animals.iter().find(|a| a.id == id).unwrap();
                    assert_eq!(a.pos, origin);
                    assert!(a.alive() && !a.active());
                    let mut travelled = 0.;
                    for _ in 0..3600 {
                        let Some(before) = g.animals.iter().find(|a| a.id == id).map(|a| a.pos)
                        else {
                            break;
                        };
                        g.update_animals(0.05, &world);
                        if let Some(a) = g.animals.iter().find(|a| a.id == id) {
                            let distance = a.pos.dist(before);
                            assert!(distance <= Species::Nomad.speed() * 0.05 + 0.02);
                            assert!(a.alive() && a.corpse == 0.);
                            travelled += distance;
                        } else {
                            assert!(before.dist(site) >= 66.);
                        }
                    }
                    assert!(travelled > 30.);
                    assert!(
                        !g.animals.iter().any(|a| a.id == id),
                        "chapter {chapter}, hunter {hunter}, id {id}: {:?}",
                        g.animals
                    );
                    g.sync_story();
                    assert!(!g.animals.iter().any(|a| a.id == id));
                    assert_ne!(g.campaign.steps & bit, 0);
                }
            }
        }
    }

    #[test]
    fn nara_joins_only_after_safety_and_reassurance_in_both_branches() {
        for instinct in [Instinct::Restraint, Instinct::Threat] {
            let mut g = Game::new(1);
            g.chapter = 7;
            g.campaign.active = true;
            g.campaign.screenplay = 2;
            g.campaign.instinct = instinct;
            g.pride.recruited = true;
            g.pride.cub = instinct == Instinct::Restraint;
            g.pride.stores = 10;
            g.sync_story();
            g.animals.retain(|a| !CUB_PURSUERS.contains(&a.id));
            g.player.pos = PAINTED_STONES;
            g.campaign.guide = PAINTED_STONES;
            assert!(g.story_interact());
            assert_eq!(g.progress(), (1, 1));
            assert!(!g.hunter_available(1));
            assert!(!g.assign_duty(1, crate::pride::Duty::Forage));

            let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
            g.migrate_campaign();
            assert!(!g.campaign.nara_joined);
            assert_eq!(g.progress(), (1, 1));
            g.chapter = 8;
            g.sync_story();
            g.player.pos = NARA_SHADE;
            assert!(!g.hunter_available(1));
            assert!(
                g.field_actors()
                    .iter()
                    .any(|a| a.role == crate::narrative::FieldRole::Nara)
            );
            assert_eq!(
                g.field_actors()
                    .iter()
                    .filter(|a| a.role == crate::narrative::FieldRole::Cub)
                    .count(),
                usize::from(g.pride.cub)
            );
            g.mainline_roar();
            assert_eq!(g.campaign.steps & 4, 0);
            assert!(!g.story_interact());
            g.player.stalking = true;
            g.track_mainline(0.05);
            assert!(!g.story_interact());
            g.mainline_roar();
            assert!(!g.campaign.nara_joined);
            let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
            g.migrate_campaign();
            g.sync_story();
            assert!(!g.hunter_available(1));
            assert!(g.story_interact());
            assert!(g.hunter_available(1));
            assert_eq!(g.duty(1), crate::pride::Duty::Hunt);
            assert_eq!(g.progress(), (1, 1));
            let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
            g.migrate_campaign();
            assert!(g.hunter_available(1));
            assert_eq!(g.progress(), (1, 1));
        }
    }

    #[test]
    fn unfinished_reassurance_save_does_not_recruit_nara() {
        let mut g = Game::new(1);
        g.chapter = 8;
        g.campaign.active = true;
        g.campaign.screenplay = 2;
        g.campaign.nara_joined = true;
        g.campaign.steps = 3;
        g.story.chapter = 8;
        g.migrate_campaign();
        g.sync_story();
        assert!(!g.hunter_available(1));
        assert_eq!(g.active_duty(1), crate::pride::Duty::Idle);
        assert_eq!(g.campaign.steps, 2);
    }

    #[test]
    fn spotted_cub_rescue_can_be_retried_without_fighting_or_spending_food() {
        let terrain = World::new();
        let mut g = Game::default();
        g.chapter = CUB_RESCUE_CHAPTER;
        g.territories[0] = true;
        g.pride.recruited = true;
        g.pride.stores = 2;
        g.player.hunger = 60.;
        g.player.health = 66.;
        g.player.pos = CUB + V2::new(-4., 4.);
        g.pride.pos = CUB_TRACK;
        g.sync_story();
        for a in &mut g.animals {
            if CUB_PURSUERS.contains(&a.id) {
                a.pos = a.home;
                a.arrival = None;
            }
        }
        g.update(1. / 60., Control::default(), &terrain);
        assert!(matches!(g.cub_rescue(), Some(CubRescue::Spotted)));
        g.update(
            1. / 60.,
            Control {
                stalk: true,
                interact: true,
                ..Default::default()
            },
            &terrain,
        );
        assert!(!g.pride.cub);
        assert_eq!(g.pride.stores, 2);

        for waypoint in [CUB_TRACK, V2::new(46., -16.)] {
            for _ in 0..480 {
                let delta = waypoint - g.player.pos;
                if delta.len() < 1.5 {
                    break;
                }
                g.update(
                    1. / 60.,
                    Control {
                        movement: delta.unit(),
                        sprint: true,
                        ..Default::default()
                    },
                    &terrain,
                );
            }
        }
        assert!(
            g.player.pos.dist(CUB) > CUB_CHASE_LIMIT,
            "{:?}",
            g.player.pos
        );
        for _ in 0..240 {
            g.update(1. / 60., Control::default(), &terrain);
        }
        assert!(
            g.animals
                .iter()
                .filter(|a| CUB_PURSUERS.contains(&a.id))
                .all(|a| a.alive() && a.alert == 0.)
        );

        for _ in 0..1440 {
            let ready = matches!(g.cub_rescue(), Some(CubRescue::Ready));
            g.update(
                1. / 60.,
                Control {
                    movement: if ready {
                        V2::default()
                    } else {
                        (CUB - g.player.pos).unit()
                    },
                    stalk: true,
                    interact: ready,
                    ..Default::default()
                },
                &terrain,
            );
            if g.chapter > CUB_RESCUE_CHAPTER {
                break;
            }
        }
        assert_eq!(g.chapter, CUB_RESCUE_CHAPTER, "{:?}", g.player.pos);
        assert!(
            g.pride.cub && g.retreat.is_none(),
            "player {:?}, health {}, rescue {}, steps {}, guards {:?}",
            g.player.pos,
            g.player.health,
            g.pride.cub,
            g.campaign.steps,
            g.animals
                .iter()
                .filter(|a| CUB_PURSUERS.contains(&a.id))
                .map(|a| (a.pos, a.alert, a.health))
                .collect::<Vec<_>>()
        );
        g.player.pos = CUB;
        g.player.stalking = true;
        g.interact();
        assert!(g.choose_story_route(6, 0));
        assert_eq!(g.campaign.instinct, Instinct::Restraint);
        g.update(1. / 60., Control::default(), &terrain);
        assert_eq!(g.chapter, CUB_RESCUE_CHAPTER + 1);
        assert_eq!(g.stats.hyenas, 0);
        assert_eq!(g.pride.stores, 2);
    }

    #[test]
    fn shared_food_feeds_player_and_cub_without_a_balance_below_zero() {
        let mut g = Game::new(1);
        g.player.pos = V2::new(0., -15.);
        g.player.hunger = 20.;
        g.player.health = g.player.max_health() - 12.;
        g.pride.stores = 2;
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 2); // No early automatic meal.
        assert!(g.eat()); // The same food is available manually in the wild.
        assert_eq!((g.pride.stores, g.player.hunger), (1, 56.));

        g.chapter = 24;
        g.pride.cub = true;
        g.player.hunger = 20.;
        g.player.pos = CAMP;
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 1); // No unattended meals at the den.
        g.player.pos = V2::new(0., -15.);
        g.update_supplies(0.05);
        assert_eq!((g.pride.stores, g.player.hunger), (0, 56.));

        g.campaign.cub_food_clock = 1.;
        g.campaign.supply_cost = 1.;
        g.update_supplies(0.05);
        assert_eq!((g.pride.stores, g.pride.cub_fed), (0, 0));
        assert_eq!(g.pride.health, 120.);
        g.collect_food(2);
        g.player.pos = CAMP;
        g.campaign.cub_food_clock = 1.;
        g.update_supplies(0.);
        assert_eq!((g.pride.stores, g.pride.cub_fed), (1, 1));
    }

    #[test]
    fn prolonged_travel_keeps_a_cumulative_food_balance_across_reload() {
        let mut g = Game::new(1);
        g.chapter = 24;
        g.territories = [true; 3];
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.pride.recruited = true;
        g.pride.cub = true;
        g.player.pos = HERD_TRACKS[0];
        g.player.hunger = 71.8;
        g.pride.stores = 48;
        assert_eq!(g.members(), 5);
        assert_eq!(g.food_plan(), (0, 12));
        let mut balances = Vec::new();
        for index in 0..3 {
            let opening = g.pride.stores;
            let mut eaten = 0;
            for _ in 0..7200 {
                g.player.hunger -= 0.015;
                let before = g.campaign.meals;
                g.update_supplies(0.1);
                eaten += g.campaign.meals - before;
                assert!(g.player.hunger >= 35.9);
            }
            assert_eq!(eaten, 3);
            let settled = g.food_today();
            assert_eq!(settled.opening, 48);
            assert_eq!(settled.gathered, 0);
            assert_eq!(
                (settled.player_meals, settled.pride_meals),
                (3 * (index + 1), 9 * (index + 1))
            );
            assert_eq!(settled.closing(), g.pride.stores);
            assert_eq!(opening - g.pride.stores, 12);
            balances.push(g.pride.stores);
            let data = serde_json::to_vec(&g).unwrap();
            g = serde_json::from_slice(&data).unwrap();
            assert_eq!(g.food_today(), settled);
        }
        assert_eq!(balances, [36, 24, 12]);
    }

    #[test]
    fn all_regions_are_accessible_from_the_start_and_across_save() {
        let world = World::with_solids(vec![]);
        let body = Body::LION;
        for (before, after, start, destination, yaw) in [
            (5, 6, V2::new(20., -5.), V2::new(46., -5.), 1.57),
            (11, 12, V2::new(-10., -25.), V2::new(-10., -45.), 3.14),
            (17, 18, V2::new(4., -49.), V2::new(4., -65.), 3.14),
        ] {
            let mut g = Game::new(1);
            g.chapter = before;
            let (explored, _) = g
                .access()
                .move_body(&world, start, yaw, destination, yaw, body);
            assert!(g.access().contains(destination));
            assert!(explored.dist(destination) < 0.01);
            assert!(g.access().ridges().iter().all(Option::is_none));
            g.chapter = after;
            let g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            let (opened, _) = g
                .access()
                .move_body(&world, explored, yaw, destination, yaw, body);
            assert!(opened.dist(destination) < 0.01);
        }
    }

    #[test]
    fn story_actors_enter_only_when_needed_and_old_saves_are_protected() {
        let mut g = Game::new(1);
        assert!(
            !g.animals
                .iter()
                .any(|a| CUB_PURSUERS.contains(&a.id) || a.id == 40)
        );
        g.animals.push(Animal::new(40, Species::Rival, BOSS, 0.));
        g.animals.push(Animal::new(4, Species::Hyena, CUB, 0.));
        g.boss_dead = true;
        let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
        g.sync_story();
        assert!(!g.boss_dead);
        assert!(
            g.animals
                .iter()
                .filter(|a| a.id == 40 || a.id == 4)
                .all(|a| a.departure.is_some())
        );
        g.chapter = CUB_RESCUE_CHAPTER;
        g.sync_story();
        assert_eq!(
            g.animals
                .iter()
                .filter(|a| CUB_PURSUERS.contains(&a.id))
                .count(),
            2
        );
        g.animals
            .iter_mut()
            .filter(|a| CUB_PURSUERS.contains(&a.id))
            .for_each(|a| a.health = 0.);
        g.sync_story();
        assert!(
            g.animals
                .iter()
                .filter(|a| CUB_PURSUERS.contains(&a.id))
                .all(|a| !a.alive())
        );
        g.chapter = BOSS_CHAPTER;
        g.sync_story();
        assert_eq!(
            g.animals.iter().filter(|a| a.id == 40 && a.alive()).count(),
            1
        );
        g.sync_story();
        assert_eq!(g.animals.iter().filter(|a| a.id == 40).count(), 1);
    }

    #[test]
    fn landscape_recovers_with_story_and_survives_save() {
        let mut g = Game::new(1);
        for (chapter, visual, supplies) in [
            (0, [0., 0.], 0),
            (7, [0.55, 0.], 1),
            (9, [0.55, 0.], 1),
            (10, [0., 0.], 1),
            (16, [0., 0.], 1),
            (18, [0., 0.5], 2),
            (19, [0., 1.], 2),
            (24, [1., 1.], 2),
        ] {
            g.chapter = chapter;
            g.territories[0] = chapter >= 7;
            assert_eq!(g.landscape(), visual);
            assert_eq!(g.waters(), supplies);
            let loaded: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            assert_eq!(loaded.landscape(), visual);
        }
    }
}
