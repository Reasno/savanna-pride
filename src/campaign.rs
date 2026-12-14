use crate::{
    content::*,
    food::{FoodIn, FoodOut},
    game::*,
    math::V2,
    wild::RIVAL_DENS,
    world::*,
};
use serde::{Deserialize, Serialize};

pub const EAST_GATE: f32 = 31.;
pub const SOUTH_SLOPE: f32 = -34.;
pub const NORTH_GATE: f32 = -57.;
pub const OPEN_EAST: usize = 6;
pub const OPEN_SLOPE: usize = 12;
pub const OPEN_NORTH: usize = 18;
pub const CUB_RESCUE_CHAPTER: usize = 8;
pub(crate) const CUB_PURSUERS: [u32; 2] = [4, 5];
pub(crate) const CUB_RESCUE_REACH: f32 = 6.;
pub(crate) const CUB_CHASE_LIMIT: f32 = 21.;
pub const BOSS_CHAPTER: usize = 21;
pub(crate) const AMBUSH_ID: u32 = 103;
pub(crate) const AMBUSH_ZEBRA: V2 = V2::new(-32., 9.);
pub(crate) const AMBUSH_APPROACH: V2 = V2::new(-30., -7.);
pub(crate) const AMBUSH_SWEEP: V2 = V2::new(-38., 3.);
pub(crate) const AMBUSH_FLANK: V2 = V2::new(-36., 15.);
const SUNGRASS_GUARD: u32 = 105;
pub const HERD_ID: u32 = 118;
const SLOPE_GUARD: u32 = 120;
pub const DAY_SECONDS: f32 = 720.;
pub const CAMP_APPROACH: V2 = V2::new(0., 4.);
pub const EAST_BANK_TRAIL: [V2; 3] = [
    V2::new(STONES[0].x + 3.5, STONES[0].z - 3.),
    V2::new(EAST_GATE, 20.),
    V2::new(WATER.x - 5., WATER.z + 11.),
];
const EAST_BANK_APPROACH_RADIUS: f32 = 2.;
pub const FORD_PATH: V2 = V2::new(18., 11.);
pub const CUB_PATH: [V2; 3] = [V2::new(-19., -39.), LOOKOUT, CAMP_APPROACH];
pub const HERD_START: V2 = V2::new(-1., -44.);
pub const EAST_WATER_TRAIL: [V2; 3] = [SPRING_BANK, V2::new(-2., -39.), SIDE_SPRING];
const HERD_EXIT: V2 = V2::new(15., -48.);
const HERD_STANDOFF: f32 = 5.5;
const HERD_WALK_MAX: f32 = 4.7;
const HERD_STOP_DISTANCE: f32 = 1.3;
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
            Self::Stalk => Text("L2 · Stalk toward the cub", "按住 L2 潜行靠近幼狮"),
            Self::Spotted => Text(
                "Spotted · Fall back or fight",
                "被发现 · 退回水边或击退追兵",
            ),
            Self::Ready => Text("X  Rescue the cub", "X  救援幼狮"),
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
pub const WATER_CHOICES: [(V2, Text); 2] = [
    (SPRING, Text("X  Share", "X  共饮")),
    (SIDE_SPRING, Text("Y  Separate", "Y  分守")),
];
impl WaterPact {
    pub fn opening_reserve(self) -> u32 {
        match self {
            Self::Separate => 18,
            _ => 14,
        }
    }
    pub fn preview(self) -> Text {
        match self {
            Self::Shared => Text("Spring X · Ally, 14+ food", "泉边 X · 结盟，食物14份起"),
            Self::Separate => Text(
                "East trail Y · Guard fight, 18+ food",
                "东侧支道 Y · 战守卫，食物18份起",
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
    pub supply_income: f64,
    pub supply_cost: f64,
    pub cub_food_clock: f64,
    pub supply_clock: f64,
    pub dry_today: bool,
    pub dry_previous: bool,
    pub meals: u32,
    pub guide: V2,
    pub scenes_seen: u8,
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
        let p = world.resolve_body_with_limits(to, yaw, body, self.east, self.north);
        if self.body_clear(p, yaw, body) && world.body_clear(p, yaw, body) {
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
        self.site <= 3
            && u16::from(self.scenes_seen) < 1u16 << STORY_SCENES.len()
            && self.guide.finite()
            && self.guide.x.abs() < 110.
            && self.guide.z.abs() < 110.
            && [self.supply_income, self.supply_cost, self.cub_food_clock]
                .iter()
                .all(|v| (0.0..1.01).contains(v))
            && (0.0..=DAY_SECONDS as f64).contains(&self.supply_clock)
    }
}

impl Game {
    pub fn access(&self) -> Access {
        Access::for_chapter(self.chapter)
    }
    pub(crate) fn on_story_crossing(&self) -> bool {
        let player = self.player.pos;
        match self.chapter {
            13..=16 => player.dist(SPRING) < 18. || player.dist(HERD_BEND) < 11.,
            18..=20 => [STONES[2], HERD_TRACKS[0], HERD_TRACKS[1], RIDGE_RENDEZVOUS]
                .windows(2)
                .any(|pair| distance_to_segment(player, pair[0], pair[1]) < 9.),
            _ => false,
        }
    }
    pub fn waters(&self) -> u32 {
        if self.chapter >= OPEN_NORTH {
            2
        } else {
            u32::from(self.chapter >= OPEN_SLOPE)
        }
    }
    /// Surface recovery at Jade and Splitrock; secured supply is counted by waters().
    pub fn landscape(&self) -> [f32; 2] {
        if self.chapter >= 18 {
            let progress = self.water_recovery();
            [0.55 + 0.45 * progress, 0.5 + 0.5 * progress]
        } else {
            [
                if self.chapter >= 7 { 0.55 } else { 0. },
                if self.chapter >= 17 { 0.5 } else { 0. },
            ]
        }
    }
    pub fn members(&self) -> u32 {
        1 + u32::from(self.pride.recruited)
            + u32::from(self.pride.cub)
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
    pub(crate) fn migrate_campaign(&mut self) {
        if self.campaign.active {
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
        if !self.access().contains(self.pride.pos) {
            self.pride.pos = LOOKOUT;
        }
    }
    pub(crate) fn sync_story(&mut self) {
        // Story actors enter with their chapter, including when loading a save.
        self.animals.retain(|a| match a.id {
            4 | 5 => self.chapter >= CUB_RESCUE_CHAPTER,
            40 => self.chapter >= BOSS_CHAPTER,
            AMBUSH_ID => self.chapter >= 3,
            SUNGRASS_GUARD => self.chapter >= 5,
            HERD_ID => self.chapter >= 15,
            SLOPE_GUARD => self.chapter >= 17 && self.campaign.pact == WaterPact::Separate,
            _ => true,
        });
        if self.chapter < BOSS_CHAPTER {
            self.boss_dead = false;
        }
        if self.chapter == CUB_RESCUE_CHAPTER && !self.pride.cub {
            for (id, offset) in CUB_PURSUERS
                .into_iter()
                .zip([V2::new(-4., -2.), V2::new(4., 2.)])
            {
                if !self.animals.iter().any(|a| a.id == id) {
                    self.animals
                        .push(Animal::new(id, Species::Hyena, CUB + offset, id as f32));
                }
            }
        }
        if self.chapter == BOSS_CHAPTER
            && !self.boss_dead
            && !self.animals.iter().any(|a| a.id == 40)
        {
            self.animals
                .push(Animal::new(40, Species::Rival, self.boss_clue(), 3.));
        }
        if self.story.chapter == self.chapter {
            if self.chapter == 15 && !self.animals.iter().any(|a| a.id == HERD_ID) {
                self.animals
                    .push(Animal::new(HERD_ID, Species::Zebra, HERD_START, 2.));
            }
            return;
        }
        self.story = StoryState {
            chapter: self.chapter,
            start: self.stats.clone(),
            visited: 0,
        };
        self.campaign.flagged = false;
        self.campaign.site = 0;
        self.campaign.guide = match self.chapter {
            9 => NARA,
            10 | 11 => self.nara_at_ford(),
            23 => DISCOVERIES[5].0,
            _ => CAMP,
        };
        // 任务结束时让斑马沿河湾离开，倒下的动物留在原地。
        if self.chapter == 16 {
            if let Some(zebra) = self
                .animals
                .iter_mut()
                .find(|a| a.id == HERD_ID && a.alive())
            {
                zebra.begin_departure(HERD_EXIT);
            }
        }
        match self.chapter {
            3 => {
                self.animals
                    .push(Animal::new(AMBUSH_ID, Species::Zebra, AMBUSH_ZEBRA, 1.));
            }
            5 => self.animals.push(Animal::new(
                SUNGRASS_GUARD,
                Species::Hyena,
                STONES[0] + V2::new(5., -4.),
                1.,
            )),
            15 => self
                .animals
                .push(Animal::new(HERD_ID, Species::Zebra, HERD_START, 2.)),
            17 if self.campaign.pact == WaterPact::Separate => {
                let p = STONES[2] + V2::new(5., 3.);
                self.animals
                    .push(Animal::new(SLOPE_GUARD, Species::Nomad, p, 2.));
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
                        boss.pos = clue;
                    }
                }
            }
            _ => {}
        }
        self.save_due = true;
    }
    pub fn story_route(&self) -> &'static [V2] {
        const SPRING_ROUTE: [V2; 2] = [PAINTED_STONES, SPRING_BANK];
        match self.chapter {
            7 => std::slice::from_ref(&CUB_TRACK),
            12 => &SPRING_ROUTE,
            14 => &EAST_WATER_TRAIL[1..],
            19 => &HERD_TRACKS,
            23 => &CUB_PATH,
            _ => &[],
        }
    }
    pub(crate) fn ambush_zebra(&self) -> Option<(usize, &Animal)> {
        (self.chapter == 3)
            .then(|| {
                self.animals
                    .iter()
                    .enumerate()
                    .find(|(_, a)| a.id == AMBUSH_ID)
            })
            .flatten()
    }
    pub(crate) fn cub_rescue(&self) -> Option<CubRescue> {
        if self.chapter != CUB_RESCUE_CHAPTER || self.pride.cub {
            return None;
        }
        let p = self.player.pos;
        let mut guards_near = false;
        for a in self
            .animals
            .iter()
            .filter(|a| a.alive() && CUB_PURSUERS.contains(&a.id))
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
        let p = self.player.pos;
        match self.chapter {
            4 => self.at_den(),
            9 => !self.campaign.flagged && p.dist(NARA) < 6.,
            11 => p.dist(CAMP) < 6. && self.campaign.guide.dist(CAMP) < 9.,
            13 => p.dist(OVERLOOK) < 6.,
            16 => self.water_choice() == Some(WaterPact::Shared),
            18 => p.dist(HERD_TRACKS[0]) < 6.,
            20 => p.dist(RIDGE_RENDEZVOUS) < 6. && self.pride.stores >= 2,
            22 => p.dist(DISCOVERIES[5].0) < 6.,
            _ => false,
        }
    }
    pub(crate) fn water_choice(&self) -> Option<WaterPact> {
        if !self.choosing_water() {
            return None;
        }
        let [(spring, _), (side, _)] = WATER_CHOICES;
        let shared = self.player.pos.dist(spring);
        let separate = self.player.pos.dist(side);
        if separate < 7. && (shared >= 8. || separate < shared) {
            Some(WaterPact::Separate)
        } else if shared < 8. {
            Some(WaterPact::Shared)
        } else {
            None
        }
    }
    pub fn choosing_water(&self) -> bool {
        self.chapter == 16 && self.campaign.pact == WaterPact::Undecided
    }
    fn nara_at_ford(&self) -> V2 {
        if self.campaign.guide.dist(NACRE_FORD) < 6. {
            self.campaign.guide
        } else {
            NACRE_FORD
        }
    }
    pub(crate) fn story_interact(&mut self) -> bool {
        if !self.story_interaction_ready() {
            return false;
        }
        if self.chapter == 20 {
            self.spend_food(FoodOut::Share, 2);
        }
        if self.chapter == 4 {
            self.notice(Text(
                "Sena: Let's keep the trail to our den safe.",
                "塞娜：这就是我们的家了。我们得守住回来的路。",
            ));
        }
        if self.chapter == 16 {
            self.campaign.pact = WaterPact::Shared;
            self.notice(Text(
                "The cubs drink first. Our pride can wait.",
                "先让幼崽喝水。等它们喝够了，我们再过去。",
            ));
        }
        if self.chapter == 13 {
            self.notice(Text(
                "Sena: Listen. She has cubs behind her.",
                "塞娜：听，她身后有幼崽。",
            ));
        }
        self.campaign.flagged = true;
        self.save_due = true;
        true
    }
    pub fn story_guide(&self) -> Option<(V2, V2)> {
        match self.chapter {
            9 => Some((self.campaign.guide, NACRE_FORD)),
            10 => Some((self.nara_at_ford(), RIVAL_DENS[1].pos)),
            11 => Some((
                self.campaign.guide,
                if self.campaign.site == 0 {
                    FORD_PATH
                } else {
                    CAMP_APPROACH
                },
            )),
            23 => Some((
                self.campaign.guide,
                self.story_route()
                    .get(self.campaign.site as usize)
                    .copied()
                    .unwrap_or(CAMP),
            )),
            _ => None,
        }
    }
    pub fn guide_walking(&self) -> bool {
        self.story_guide().is_some_and(|(from, to)| {
            self.chapter != 10
                && (self.chapter != 9 || self.campaign.flagged)
                && from.dist(to) > 2.
                && from.dist(self.player.pos) < GUIDE_RANGE
        })
    }
    pub fn sneaking_to_cub(&self) -> bool {
        self.chapter == CUB_RESCUE_CHAPTER
            && self.player.stalking
            && self.player.pos.dist(CUB) < CUB_CHASE_LIMIT + 2.
    }
    fn escort_objective(&self) -> Option<(V2, Text)> {
        if self.chapter == 10 {
            return None;
        }
        let (from, to) = self.story_guide()?;
        if self.chapter == 9 && !self.campaign.flagged {
            return Some((from, Text("Meet Nara · X", "接应纳拉 · X")));
        }
        if self.chapter == 9 && from.dist(NACRE_FORD) < 6. {
            return Some((to, Text("Meet Nara at the ford", "到渡口与纳拉会合")));
        }
        if self.chapter == 11 && from.dist(CAMP) < 9. {
            return Some((
                CAMP_APPROACH,
                Text("Meet Nara at the den · X", "到营地接应纳拉 · X"),
            ));
        }
        let gap = from.dist(self.player.pos);
        let cub = self.chapter == 23;
        if gap >= GUIDE_RANGE {
            Some((
                from,
                if cub {
                    Text("Return to the waiting cub", "回去接等候的幼狮")
                } else {
                    Text("Return to Nara", "回去接等候的纳拉")
                },
            ))
        } else {
            let toward = to - from;
            // Keep the guide as the target when separated; give a point
            // farther down the route once the player has caught up.
            let lead = (7. - gap).clamp(0., 5.5).min(toward.len());
            let marker = from + toward.unit() * lead;
            Some((
                marker,
                if cub {
                    Text("Follow the cub", "跟幼狮一起走")
                } else {
                    Text("Stay close to Nara", "护送纳拉 · 跟紧她")
                },
            ))
        }
    }
    pub fn herd_route(&self) -> Option<(V2, V2, V2)> {
        if self.chapter != 15 {
            return None;
        }
        let zebra = self
            .animals
            .iter()
            .find(|a| a.id == HERD_ID && a.alive())?
            .pos;
        let behind = zebra - (HERD_BEND - zebra).unit() * HERD_STANDOFF;
        Some((behind, zebra, HERD_BEND))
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
    fn reached_east_bank(&self) -> bool {
        let p = self.player.pos;
        self.campaign.flagged
            || p.dist(EAST_BANK_TRAIL[1]) < EAST_BANK_APPROACH_RADIUS
            || p.x > EAST_GATE + EAST_BANK_APPROACH_RADIUS
    }
    pub(crate) fn track_story(&mut self, dt: f32, world: &World) {
        let p = self.player.pos;
        if self.chapter == OPEN_EAST && !self.campaign.flagged && self.reached_east_bank() {
            self.campaign.flagged = true;
            self.save_due = true;
        }
        let destination = self.story_route().get(self.campaign.site as usize).copied();
        if let Some(point) = destination {
            if p.dist(point) < 6. && (self.chapter != 23 || self.campaign.guide.dist(point) < 7.) {
                self.campaign.site += 1;
                self.emit(Event::Discover, point);
                self.save_due = true;
            }
        }
        if self.chapter == 11 && self.campaign.site == 0 && self.campaign.guide.dist(FORD_PATH) < 3.
        {
            self.campaign.site = 1;
            self.save_due = true;
        }
        if let Some((from, to)) = self.story_guide() {
            let d = to - from;
            if self.guide_walking() {
                let dir = d.unit();
                for offset in [0., 0.8, -0.8, 1.4, -1.4] {
                    let next = from + V2::from_angle(dir.angle() + offset) * (dt * 4.2);
                    let next = self
                        .access()
                        .move_body(
                            world,
                            from,
                            dir.angle(),
                            next,
                            dir.angle(),
                            Body::LION.scaled(0.65),
                        )
                        .0;
                    if next.dist(from) > dt * 1.5 {
                        self.campaign.guide = next;
                        break;
                    }
                }
            }
        }
        if self.chapter == 15
            && self
                .animals
                .iter()
                .any(|a| a.id == HERD_ID && a.alive() && a.pos.dist(HERD_BEND) < HERD_STOP_DISTANCE)
        {
            self.campaign.flagged = true;
        }
    }
    pub fn progress(&self) -> (u32, u32) {
        let flag = |v| (u32::from(v), 1);
        let route = self.story_route();
        if !route.is_empty() {
            return (
                self.campaign.site.min(route.len() as u8) as u32,
                route.len() as u32,
            );
        }
        match self.chapter {
            0 => flag(self.stats.food > 0),
            1 => flag(self.campaign.meals > 0),
            2 => flag(self.pride.recruited),
            3 => flag(self.stats.cooperative_hunts > self.story.start.cooperative_hunts),
            5 => flag(self.territories[0]),
            6 => flag(self.story.visited & 1 != 0),
            8 => flag(self.pride.cub),
            9 => flag(
                self.campaign.flagged
                    && self.campaign.guide.dist(NACRE_FORD) < 6.
                    && self.player.pos.dist(NACRE_FORD) < 9.,
            ),
            10 => {
                let guards = crate::wild::RIVAL_DENS[1].members;
                let defeated = if self.wild.dens_seen[1] {
                    guards.saturating_sub(self.rival_alive(1) as u32)
                } else {
                    0
                };
                (defeated + u32::from(self.territories[1]), guards + 1)
            }
            16 => flag(self.campaign.pact != WaterPact::Undecided),
            17 => flag(
                self.territories[2]
                    && (self.pride.pos.dist(STONES[2]) < 14. || !self.pride.recruited),
            ),
            21 => flag(self.boss_dead),
            4 | 11 | 13 | 15 | 18 | 20 | 22 => flag(self.campaign.flagged),
            _ => (1, 1),
        }
    }
    pub fn objective(&self) -> Option<(V2, Text)> {
        if self.water_scene_active() {
            return Some((
                crate::narrative::WATER_OUTLET,
                Text("See the spring outlet", "去泉岸看疏通水路"),
            ));
        }
        let p = self.player.pos;
        let at = |p, text| Some((p, text));
        let hunt = || {
            self.animals
                .iter()
                .filter(|a| self.access().contains(a.pos) && a.corpse > 0. && a.food > 0)
                .min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)))
                .map(|a| (a.pos, Text("Collect · X", "收集食物 · X")))
                .or_else(|| {
                    self.animals
                        .iter()
                        .filter(|a| {
                            self.access().contains(a.pos)
                                && a.active()
                                && !a.species.predator()
                                && a.id != HERD_ID
                        })
                        .min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)))
                        .map(|a| (a.pos, Text("Stalk · L2", "潜行接近 · L2")))
                })
        };
        if let Some(objective) = self.escort_objective() {
            return Some(objective);
        }
        if let Some(&pos) = self.story_route().get(self.campaign.site as usize) {
            return at(
                pos,
                if self.chapter == 7 {
                    Text("Look for small pawprints", "沿岸找幼狮的脚印")
                } else if self.chapter == OPEN_SLOPE {
                    if self.campaign.site == 0 {
                        Text("Find the painted rocks", "去坡口找彩绘岩")
                    } else {
                        Text("Follow the wet stone", "循石上水痕找泉眼")
                    }
                } else if self.chapter == 14 {
                    if self.campaign.site == 0 {
                        Text("Scout the spring bank", "勘察泉眼岸边的兽道")
                    } else {
                        Text("Follow the side trail", "前往东边的支道")
                    }
                } else if self.chapter == 19 {
                    Text("Follow the herd's tracks", "沿兽群的蹄印前进")
                } else {
                    Text("Follow the trail", "沿足迹前进")
                },
            );
        }
        match self.chapter {
            0 => hunt(),
            1 if self.pride.stores == 0 => hunt(),
            1 => None,
            2 => at(LOOKOUT, Text("Meet Sena · X", "结识塞娜 · X")),
            3 => {
                let zebra = self.ambush_zebra().map(|(_, a)| a);
                match zebra {
                    Some(a) if a.alive() && a.sena_hit && a.stun > 0. => at(
                        a.pos,
                        Text("Sena has it · A pounce", "塞娜拦住了它 · A 扑击"),
                    ),
                    Some(a) if a.alive() && a.alert > 0. => {
                        at(a.pos, Text("Close in and pounce · A", "追上斑马 · A 扑击"))
                    }
                    Some(a)
                        if a.alive() && (p.dist(a.pos) < 14. || p.dist(AMBUSH_APPROACH) < 4.) =>
                    {
                        at(a.pos, Text("L2 stalk · A pounce", "L2 潜行 · A 扑击"))
                    }
                    Some(a) if a.alive() => at(
                        AMBUSH_APPROACH,
                        Text("Move to the ambush point", "前往伏击点"),
                    ),
                    Some(a) if a.corpse > 0. && a.food > 0 => {
                        at(a.pos, Text("Collect · X", "收集食物 · X"))
                    }
                    _ => at(
                        AMBUSH_APPROACH,
                        Text("Wait for a zebra to return", "等斑马回到草地"),
                    ),
                }
            }
            4 => at(CAMP, CHAPTERS[4].hint),
            17 if self.territories[2] => at(
                STONES[2],
                Text("Meet Sena at the ridge stone", "到南坡领地石与塞娜会合"),
            ),
            5 | 10 | 17 => {
                let i = if self.chapter == 5 {
                    0
                } else if self.chapter == 10 {
                    1
                } else {
                    2
                };
                let stone = STONES[i];
                if i == 1 && self.player.roar == 0. && self.player.stamina >= 20. {
                    if let Some(guard) = self
                        .animals
                        .iter()
                        .find(|a| (210..220).contains(&a.id) && Self::outpost_guard_can_flee(a, p))
                    {
                        return at(
                            guard.pos,
                            Text("Y · Drive off wounded guards", "Y 吼退负伤守卫"),
                        );
                    }
                }
                self.animals
                    .iter()
                    .filter(|a| self.blocks_claim(a, i))
                    .min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)))
                    .map(|a| {
                        let hint = if i == 1 {
                            Text("Dodge, then counter", "闪避后反击")
                        } else {
                            Text("Drive off the guards", "击退领地守卫")
                        };
                        (a.pos, hint)
                    })
                    .or(at(stone, Text("Claim · Y", "宣示领地 · Y")))
            }
            OPEN_EAST if !self.reached_east_bank() => at(
                EAST_BANK_TRAIL[1],
                Text("Follow the path east", "沿草甸小路去东岸"),
            ),
            OPEN_EAST => at(EAST_BANK_TRAIL[2], Text("Drink · X", "岸边饮水 · X")),
            CUB_RESCUE_CHAPTER => self.cub_rescue().map(|state| (CUB, state.prompt())),
            13 => at(OVERLOOK, Text("Observe · X", "观察泉口 · X")),
            15 => self
                .herd_route()
                .map(|(behind, zebra, _)| (behind, self.herd_hint(zebra)))
                .or(at(
                    HERD_START,
                    Text("Wait for a zebra to return", "等斑马回到草地"),
                )),
            16 => at(
                if p.dist(SIDE_SPRING) < p.dist(SPRING) {
                    SIDE_SPRING
                } else {
                    SPRING
                },
                CHAPTERS[16].hint,
            ),
            18 => at(HERD_TRACKS[0], CHAPTERS[18].hint),
            20 if self.pride.stores < 2 => hunt().or(at(
                RIDGE_RENDEZVOUS,
                Text("Collect two meals", "收集两份食物"),
            )),
            20 => at(RIDGE_RENDEZVOUS, CHAPTERS[20].hint),
            21 => at(
                self.animals
                    .iter()
                    .find(|a| a.species == Species::Rival && a.alive())
                    .map_or(self.boss_clue(), |a| a.pos),
                Text("Intercept the ridge king", "拦住赤岩之王"),
            ),
            22 => at(
                DISCOVERIES[5].0,
                Text("Let the cub lead · X", "让幼狮带路 · X"),
            ),
            _ => None,
        }
    }
    pub fn objective_hint(&self) -> Text {
        if self.chapter == 1 && self.pride.stores > 0 {
            return CHAPTERS[1].hint;
        }
        self.objective().map(|o| o.1).unwrap_or(Text(
            "Follow new tracks into the wild",
            "沿着新的足迹探索旷野",
        ))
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
            1 => (210..220).contains(&a.id),
            2 => self.campaign.pact == WaterPact::Separate && a.id == SLOPE_GUARD,
            _ => false,
        }
    }
    pub(crate) fn prepare_claim(&mut self) {
        if self.water_choice() == Some(WaterPact::Separate) {
            self.campaign.pact = WaterPact::Separate;
            self.notice(Text(
                "Separate water paths. Meet Sena at the ridge.",
                "各守一条水道。去南坡与塞娜会合。",
            ));
            self.save_due = true;
        }
    }
    pub(crate) fn story_reward(&mut self, chapter: usize) {
        match chapter {
            5 => self.notice(Text(
                "Sena: Follow the reeds to find water for our home.",
                "塞娜：沿芦苇走，找能养活新家的水。",
            )),
            8 => self.notice(Text(
                "Small paws, a place by the den.",
                "小小脚印，有了回家的方向。",
            )),
            11 => {
                self.add_food(FoodIn::Gift, 5);
                self.notice(Text(
                    "Nara brought five portions home. Look for water at the painted rocks.",
                    "纳拉带回五份食物。去彩绘岩寻找水痕。",
                ));
            }
            17 => {
                self.narrative.water_scene = Some(0.);
                self.remember_dialogue(20, true);
                let reserve = self.campaign.pact.opening_reserve();
                self.add_food(FoodIn::Gift, reserve.saturating_sub(self.pride.stores));
                self.pride.cub_fed = self.pride.cub_fed.max(6);
                self.notice(Text(
                    "Sena is clearing the spring outlet. Follow her to the bank.",
                    "塞娜正在疏通泉口。去泉岸看水流恢复。",
                ));
            }
            18 => self.notice(Text(
                "The hoofprints turn east, away from the cubs' den.",
                "蹄印向东拐了，避开了幼狮的巢穴。",
            )),
            20 if self.campaign.pact == WaterPact::Shared => self.notice(Text(
                "Ash sent a warning: the ridge king follows the herd.",
                "灰烬狮群来报：赤岩之王跟着兽群。",
            )),
            20 => self.notice(Text(
                "Tavi found the ridge king's tracks on the side trail. He is following the herd.",
                "塔维在侧道发现了赤岩之王的脚印。他也在追兽群。",
            )),
            _ => {}
        }
    }
    pub(crate) fn update_supplies(&mut self, dt: f32) {
        let (income, need) = self.food_plan();
        if self.campaign.supply_clock == 0. {
            self.sync_food_log();
        }
        self.campaign.supply_clock += dt as f64;
        if !self.work_paused() {
            self.campaign.supply_income += dt as f64 * income as f64 / DAY_SECONDS as f64;
        }
        let cub_ration = u32::from(self.pride.cub);
        self.campaign.supply_cost +=
            dt as f64 * (need - 3 - cub_ration) as f64 / DAY_SECONDS as f64;
        self.campaign.cub_food_clock += dt as f64 * cub_ration as f64 / DAY_SECONDS as f64;
        if self.campaign.supply_income >= 1. && !self.work_paused() {
            self.campaign.supply_income -= 1.;
            self.add_food(FoodIn::Forage, 1);
            self.save_due = true;
        }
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
        if self.waters() == 2
            && !self.at_den()
            && self.player.hunger < 36.
            && self.pride.stores > 0
            && self.wild.meal_cooldown == 0.
        {
            self.eat();
        }
        if self.campaign.supply_clock >= DAY_SECONDS as f64 {
            self.campaign.supply_clock -= DAY_SECONDS as f64;
            self.close_food_day();
            self.wild.raid_checked = false;
            let was_dry = self.campaign.dry_today;
            self.campaign.dry_today =
                self.waters() == 2 && !was_dry && !self.campaign.dry_previous && self.rng % 5 == 0;
            self.campaign.dry_previous = was_dry;
            let mut rng = crate::math::Rng(self.rng);
            rng.next_u32();
            self.rng = rng.0;
            self.save_due = true;
        }
        self.time = (self.campaign.supply_clock as f32).min(DAY_SECONDS.next_down());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_painted_ridge_route_reaches_observation_and_both_trails() {
        let terrain = World::new();
        for time in [90., 130., 175.] {
            let mut g = Game::default();
            g.chapter = OPEN_SLOPE;
            g.territories = [true, true, false];
            g.campaign.supply_clock = time;
            g.pride.recruited = true;
            g.pride.cub = true;
            g.pride.stores = 7;
            g.pride.pos = V2::new(3.1, 4.2);
            g.player.pos = V2::new(5.4, 6.15);
            g.player.health = 42.;
            g.player.hunger = 52.;
            assert_eq!(g.objective_pos(), PAINTED_STONES);
            for _ in 0..1600 {
                let delta = g.objective_pos() - g.player.pos;
                g.update(
                    1. / 60.,
                    Control {
                        movement: delta.unit(),
                        interact: g.story_interaction_ready(),
                        stalk: delta.len() < 15.,
                        ..Default::default()
                    },
                    &terrain,
                );
                if g.chapter >= 15 {
                    break;
                }
            }
            assert_eq!(g.chapter, 15, "start clock {time}");
            assert_eq!(
                (g.player.health, g.pride.stores),
                (42., 7),
                "start clock {time}"
            );
            assert_eq!(g.campaign.pact, WaterPact::Undecided);
            assert_eq!(g.food_plan(), (6, 8));
        }
    }

    #[test]
    fn the_northern_route_bypasses_patrols_and_reaches_the_scout_on_both_pacts() {
        let terrain = World::new();
        for pact in [WaterPact::Shared, WaterPact::Separate] {
            for time in [120., 180., 240.] {
                let mut g = Game::default();
                g.chapter = OPEN_NORTH;
                g.territories = [true; 3];
                g.campaign.pact = pact;
                g.campaign.supply_clock = time;
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.cub_fed = 6;
                g.pride.stores = pact.opening_reserve();
                g.pride.pos = V2::new(-20., -44.);
                g.player.pos = V2::new(-22., -47.);
                g.player.health = 45.;
                g.player.hunger = 65.;
                for _ in 0..900 {
                    if g.chapter == BOSS_CHAPTER {
                        break;
                    }
                    let near = g.story_interaction_ready();
                    let delta = g.objective_pos() - g.player.pos;
                    g.update(
                        1. / 60.,
                        Control {
                            movement: if near { V2::default() } else { delta.unit() },
                            interact: near,
                            ..Default::default()
                        },
                        &terrain,
                    );
                }
                assert_eq!(g.chapter, BOSS_CHAPTER, "{pact:?} at {time}");
                assert_eq!(g.player.health, 45.);
                assert_eq!(g.food_today().shared, 2);
                assert_eq!(
                    g.rival_alive(2),
                    if pact == WaterPact::Separate { 3 } else { 0 }
                );
            }
        }
    }

    #[test]
    fn the_marked_east_bank_trail_reaches_water_without_pulling_patrols() {
        let terrain = World::new();
        for time in [30., 60., 90.] {
            let mut g = Game::default();
            g.chapter = OPEN_EAST;
            g.territories[0] = true;
            g.campaign.supply_clock = time;
            g.pride.recruited = true;
            g.pride.stores = 2;
            g.pride.pos = EAST_BANK_TRAIL[0] + V2::new(-2., -2.);
            g.player.pos = EAST_BANK_TRAIL[0];
            g.player.health = 66.;
            g.player.hunger = 60.;
            assert_eq!(g.objective_pos(), EAST_BANK_TRAIL[1]);
            for _ in 0..1200 {
                let delta = g.objective_pos() - g.player.pos;
                let reached_shore = g.campaign.flagged && delta.len() < 1.3;
                g.update(
                    1. / 60.,
                    Control {
                        movement: if reached_shore {
                            V2::default()
                        } else {
                            delta.unit()
                        },
                        interact: reached_shore,
                        ..Default::default()
                    },
                    &terrain,
                );
                if g.chapter == OPEN_EAST + 1 {
                    break;
                }
            }
            assert_eq!(
                g.chapter,
                OPEN_EAST + 1,
                "start clock {time}, pos {:?}, goal {:?}, flag {}, hp {}, speed {}, yaw {}, pride {:?}, clear {}, solid {:?}, threats {:?}",
                g.player.pos,
                g.objective_pos(),
                g.campaign.flagged,
                g.player.health,
                g.player.speed,
                g.player.yaw,
                g.pride.pos,
                terrain.body_clear(g.player.pos, g.player.yaw, Body::LION),
                terrain.nearest_gap(g.player.pos),
                g.animals
                    .iter()
                    .filter(|a| a.pos.dist(g.player.pos) < 5.)
                    .map(|a| (a.id, a.pos, a.alert))
                    .collect::<Vec<_>>()
            );
            assert_eq!(g.player.health, 66., "start clock {time}");
            assert_eq!(g.stats.drinks, 1);
            assert_eq!(g.pride.stores, 2);
        }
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
        assert_eq!(g.chapter, CUB_RESCUE_CHAPTER + 1, "{:?}", g.player.pos);
        assert!(g.pride.cub && g.retreat.is_none());
        assert_eq!(g.stats.hyenas, 0);
        assert_eq!(g.pride.stores, 2);
    }

    #[test]
    fn shared_food_feeds_player_and_cub_without_a_balance_below_zero() {
        let mut g = Game::new(1);
        g.player.pos = V2::new(0., -15.);
        g.player.hunger = 20.;
        g.pride.stores = 2;
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 2); // No early automatic meal.
        assert!(g.eat()); // The same food is available manually in the wild.
        assert_eq!((g.pride.stores, g.player.hunger), (1, 56.));

        g.chapter = OPEN_NORTH;
        g.pride.cub = true;
        g.wild.meal_cooldown = 0.;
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
        g.interact();
        assert_eq!((g.pride.stores, g.pride.cub_fed), (1, 1));
    }

    #[test]
    fn opened_territories_support_three_days_of_travel_without_hunting() {
        let mut g = Game::new(1);
        g.chapter = OPEN_NORTH;
        g.pride.recruited = true;
        g.pride.cub = true;
        g.player.pos = HERD_TRACKS[0];
        g.player.hunger = 71.8;
        g.pride.stores = 12;
        assert_eq!(g.members(), 6);
        assert_eq!(g.food_plan(), (16, 12));
        let mut balances = Vec::new();
        for (index, dry) in [false, true, false].into_iter().enumerate() {
            g.campaign.dry_today = dry;
            let opening = g.pride.stores;
            let mut eaten = 0;
            for _ in 0..7200 {
                g.wild.meal_cooldown = (g.wild.meal_cooldown - 0.1).max(0.);
                g.player.hunger -= 0.015;
                let before = g.campaign.meals;
                g.update_supplies(0.1);
                eaten += g.campaign.meals - before;
                assert!(g.player.hunger >= 35.9);
            }
            assert_eq!(eaten, 3);
            let settled = g
                .food_yesterday()
                .expect("day closed when the supply clock rolled over");
            assert_eq!(settled.day, index as u32 + 1);
            assert_eq!(settled.opening, opening);
            assert_eq!(settled.gathered, if dry { 10 } else { 16 });
            assert_eq!((settled.player_meals, settled.pride_meals), (3, 9));
            assert_eq!(settled.closing(), g.pride.stores);
            assert_eq!(g.food_today().opening, g.pride.stores);
            balances.push(g.pride.stores);
            let data = serde_json::to_vec(&g).unwrap();
            g = serde_json::from_slice(&data).unwrap();
            assert_eq!(g.food_yesterday(), Some(settled));
        }
        assert_eq!(balances, [16, 14, 18]);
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
        assert!(!g.animals.iter().any(|a| a.id == 40 || a.id == 4));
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
            (7, [0.55, 0.], 0),
            (16, [0.55, 0.], 1),
            (17, [0.55, 0.5], 1),
            (18, [1., 1.], 2),
        ] {
            g.chapter = chapter;
            assert_eq!(g.landscape(), visual);
            assert_eq!(g.waters(), supplies);
            let loaded: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            assert_eq!(loaded.landscape(), visual);
        }
    }

    #[test]
    fn each_story_guide_can_walk_its_real_terrain_route() {
        let world = World::new();
        for chapter in [9, 11, 23] {
            let mut g = Game::new(1);
            g.chapter = chapter;
            g.sync_story();
            g.campaign.flagged = chapter == 9;
            for _ in 0..2200 {
                let Some((from, _)) = g.story_guide() else {
                    break;
                };
                g.player.pos = from + V2::new(0., -3.);
                g.track_story(0.05, &world);
                if g.progress().0 == g.progress().1
                    || chapter == 11 && g.campaign.guide.dist(CAMP) < 6.
                {
                    break;
                }
            }
            if chapter == 11 {
                g.player.pos = CAMP;
                assert!(
                    g.story_interact(),
                    "den escort at {:?} leg {}",
                    g.campaign.guide,
                    g.campaign.site
                );
            }
            assert_eq!(
                g.progress().0,
                g.progress().1,
                "guide stuck in chapter {} at {:?}",
                chapter + 1,
                g.campaign.guide
            );
        }
    }
}
