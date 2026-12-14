use crate::{
    campaign::*,
    content::*,
    food::{FoodIn, FoodLedger, FoodOut},
    math::*,
    pride::{self, Duty},
    world::*,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum Species {
    Gazelle,
    Zebra,
    Warthog,
    Buffalo,
    Giraffe,
    Elephant,
    Hyena,
    Rival,
    Nomad,
}
impl Species {
    pub fn model_name(self) -> &'static str {
        match self {
            Self::Gazelle => "gazelle",
            Self::Zebra => "zebra",
            Self::Warthog => "warthog",
            Self::Buffalo => "buffalo",
            Self::Giraffe => "giraffe",
            Self::Elephant => "elephant",
            Self::Hyena => "hyena",
            Self::Rival => "lion",
            Self::Nomad => "lioness",
        }
    }
    fn stride_phase(self, phase: &mut f32, speed: f32, dt: f32) {
        crate::gait::advance(
            phase,
            self.model_name(),
            speed,
            dt,
            if self == Self::Rival { 1.28 } else { 1. },
            false,
        );
    }
    pub fn large(self) -> bool {
        matches!(self, Self::Giraffe | Self::Elephant)
    }
    pub fn body(self) -> Body {
        if self.large() {
            return Body {
                back: 1.65,
                front: 1.9,
                radius: if self == Self::Elephant { 1.05 } else { 0.72 },
            };
        }
        if matches!(self, Self::Rival | Self::Nomad) {
            Body::LION.scaled(if self == Self::Rival { 1.28 } else { 1. })
        } else {
            Body {
                back: 0.85,
                front: 1.0,
                radius: if self == Self::Buffalo { 0.8 } else { 0.52 },
            }
        }
    }
    pub fn name(self) -> Text {
        match self {
            Self::Gazelle => Text("Gazelle", "瞪羚"),
            Self::Zebra => Text("Zebra", "斑马"),
            Self::Warthog => Text("Warthog", "疣猪"),
            Self::Buffalo => Text("Buffalo", "水牛"),
            Self::Giraffe => Text("Giraffe", "长颈鹿"),
            Self::Elephant => Text("Elephant", "大象"),
            Self::Hyena => Text("Hyena", "鬣狗"),
            Self::Rival => Text("Ridge king", "赤岩之王"),
            Self::Nomad => Text("Rival pride", "敌对狮群"),
        }
    }
    pub fn health(self) -> f32 {
        match self {
            Self::Gazelle => 34.,
            Self::Zebra => 64.,
            Self::Warthog => 86.,
            Self::Buffalo => 180.,
            Self::Giraffe => 520.,
            Self::Elephant => 780.,
            Self::Hyena => 96.,
            Self::Rival => 360.,
            Self::Nomad => 155.,
        }
    }
    pub fn food(self) -> u32 {
        match self {
            Self::Gazelle => 1,
            Self::Zebra => 2,
            Self::Warthog => 2,
            Self::Buffalo => 4,
            Self::Giraffe => 6,
            Self::Elephant => 8,
            Self::Hyena | Self::Rival | Self::Nomad => 0,
        }
    }
    pub fn speed(self) -> f32 {
        match self {
            Self::Gazelle => 6.9,
            Self::Zebra => 6.3,
            Self::Warthog => 3.8,
            Self::Buffalo => 3.6,
            Self::Giraffe => 5.2,
            Self::Elephant => 4.1,
            Self::Hyena => 4.9,
            Self::Rival => 5.,
            Self::Nomad => 5.7,
        }
    }
    pub fn predator(self) -> bool {
        matches!(self, Self::Hyena | Self::Rival | Self::Nomad)
    }
    pub fn dangerous(self) -> bool {
        matches!(
            self,
            Self::Warthog
                | Self::Buffalo
                | Self::Giraffe
                | Self::Elephant
                | Self::Hyena
                | Self::Rival
                | Self::Nomad
        )
    }
    pub fn damage(self) -> f32 {
        match self {
            Self::Warthog => 14.,
            Self::Buffalo => 25.,
            Self::Giraffe => 42.,
            Self::Elephant => 48.,
            Self::Hyena => 17.,
            Self::Rival => 34.,
            Self::Nomad => 24.,
            _ => 0.,
        }
    }
    pub fn xp(self) -> u32 {
        match self {
            Self::Gazelle => 18,
            Self::Zebra => 25,
            Self::Warthog => 32,
            Self::Buffalo => 58,
            Self::Giraffe => 95,
            Self::Elephant => 135,
            Self::Hyena => 30,
            Self::Rival => 150,
            Self::Nomad => 45,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Animal {
    pub id: u32,
    pub species: Species,
    pub pos: V2,
    pub home: V2,
    pub yaw: f32,
    pub health: f32,
    pub alert: f32,
    pub windup: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    strike_path: Option<(V2, V2)>,
    #[serde(default)]
    pub charge: f32,
    #[serde(default)]
    pub charge_hit: bool,
    #[serde(default)]
    pub rush: bool,
    #[serde(default)]
    pub stun: f32,
    #[serde(default)]
    pub stagger_resist: f32,
    #[serde(default)]
    pub knock: V2,
    pub cooldown: f32,
    pub corpse: f32,
    pub food: u32,
    pub respawn: f32,
    pub phase: f32,
    pub speed: f32,
    #[serde(skip)]
    pub(crate) navigation: Navigation,
    #[serde(default)]
    pub sena_hit: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub departure: Option<V2>,
}
impl Animal {
    pub(crate) fn new(id: u32, species: Species, pos: V2, phase: f32) -> Self {
        let pos = constrain_to_perimeter(pos, phase, species.body());
        Self {
            id,
            species,
            pos,
            home: pos,
            yaw: phase,
            health: species.health(),
            alert: 0.,
            windup: 0.,
            strike_path: None,
            charge: 0.,
            charge_hit: false,
            rush: false,
            stun: 0.,
            stagger_resist: 0.,
            knock: V2::default(),
            cooldown: 0.,
            corpse: 0.,
            food: 0,
            respawn: 0.,
            phase,
            speed: 0.,
            navigation: Navigation::default(),
            sena_hit: false,
            departure: None,
        }
    }
    pub fn alive(&self) -> bool {
        self.health > 0.
    }
    pub(crate) fn active(&self) -> bool {
        self.alive() && self.departure.is_none()
    }
    pub(crate) fn begin_departure(&mut self, to: V2) {
        self.departure = Some(to);
        self.alert = 0.;
        self.windup = 0.;
        self.charge = 0.;
        self.stun = 0.;
        self.strike_path = None;
    }
    pub fn picked_clean(&self) -> bool {
        !self.alive() && self.species.food() > 0 && self.food == 0
    }
    fn recovery(&self) -> f32 {
        if self.species.large() {
            1.65
        } else if self.species == Species::Rival {
            2.05
        } else {
            1.35
        }
    }
    pub fn strike_timer(&self) -> f32 {
        if self.strike_path.is_none() {
            return 0.;
        }
        let elapsed = if self.windup > 0. {
            BITE_CONTACT - self.windup
        } else {
            BITE_CONTACT + self.recovery() - self.cooldown
        };
        (BITE_CYCLE - elapsed).clamp(0., BITE_CYCLE)
    }
    pub fn strike_lift(&self) -> f32 {
        if self.species.predator() {
            bite_arc(self.strike_timer()).1 * 0.85
        } else {
            0.
        }
    }
    fn melee_travel(&self) -> f32 {
        if self.species.predator() { 1.55 } else { 1.15 }
    }
    fn melee_at(&self, from: V2) -> MeleeStrike {
        let forward = V2::from_angle(self.yaw);
        let nose = from
            + forward
                * match self.species {
                    Species::Rival => 2.75,
                    Species::Nomad => 2.2,
                    Species::Giraffe | Species::Elephant => 2.9,
                    _ => 1.72,
                };
        MeleeStrike {
            from,
            nose,
            forward,
            radius: if self.species.large() { 1.05 } else { 0.66 },
            limit: if self.species.large() {
                5.8
            } else if self.species == Species::Rival {
                5.1
            } else {
                4.1
            },
        }
    }
    pub fn melee_telegraph(&self, world: &World, access: Access) -> Option<MeleeStrike> {
        if !self.alive()
            || !self.species.dangerous()
            || self.windup <= 0.
            || self.species == Species::Rival && self.rush
        {
            return None;
        }
        let origin = self.strike_path.map_or(self.pos, |(start, _)| start);
        let end = origin + V2::from_angle(self.yaw) * self.melee_travel();
        let from = if access.contains(end)
            && world.body_clear(end, self.yaw, self.species.body())
            && world.melee_clear(self.pos, end)
        {
            end
        } else {
            self.pos
        };
        Some(self.melee_at(from))
    }
    pub fn charge_lane(&self) -> Option<ChargeLane> {
        if self.species != Species::Rival
            || !self.alive()
            || !(self.rush && self.windup > 0. || self.charge > 0.)
        {
            return None;
        }
        let seconds = if self.windup > 0. {
            CHARGE_TIME
        } else {
            self.charge
        };
        let forward = V2::from_angle(self.yaw);
        let offset = self.pos - self.home;
        let along = offset.dot(forward);
        let to_edge = ((RIVAL_CHASE_LIMIT * RIVAL_CHASE_LIMIT - offset.dot(offset)
            + along * along)
            .max(0.)
            .sqrt()
            - along)
            .max(0.);
        Some(ChargeLane {
            start: self.pos,
            forward,
            length: (seconds * CHARGE_SPEED).min(to_edge) + CHARGE_NOSE + CHARGE_RADIUS,
            half_width: Body::LION.radius + CHARGE_RADIUS,
        })
    }
}

const CHARGE_TIME: f32 = 0.68;
const CHARGE_SPEED: f32 = 17.;
const CHARGE_NOSE: f32 = 2.15;
const CHARGE_RADIUS: f32 = 1.05;
const RIVAL_COUNTER_UNTIL: f32 = 0.85;
const RIVAL_CHASE_LIMIT: f32 = 18.;
const RIVAL_ESCAPE_LIMIT: f32 = 24.;
const DODGE_STAMINA: f32 = 9.;
pub const DODGE_FLIGHT: f32 = 0.32;
pub const DODGE_SPEED: f32 = 2.4 / DODGE_FLIGHT;
pub const DODGE_DURATION: f32 = 0.24;
pub const DODGE_GRAVITY: f32 = 17.;
pub const DODGE_LAUNCH_SPEED: f32 = DODGE_GRAVITY * DODGE_FLIGHT * 0.5;
pub const JUMP_LAND_TIME: f32 = 0.18;
const SENA_STRIKE_INTERVAL: f32 = 1.2;
const PACK_SETTLE_SECONDS: f32 = 0.93;
const HYENA_PATROL_RADIUS: f32 = 17.;
const HYENA_PATROL_ESCAPE: f32 = 24.;

#[derive(Clone, Copy, Debug)]
pub struct MeleeStrike {
    pub from: V2,
    pub nose: V2,
    pub forward: V2,
    pub radius: f32,
    limit: f32,
}
impl MeleeStrike {
    fn threatens(self, player: &Player, world: &World) -> bool {
        let delta = player.pos - self.from;
        delta.len() < self.limit
            && delta.unit().dot(self.forward) > 0.25
            && Body::LION
                .closest(player.pos, player.yaw, self.nose)
                .dist(self.nose)
                <= Body::LION.radius + self.radius
            && world.melee_clear(self.from, player.pos)
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ChargeLane {
    pub start: V2,
    pub forward: V2,
    pub length: f32,
    pub half_width: f32,
}
impl ChargeLane {
    fn threatens(self, player: &Player) -> bool {
        if (player.pos - self.start).dot(self.forward) < -0.3 {
            return false;
        }
        let travel = Body {
            back: 0.,
            front: self.length - CHARGE_RADIUS,
            radius: CHARGE_RADIUS + 0.25,
        };
        body_contact(
            (self.start, self.forward.angle(), travel),
            (player.pos, player.yaw, Body::LION),
        )
        .1 > 0.
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CombatCue {
    Dodge,
    Sidestep,
    WaitClear,
    Counter,
}

#[derive(Clone, Copy, Debug)]
pub struct CombatHint {
    pub cue: CombatCue,
    pub source: V2,
}
impl CombatHint {
    pub fn bearing(self, from: V2, view_yaw: f32) -> Text {
        let dir = (self.source - from).unit();
        let ahead = V2::from_angle(view_yaw);
        if dir.dot(ahead) <= -0.7 {
            Text("Behind you", "身后来袭")
        } else if dir.dot(ahead) >= 0.7 {
            Text("Ahead", "前方来袭")
        } else if dir.dot(V2::new(-ahead.z, ahead.x)) > 0. {
            Text("On your right", "右侧来袭")
        } else {
            Text("On your left", "左侧来袭")
        }
    }
}
impl CombatCue {
    pub fn prompt(self, stamina: f32) -> Text {
        match self {
            Self::Sidestep if stamina < DODGE_STAMINA => {
                Text("Move sideways · low stamina", "横向避开 · 体力不足")
            }
            Self::Sidestep => Text("Direction + B · Sidestep charge", "方向 + B · 侧闪冲锋"),
            Self::Dodge if stamina < DODGE_STAMINA => {
                Text("Back away · low stamina", "后撤避开 · 体力不足")
            }
            Self::Dodge => Text("Direction + B · Dodge", "方向 + B · 闪避来袭"),
            Self::WaitClear => Text("Stay clear until the charge ends", "避开冲锋路线，等他停下"),
            Self::Counter if stamina < 6. => Text("Recover stamina", "恢复体力"),
            Self::Counter => Text("A · Counter while open", "A · 趁收招反击"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Companion {
    pub pos: V2,
    pub yaw: f32,
    pub health: f32,
    pub cooldown: f32,
    #[serde(skip)]
    pub speed: f32,
    #[serde(skip)]
    pub stride_phase: f32,
    #[serde(skip)]
    pub(crate) navigation: Navigation,
}
impl Companion {
    pub fn scale(i: usize) -> f32 {
        if i == 3 { 0.99 } else { 0.8 }
    }
    pub fn strike_timer(&self) -> f32 {
        (self.cooldown - SENA_STRIKE_INTERVAL + BITE_CYCLE - BITE_CONTACT).max(0.)
    }
}
fn home_companions() -> [Companion; 3] {
    std::array::from_fn(|i| Companion {
        pos: CAMP + V2::new(-8. + i as f32 * 7., -4.),
        yaw: 0.,
        health: 120.,
        cooldown: 0.,
        speed: 0.,
        stride_phase: 0.,
        navigation: Navigation::default(),
    })
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pride {
    pub recruited: bool,
    pub pos: V2,
    pub yaw: f32,
    pub health: f32,
    pub cooldown: f32,
    #[serde(skip)]
    pub speed: f32,
    #[serde(skip)]
    pub stride_phase: f32,
    #[serde(skip)]
    pub(crate) navigation: Navigation,
    pub command: Duty,
    #[serde(default = "pride::home_duties")]
    pub home_duties: [Duty; 3],
    #[serde(default = "home_companions")]
    pub companions: [Companion; 3],
    pub cub: bool,
    pub cub_fed: u32,
    pub stores: u32,
}
impl Default for Pride {
    fn default() -> Self {
        Self {
            recruited: false,
            pos: LOOKOUT,
            yaw: 0.,
            health: 120.,
            cooldown: 0.,
            speed: 0.,
            stride_phase: 0.,
            navigation: Navigation::default(),
            command: Duty::Hunt,
            home_duties: pride::home_duties(),
            companions: home_companions(),
            cub: false,
            cub_fed: 0,
            stores: 0,
        }
    }
}
impl Pride {
    pub fn strike_timer(&self) -> f32 {
        (self.cooldown - SENA_STRIKE_INTERVAL + BITE_CYCLE - BITE_CONTACT).max(0.)
    }

    pub fn cub_stage(&self) -> u32 {
        if self.cub_fed >= 18 {
            2
        } else if self.cub_fed >= 6 {
            1
        } else {
            0
        }
    }
}

pub const BITE_CYCLE: f32 = 0.52;
pub const BITE_CONTACT: f32 = 0.18;
const BITE_LANDED: f32 = 0.46;
pub const BITE_DISTANCE: f32 = 1.65;

/// Forward travel and height above the ground for the attack's two bounds.
pub fn bite_arc(remaining: f32) -> (f32, f32) {
    let t = BITE_CYCLE - remaining;
    if t < 0.025 || t >= BITE_LANDED {
        return (0., 0.);
    }
    let (u, returning) = if t < BITE_CONTACT {
        ((t - 0.025) / (BITE_CONTACT - 0.025), false)
    } else if t < 0.23 {
        return (1., 0.);
    } else {
        ((t - 0.23) / (BITE_LANDED - 0.23), true)
    };
    let s = u * u * (3. - 2. * u);
    (
        if returning { 1. - s } else { s },
        4. * u * (1. - u) * if returning { 0.40 } else { 0.78 },
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Player {
    pub pos: V2,
    pub yaw: f32,
    pub health: f32,
    pub stamina: f32,
    pub hunger: f32,
    pub xp: u32,
    pub level: u32,
    pub points: u32,
    pub skills: [u32; 3],
    pub coat: u32,
    pub jump: f32,
    pub jump_v: f32,
    #[serde(skip)]
    pub landing: f32,
    pub attack: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bite_origin: Option<V2>,
    #[serde(skip)]
    bite_held: bool,
    pub roar: f32,
    pub invulnerable: f32,
    #[serde(default)]
    pub evade: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    dodge_direction: Option<V2>,
    pub speed: f32,
    pub phase: f32,
    pub stalking: bool,
}
impl Default for Player {
    fn default() -> Self {
        Self {
            pos: CAMP + V2::new(0., -6.),
            yaw: 0.,
            health: 100.,
            stamina: 100.,
            hunger: 36.,
            xp: 0,
            level: 1,
            points: 0,
            skills: [0; 3],
            coat: 0,
            jump: 0.,
            jump_v: 0.,
            landing: 0.,
            attack: 0.,
            bite_origin: None,
            bite_held: false,
            roar: 0.,
            invulnerable: 0.,
            evade: 0.,
            dodge_direction: None,
            speed: 0.,
            phase: 0.,
            stalking: false,
        }
    }
}
impl Player {
    pub fn jump_progress(&self) -> Option<f32> {
        (self.jump > 0.).then(|| (0.5 - self.jump_v / (2. * DODGE_LAUNCH_SPEED)).clamp(0., 1.))
    }

    pub fn max_health(&self) -> f32 {
        100. + self.skills[2] as f32 * 22.
    }
    pub fn max_stamina(&self) -> f32 {
        100. + self.skills[1] as f32 * 18.
    }
    pub fn damage(&self) -> f32 {
        26. + self.skills[0] as f32 * 5.
    }
    pub fn next_xp(&self) -> u32 {
        70 + (self.level - 1) * 35
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub hunts: u32,
    pub hyenas: u32,
    pub food: u32,
    pub drinks: u32,
    pub roars: u32,
    pub steps: f32,
    pub defeats: u32,
    pub ambushes: u32,
    pub cooperative_hunts: u32,
    pub dodges: u32,
}
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct StoryState {
    pub chapter: usize,
    pub start: Stats,
    pub visited: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    Attack,
    Threat,
    Hit,
    Hurt,
    Roar,
    Jump,
    Collect,
    Discover,
    Quest,
    Level,
    Defeat,
    Claim,
    Feed,
}
#[derive(Debug, Clone)]
pub struct Notice {
    pub text: Text,
    pub ttl: f32,
}
#[derive(Debug, Clone)]
pub struct Spark {
    pub pos: V2,
    pub height: f32,
    pub life: f32,
    pub kind: Event,
}
#[derive(Debug, Default, Clone, Copy)]
pub struct Control {
    pub movement: V2,
    pub attack: bool,
    pub jump: bool,
    pub interact: bool,
    pub roar: bool,
    pub sprint: bool,
    pub stalk: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DefeatCause {
    Combat,
    Hunger,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Retreat {
    pub cause: DefeatCause,
    pub meals_lost: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Game {
    pub player: Player,
    pub pride: Pride,
    pub animals: Vec<Animal>,
    pub stats: Stats,
    #[serde(default)]
    pub story: StoryState,
    #[serde(default)]
    pub wild: crate::wild::Wild,
    #[serde(default)]
    pub narrative: crate::narrative::Narrative,
    #[serde(default)]
    pub campaign: Campaign,
    #[serde(default)]
    pub(crate) food_ledger: FoodLedger,
    pub chapter: usize,
    pub territories: [bool; 3],
    pub discoveries: [bool; 6],
    pub boss_dead: bool,
    pub time: f32,
    pub day: u32,
    pub rng: u64,
    #[serde(default)]
    pub rare_wildlife_timer: f32,
    pub difficulty: u32,
    pub achievements: [bool; 10],
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub retreat: Option<Retreat>,
    #[serde(skip)]
    pub notices: Vec<Notice>,
    #[serde(skip)]
    pub events: Vec<Event>,
    #[serde(skip)]
    pub sparks: Vec<Spark>,
    #[serde(skip)]
    pub target: Option<u32>,
    #[serde(skip)]
    pub chapter_flash: f32,
    #[serde(skip)]
    pub save_due: bool,
    #[serde(skip)]
    jump_buffer: Option<(f32, V2)>,
}

impl Default for Game {
    fn default() -> Self {
        Self::new(1)
    }
}
impl Game {
    pub fn new(difficulty: u32) -> Self {
        let mut rng = Rng(88171234);
        let mut animals = Vec::new();
        // Guaranteed prey close to home makes the first objective discoverable.
        for (species, pos) in [
            (Species::Gazelle, V2::new(-10., -12.)),
            (Species::Gazelle, V2::new(9., 26.)),
            (Species::Gazelle, V2::new(-17., 18.)),
            (Species::Warthog, V2::new(16., 37.)),
        ] {
            animals.push(Animal::new(
                animals.len() as u32,
                species,
                pos,
                rng.range(0., 6.28),
            ));
        }
        // Keep the ordinary wildlife layout stable while story guards enter later.
        for _ in 0..2 {
            rng.range(0., 6.28);
        }
        for i in 0..34 {
            let species = match i % 7 {
                0 | 1 => Species::Gazelle,
                2 => Species::Zebra,
                3 => Species::Warthog,
                4 => Species::Buffalo,
                _ => Species::Hyena,
            };
            let mut pos = V2::new(rng.range(-76., 76.), rng.range(-72., 64.));
            if pos.dist(CAMP) < 20. || pos.dist(WATER) < 14. {
                pos.x += 28.;
            }
            animals.push(Animal::new(i + 6, species, pos, rng.range(0., 6.28)));
        }
        let mut game = Self {
            player: Player::default(),
            pride: Pride::default(),
            animals,
            stats: Stats::default(),
            story: StoryState::default(),
            wild: crate::wild::Wild::default(),
            narrative: crate::narrative::Narrative::default(),
            campaign: Campaign {
                active: true,
                ..Campaign::default()
            },
            food_ledger: FoodLedger::default(),
            chapter: 0,
            territories: [false; 3],
            discoveries: [false; 6],
            boss_dead: false,
            time: 0.,
            day: 1,
            rng: rng.0,
            rare_wildlife_timer: 0.,
            difficulty: difficulty.min(2),
            achievements: [false; 10],
            retreat: None,
            notices: vec![],
            events: vec![],
            sparks: vec![],
            target: None,
            chapter_flash: 0.,
            save_due: true,
            jump_buffer: None,
        };
        game.place_patrols();
        game.fit_boundaries();
        game.notice(Text("A new day. A new pride.", "新的一天，新的狮群。"));
        game
    }
    pub(crate) fn place_patrols(&mut self) {
        // The ravine has its own pair of guards. Roaming hyenas hunt the
        // meadow instead of overlapping the cub's approach and exit.
        for a in self
            .animals
            .iter_mut()
            .filter(|a| a.species == Species::Hyena && (6..40).contains(&a.id))
        {
            let home = match a.id {
                // Hunt the slopes below the ridge trail. The crossing and
                // the king's approach stay separate from these patrols.
                12 => V2::new(-73., -40.),
                18 => V2::new(-61., -22.),
                39 => V2::new(55., -67.),
                _ if a.home.dist(CUB) < 14. => V2::new(34., 56.),
                _ => continue,
            };
            if a.home == home {
                continue;
            }
            a.home = home;
            a.pos = a.home;
            a.alert = 0.;
            a.windup = 0.;
            a.strike_path = None;
            a.stun = 0.;
            a.knock = V2::default();
            a.speed = 0.;
        }
    }
    pub(crate) fn fit_boundaries(&mut self) {
        let access = self.access();
        self.player.pos = access.constrain_body(
            constrain_to_perimeter(self.player.pos, self.player.yaw, Body::LION),
            self.player.yaw,
            Body::LION,
        );
        let body = Body::LION.scaled(0.86);
        self.pride.pos = access.constrain_body(
            constrain_to_perimeter(self.pride.pos, self.pride.yaw, body),
            self.pride.yaw,
            body,
        );
        for (i, member) in self.pride.companions.iter_mut().enumerate() {
            let body = Body::LION.scaled(Companion::scale(i + 1));
            member.pos = access.constrain_body(
                constrain_to_perimeter(member.pos, member.yaw, body),
                member.yaw,
                body,
            );
        }
        for animal in &mut self.animals {
            let body = animal.species.body();
            animal.pos = constrain_to_perimeter(animal.pos, animal.yaw, body);
            animal.home = constrain_to_perimeter(animal.home, animal.yaw, body);
        }
    }
    pub fn validate(&self) -> bool {
        let p = &self.player;
        let finite = [
            p.yaw,
            p.health,
            p.stamina,
            p.hunger,
            p.jump,
            p.jump_v,
            p.attack,
            p.roar,
            p.invulnerable,
            p.evade,
            p.speed,
            p.phase,
            self.time,
            self.rare_wildlife_timer,
            self.stats.steps,
            self.pride.health,
            self.pride.yaw,
            self.pride.cooldown,
        ]
        .iter()
        .all(|v| v.is_finite());
        finite
            && (0.0..120.).contains(&self.rare_wildlife_timer)
            && p.bite_origin.is_none_or(|o| o.finite() && o.dist(p.pos) < 4.)
            && p.dodge_direction.is_none_or(|d| d.finite() && (0.99..=1.01).contains(&d.len()))
            && (0.0..=DODGE_DURATION).contains(&p.evade)
            && p.pos.finite()
            && p.pos.x.abs() <= 90.
            && p.pos.z.abs() <= 90.
            && self.pride.pos.finite()
            && self.pride.pos.x.abs() < 150.
            && self.pride.pos.z.abs() < 150.
            && self.pride.companions.iter().all(|c| {
                c.pos.finite()
                    && c.pos.x.abs() < 150.
                    && c.pos.z.abs() < 150.
                    && c.yaw.is_finite()
                    && c.health.is_finite()
                    && (0.0..=180.0).contains(&c.health)
                    && c.cooldown.is_finite()
                    && (0.0..=SENA_STRIKE_INTERVAL).contains(&c.cooldown)
            })
            && (1..=30).contains(&p.level)
            && p.points <= 100
            && p.skills.iter().all(|v| *v <= 5)
            && p.coat <= 2
            && self.pride.stores <= 1021 // Includes food imported from an older save.
            && match self.retreat {
                Some(r) => p.health == 0. && r.meals_lost <= 2,
                None => p.health > 0.,
            }
            && p.health <= p.max_health()
            && p.stamina >= 0.
            && p.stamina <= p.max_stamina()
            && (0.0..=100.0).contains(&p.hunger)
            && self.chapter <= CHAPTERS.len()
            && self.difficulty <= 2
            && self.time >= 0.
            && self.time < 720.
            && self.day >= 1
            && self.animals.len() <= 60
            && self.wild.valid()
            && self.campaign.valid()
            && self.animals.iter().all(|a| {
                a.id < 1000
                    && a.pos.finite()
                    && a.home.finite()
                    && a.departure.is_none_or(|to| to.finite() && to.x.abs() < 150. && to.z.abs() < 150.)
                    && a.strike_path.is_none_or(|(s,e)| s.finite() && e.finite() && s.dist(e) < 3.)
                    && a.pos.x.abs() < 150.
                    && a.pos.z.abs() < 150.
                    && [
                        a.yaw,
                        a.health,
                        a.alert,
                        a.windup,
                        a.charge,
                        a.stun,
                        a.cooldown,
                        a.corpse,
                        a.respawn,
                        a.phase,
                        a.speed,
                        a.knock.x,
                        a.knock.z,
                        a.stagger_resist,
                    ]
                    .iter()
                    .all(|v| v.is_finite())
                    && a.health >= 0.
                    && a.health <= a.species.health()
                    && a.food <= 8
            })
    }
    pub fn notice(&mut self, text: Text) {
        if self.notices.last().is_some_and(|n| n.text.0 == text.0) {
            return;
        }
        if self.notices.len() >= 4 {
            self.notices.remove(0);
        }
        self.notices.push(Notice { text, ttl: 4.5 });
    }
    pub(crate) fn emit(&mut self, event: Event, pos: V2) {
        self.events.push(event);
        if self.sparks.len() < 40 {
            self.sparks.push(Spark {
                pos,
                height: 1.4,
                life: 0.7,
                kind: event,
            });
        }
    }
    pub fn gain_xp(&mut self, amount: u32) {
        self.player.xp = self.player.xp.saturating_add(amount);
        while self.player.level < 30 && self.player.xp >= self.player.next_xp() {
            self.player.xp -= self.player.next_xp();
            self.player.level += 1;
            self.player.points += 1;
            self.emit(Event::Level, self.player.pos);
            self.notice(Text(
                "Level up! Spend a point in Growth.",
                "等级提升！可在成长页分配技能点。",
            ));
        }
        if self.player.level == 30 {
            self.player.xp = self.player.xp.min(self.player.next_xp());
        }
        self.save_due = true;
    }
    pub fn upgrade(&mut self, index: usize) -> bool {
        if index >= 3 || self.player.points == 0 || self.player.skills[index] >= 5 {
            return false;
        }
        self.player.points -= 1;
        self.player.skills[index] += 1;
        if index == 2 {
            self.player.health += 22.;
        } else if index == 1 {
            self.player.stamina += 18.;
        }
        self.emit(Event::Level, self.player.pos);
        self.save_due = true;
        true
    }
    pub fn food_space(&self) -> u32 {
        self.food_capacity().saturating_sub(self.pride.stores)
    }
    pub(crate) fn collect_food(&mut self, available: u32) -> u32 {
        let gained = self.add_food(FoodIn::Hunt, available);
        self.stats.food = self.stats.food.saturating_add(gained);
        gained
    }
    pub fn at_den(&self) -> bool {
        self.player.pos.dist(CAMP) < 6.
    }
    pub(crate) fn meal_block_reason(&self) -> Option<Text> {
        if self.wild.meal_cooldown > 0. {
            return Some(Text("Finish your meal first.", "先吃完这份食物。"));
        }
        if self.pride.stores == 0 {
            return Some(Text(
                "No food left. Hunt for a meal.",
                "食物已用完，先去狩猎。",
            ));
        }
        if self.player.hunger >= 99. && self.player.health >= self.player.max_health() - 1. {
            return Some(Text("You are already full and healthy.", "你已经吃饱了。"));
        }
        None
    }
    pub fn eat(&mut self) -> bool {
        if let Some(reason) = self.meal_block_reason() {
            self.notice(reason);
            return false;
        }
        self.consume_meal();
        true
    }
    fn consume_meal(&mut self) {
        self.spend_food(FoodOut::Player, 1);
        self.wild.meal_cooldown = 6.;
        self.player.hunger = (self.player.hunger + 36.).min(100.);
        self.player.health = (self.player.health + 12.).min(self.player.max_health());
        self.campaign.meals = self.campaign.meals.saturating_add(1);
        self.emit(Event::Feed, self.player.pos);
        self.save_due = true;
    }
    fn resolve_empty_stomach(&mut self) -> bool {
        if self.player.hunger > 0. {
            return false;
        }
        if self.pride.stores == 0 {
            self.begin_retreat(DefeatCause::Hunger);
            return true;
        }
        self.consume_meal();
        self.notice(Text(
            "Ate one meal from the shared food.",
            "饱腹耗尽，已自动吃一份食物。",
        ));
        false
    }
    pub fn combat_hint(&self, world: &World) -> Option<CombatHint> {
        let player = self.player.pos;
        if self.retreat.is_some() || player.dist(CAMP) < 9. {
            return None;
        }
        let access = self.access();
        let mut imminent: Option<(f32, CombatHint)> = None;
        let mut open: Option<(f32, CombatHint)> = None;
        let mut lane_near = None;
        for a in &self.animals {
            if !a.active()
                || !a.species.dangerous()
                || !access.contains(a.pos)
                || a.species == Species::Rival && (self.boss_dead || self.chapter < BOSS_CHAPTER)
            {
                continue;
            }
            let distance = a.pos.dist(player);
            if distance >= 19. {
                continue;
            }
            let hint = |cue| CombatHint { cue, source: a.pos };
            let mut predict = |time, cue| {
                if imminent.is_none_or(|(soon, _)| time < soon) {
                    imminent = Some((time, hint(cue)));
                }
            };
            if let Some(lane) = a.charge_lane() {
                if world.melee_clear(a.pos, player) {
                    if (a.windup > 0. || !a.charge_hit) && lane.threatens(&self.player) {
                        let ahead = (player - lane.start).dot(lane.forward);
                        predict(
                            a.windup + ((ahead - CHARGE_NOSE) / CHARGE_SPEED).max(0.),
                            CombatCue::Sidestep,
                        );
                    } else if distance < 14. {
                        lane_near = Some(hint(CombatCue::WaitClear));
                    }
                }
                continue;
            }
            if a.windup > 0. {
                if a.melee_telegraph(world, access)
                    .is_some_and(|strike| strike.threatens(&self.player, world))
                {
                    predict(a.windup, CombatCue::Dodge);
                }
            } else if distance < 5.
                && world.melee_clear(player, a.pos)
                && (a.pos - player).unit().dot(V2::from_angle(self.player.yaw)) > 0.1
                && if a.species == Species::Rival {
                    a.alert > 0. && a.cooldown >= RIVAL_COUNTER_UNTIL + BITE_CONTACT
                } else {
                    a.strike_path.is_some()
                }
                && open.is_none_or(|(nearest, _)| distance < nearest)
            {
                open = Some((distance, hint(CombatCue::Counter)));
            }
        }
        imminent.or(open).map(|(_, hint)| hint).or(lane_near)
    }
    fn roar(&mut self) {
        if self.player.roar > 0. || self.player.stamina < 20. {
            return;
        }
        self.player.roar = 7.;
        self.player.stamina -= 20.;
        self.stats.roars += 1;
        self.prepare_claim();
        self.scatter_wounded_guards();
        self.emit(Event::Roar, self.player.pos);
        let p = self.player.pos;
        for a in &mut self.animals {
            if a.active() && a.pos.dist(p) < 16. {
                a.alert = 5.;
                if a.species.large() {
                    continue;
                }
                a.cooldown = a.cooldown.max(2.);
                a.strike_path = None;
                a.windup = 0.;
                a.charge = 0.;
            }
        }
        for (i, pos) in STONES.iter().enumerate() {
            if self.chapter != [5, 10, 17][i] || self.territories[i] || p.dist(*pos) > 6. {
                continue;
            }
            if self.animals.iter().any(|a| self.blocks_claim(a, i)) {
                self.notice(Text(
                    "Predators still contest this territory.",
                    "附近仍有敌人，先清除威胁。",
                ));
                continue;
            }
            self.territories[i] = true;
            self.gain_xp(55);
            self.emit(Event::Claim, *pos);
            self.notice(Text(
                "This territory belongs to your pride.",
                "这片土地属于你的狮群。",
            ));
        }
        self.secure_local_den();
    }
    pub(crate) fn hurt_animal(&mut self, index: usize, damage: f32) {
        self.hurt_animal_from(index, damage, self.player.pos);
    }

    fn hurt_animal_from(&mut self, index: usize, damage: f32, attacker: V2) {
        if !self.animals[index].active() || self.animals[index].id == HERD_ID {
            return;
        }
        let a = &mut self.animals[index];
        let damage = if a.species == Species::Rival && a.cooldown < RIVAL_COUNTER_UNTIL {
            damage * 0.55
        } else {
            damage
        };
        a.health = (a.health - damage).max(0.);
        a.alert = 8.;
        let pos = a.pos;
        let species = a.species;
        let killed = !a.alive();
        let assisted = a.sena_hit;
        if killed {
            a.food = species.food();
            a.strike_path = None;
            a.corpse = if a.id == AMBUSH_ID && !assisted {
                12.
            } else {
                60.
            };
            a.respawn = if species.predator() {
                300.
            } else if a.id == AMBUSH_ID {
                12.
            } else if a.id <= 2 {
                42.
            } else {
                180.
            };
            a.windup = 0.;
            a.charge = 0.;
            a.stun = 0.;
            a.knock = V2::default();
            a.speed = 0.;
        } else if a.stagger_resist == 0.
            && !species.large()
            && !(species == Species::Nomad && a.windup > 0.)
            && !(species == Species::Rival && (a.windup > 0. || a.charge > 0.))
        {
            let away = pos - attacker;
            let dir = if away.len() > 0.001 {
                away.unit()
            } else {
                V2::from_angle(self.player.yaw)
            };
            let force = match species {
                Species::Rival => 2.2,
                Species::Buffalo => 2.8,
                _ => 4.3,
            };
            a.knock = dir * force;
            a.strike_path = None;
            a.stun = if species == Species::Rival {
                0.22
            } else {
                0.32
            };
            a.stagger_resist = if matches!(species, Species::Rival | Species::Nomad) {
                2.6
            } else {
                1.8
            };
            a.windup = 0.;
            a.charge = 0.;
        }
        self.emit(Event::Hit, pos);
        if killed {
            if assisted && !species.predator() {
                self.stats.cooperative_hunts += 1;
            }
            self.stats.hunts += 1;
            if species == Species::Hyena {
                self.stats.hyenas += 1;
            }
            if species == Species::Rival {
                self.boss_dead = true;
                self.notice(Text(
                    "The ridge king falls. The herd can pass.",
                    "赤岩之王败了，兽群可以穿过山谷。",
                ));
            }
            self.gain_xp(species.xp());
        }
    }
    fn start_bite(&mut self) {
        if self.player.attack > 0. || self.player.stamina < 6. {
            return;
        }
        self.player.attack = BITE_CYCLE;
        self.player.bite_origin = Some(self.player.pos);
        self.player.stamina -= 6.;
        self.emit(Event::Attack, self.player.pos);
    }
    fn bite_contact(&mut self, world: &World) {
        let p = self.player.pos;
        let reach = if self.player.jump > 0.15 || self.player.speed > 5. {
            4.8
        } else {
            4.5
        };
        let target = self
            .animals
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                a.active()
                    && self.access().contains(a.pos)
                    && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                    && a.id != HERD_ID
                    && a.pos.dist(p) < reach + if a.species.large() { 1.2 } else { 0. }
                    && (self.player.bite_origin.is_none() || {
                        let muzzle = p + V2::from_angle(self.player.yaw) * 2.1;
                        let body = a.species.body();
                        body.closest(a.pos, a.yaw, muzzle).dist(muzzle) < body.radius + 0.88
                    })
                    && (a.pos - p).unit().dot(V2::from_angle(self.player.yaw)) > 0.1
                    && world.melee_clear(p, a.pos)
            })
            .min_by(|(_, a), (_, b)| a.pos.dist(p).total_cmp(&b.pos.dist(p)))
            .map(|(i, _)| i);
        if let Some(i) = target {
            let sneak = if self.player.stalking && self.animals[i].alert <= 0. {
                1.7
            } else {
                1.
            };
            let pounce = if self.player.jump > 0.15 || self.player.speed > 5. {
                1.3
            } else {
                1.
            };
            self.target = Some(self.animals[i].id);
            if sneak > 1. {
                self.stats.ambushes += 1;
            }
            self.hurt_animal(i, self.player.damage() * sneak * pounce);
        }
    }
    fn hurt_player(&mut self, damage: f32) {
        if self.retreat.is_some() {
            return;
        }
        if self.player.evade > 0.
            || self.player.jump > 0.56 * DODGE_LAUNCH_SPEED.powi(2) / (2. * DODGE_GRAVITY)
        {
            if damage >= 1. {
                self.stats.dodges += 1;
                self.save_due = true;
            }
            return;
        }
        if self.player.invulnerable > 0. {
            return;
        }
        let scale = match self.difficulty {
            0 => 0.55,
            2 => 1.35,
            _ => 1.,
        };
        self.player.health = (self.player.health - damage * scale).max(0.);
        self.player.invulnerable = 0.55;
        if self.player.health <= 0. {
            self.begin_retreat(DefeatCause::Combat);
        } else {
            self.emit(Event::Hurt, self.player.pos);
        }
    }
    fn begin_retreat(&mut self, cause: DefeatCause) {
        if self.retreat.is_some() {
            return;
        }
        let protected = if self.waters() == 2 {
            self.food_plan().1
        } else {
            0
        };
        let meals_lost = self.pride.stores.saturating_sub(protected).min(2);
        self.spend_food(FoodOut::Loss, meals_lost);
        self.retreat = Some(Retreat { cause, meals_lost });
        self.stats.defeats = self.stats.defeats.saturating_add(1);
        self.wild.next_event = self.wild.next_event.max(90.);
        self.player.health = 0.;
        self.player.speed = 0.;
        self.player.jump = 0.;
        self.player.jump_v = 0.;
        self.player.landing = 0.;
        self.player.bite_origin = None;
        self.player.bite_held = false;
        self.player.attack = 0.;
        self.player.evade = 0.;
        self.player.dodge_direction = None;
        self.player.roar = 0.;
        self.target = None;
        self.jump_buffer = None;
        self.emit(Event::Defeat, self.player.pos);
        self.save_due = true;
    }
    pub fn complete_retreat(&mut self, world: &World) {
        if self.retreat.take().is_none() {
            return;
        }
        self.player.yaw = std::f32::consts::PI;
        self.player.pos = world.resolve_body(CAMP_APPROACH, self.player.yaw, Body::LION);
        self.player.health = self.player.max_health() * 0.5;
        self.player.stamina = self.player.max_stamina();
        self.player.hunger = self.player.hunger.max(35.);
        self.player.invulnerable = 5.;
        self.player.stalking = false;
        self.pride.pos = world.resolve_body(
            CAMP + V2::new(-3., -2.),
            self.pride.yaw,
            Body::LION.scaled(0.86),
        );
        for (companion, home) in self.pride.companions.iter_mut().zip(home_companions()) {
            companion.pos = world.resolve_body(home.pos, companion.yaw, Body::LION.scaled(0.99));
            companion.speed = 0.;
        }
        self.sparks.clear();
        self.notices.clear();
        self.save_due = true;
    }
    pub fn update(&mut self, dt: f32, input: Control, world: &World) {
        if !dt.is_finite() || dt <= 0. || self.retreat.is_some() {
            return;
        }
        let dt = dt.min(0.05);
        self.sync_story();
        self.events.clear();
        self.tick_narrative(dt, world);
        if self.resolve_empty_stomach() {
            return;
        }
        self.notices.iter_mut().for_each(|n| n.ttl -= dt);
        self.notices.retain(|n| n.ttl > 0.);
        self.sparks.iter_mut().for_each(|p| {
            p.life -= dt;
            p.height += dt * 1.3;
        });
        self.sparks.retain(|p| p.life > 0.);
        self.chapter_flash = (self.chapter_flash - dt).max(0.);
        self.update_rare_wildlife(dt, world);
        self.update_wild(dt, world);
        self.update_supplies(dt);
        self.jump_buffer = if input.jump {
            let direction = if input.movement.len() > 0.05 {
                input.movement.unit()
            } else {
                V2::from_angle(self.player.yaw) * -1.
            };
            Some((0.14, direction))
        } else {
            self.jump_buffer
                .and_then(|(time, direction)| (time > dt).then_some((time - dt, direction)))
        };
        let aim = self
            .animals
            .iter()
            .filter(|a| {
                a.active()
                    && self.access().contains(a.pos)
                    && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                    && a.id != HERD_ID
                    && a.pos.dist(self.player.pos) < if a.species.large() { 6.2 } else { 5. }
                    && (a.pos - self.player.pos)
                        .unit()
                        .dot(V2::from_angle(self.player.yaw))
                        > 0.1
                    && world.melee_clear(self.player.pos, a.pos)
            })
            .min_by(|a, b| {
                a.pos
                    .dist(self.player.pos)
                    .total_cmp(&b.pos.dist(self.player.pos))
            })
            .map(|a| (a.id, (a.pos - self.player.pos).angle()));
        self.target = aim.map(|a| a.0);
        let threatened = self.animals.iter().any(|a| {
            a.alive() && a.species.dangerous() && a.alert > 0. && a.pos.dist(self.player.pos) < 18.
        });
        let access = self.access();
        let p = &mut self.player;
        p.landing = (p.landing - dt).max(0.);
        let previous_attack = p.attack;
        p.attack = (p.attack - dt).max(0.);
        let contact =
            previous_attack > BITE_CYCLE - BITE_CONTACT && p.attack <= BITE_CYCLE - BITE_CONTACT;
        p.roar = (p.roar - dt).max(0.);
        p.invulnerable = (p.invulnerable - dt).max(0.);
        if p.jump == 0. && p.stamina >= DODGE_STAMINA {
            if let Some((_, direction)) = self.jump_buffer.take() {
                p.bite_origin = None;
                p.attack = 0.;
                p.jump_v = DODGE_LAUNCH_SPEED;
                p.landing = 0.;
                p.stamina -= DODGE_STAMINA;
                p.evade = DODGE_DURATION;
                p.dodge_direction = Some(direction);
                self.events.push(Event::Jump);
            }
        }
        let dodge_time = p.evade.clamp(0., dt);
        let evading = dodge_time > 0.;
        let dodge_direction = p
            .dodge_direction
            .unwrap_or_else(|| V2::from_angle(p.yaw) * -1.);
        p.evade = (p.evade - dt).max(0.);
        let airborne = p.jump > 0. || p.jump_v > 0.;
        let flight_time = if airborne {
            ((p.jump_v + (p.jump_v * p.jump_v + 2. * DODGE_GRAVITY * p.jump).sqrt())
                / DODGE_GRAVITY)
                .clamp(0., dt)
        } else {
            0.
        };
        p.stalking = input.stalk && !input.sprint && !evading;
        let strength = input.movement.len().min(1.);
        let moving = strength > 0.05;
        let sprint =
            input.sprint && !input.stalk && !evading && p.stamina > 3. && p.hunger > 0. && moving;
        let speed = if p.stalking {
            2.1
        } else if sprint {
            7.8
        } else {
            4.5
        };
        let footing = 1. - water_depth(p.pos) * 0.55;
        let travel = if airborne && p.dodge_direction.is_some() {
            dodge_direction * (DODGE_SPEED * flight_time)
        } else if moving {
            input.movement.unit() * (speed * strength * dt * footing)
        } else {
            V2::default()
        };
        let facing = if airborne {
            p.yaw
        } else if moving {
            angle_lerp(p.yaw, travel.angle(), dt * 13.)
        } else if input.attack {
            aim.map(|a| angle_lerp(p.yaw, a.1, dt * 10.))
                .unwrap_or(p.yaw)
        } else {
            p.yaw
        };
        let (destination, facing) = if let Some(origin) = p.bite_origin {
            let (forward, _) = bite_arc(p.attack);
            let end = origin + V2::from_angle(p.yaw) * (BITE_DISTANCE * forward);
            // Stop on the prey's body instead of using the leap to push it
            // away before the jaws close. The retreat stays on the same path.
            let end = if BITE_CYCLE - p.attack <= 0.23 {
                let delta = end - p.pos;
                let steps = (delta.len() / 0.10).ceil().max(1.) as u32;
                let mut clear = p.pos;
                for i in 1..=steps {
                    let q = p.pos + delta * (i as f32 / steps as f32);
                    if self.animals.iter().any(|a| {
                        a.alive()
                            && a.pos.dist(q) < 6.
                            && body_contact(
                                (q, p.yaw, Body::LION),
                                (a.pos, a.yaw, a.species.body()),
                            )
                            .1 > 0.
                    }) {
                        break;
                    }
                    clear = q;
                }
                clear
            } else {
                // The outward stroke may have been shortened by a body or wall.
                // Never step farther forward while the animation is recoiling.
                let previous_forward = bite_arc(previous_attack).0.max(0.0001);
                origin + (p.pos - origin) * (forward / previous_forward).clamp(0., 1.)
            };
            (end, p.yaw)
        } else {
            (p.pos + travel, facing)
        };
        let (next, yaw) = access.move_body(world, p.pos, p.yaw, destination, facing, Body::LION);
        if p.bite_origin.is_none() {
            p.speed = p.pos.dist(next) / dt;
        } else if p.attack <= BITE_CYCLE - BITE_LANDED {
            p.bite_origin = None;
            p.speed = 0.;
        }
        p.pos = next;
        p.yaw = yaw;
        crate::gait::advance(&mut p.phase, "lion", p.speed, dt, 1., p.stalking);
        self.stats.steps += p.speed * dt;
        // A hungry lion cannot catch its breath: low food saps stamina
        // recovery, so the hunt-and-eat loop matters before damage begins.
        let recovery = if p.attack > 0. {
            3.
        } else if p.hunger < 25. {
            8.
        } else {
            16.
        };
        p.stamina =
            (p.stamina + if sprint { -10. * dt } else { recovery * dt }).clamp(0., p.max_stamina());
        p.hunger = (p.hunger - dt * (if sprint { 0.25 } else { 0.15 })).max(0.);
        if p.hunger > 65. && p.attack == 0. && !threatened && p.health < p.max_health() {
            p.health = (p.health + dt * 0.18).min(p.max_health());
            p.hunger = (p.hunger - dt * 0.18).max(0.);
        }
        if p.jump_v != 0. || p.jump > 0. {
            p.jump = (p.jump + p.jump_v * dt - 0.5 * DODGE_GRAVITY * dt * dt).max(0.);
            p.jump_v -= dt * DODGE_GRAVITY;
            if p.jump == 0. {
                p.jump_v = 0.;
                p.landing = JUMP_LAND_TIME;
                p.dodge_direction = None;
            }
        }
        if self.resolve_empty_stomach() {
            return;
        }
        if contact && self.player.attack > 0. {
            self.bite_contact(world);
        }
        // A fresh press always leaps. Holding attack while pursuing an
        // out-of-range target keeps the stick free to close the distance.
        if input.attack
            && !evading
            && !airborne
            && !input.jump
            && (!self.player.bite_held || !moving || aim.is_some())
        {
            self.start_bite();
        }
        self.player.bite_held = input.attack;
        if input.attack
            && aim.is_none()
            && self.player.attack > BITE_CYCLE - 0.06
            && self.animals.iter().any(|a| {
                a.alive()
                    && !a.species.predator()
                    && a.alert > 0.
                    && a.pos.dist(self.player.pos) < 22.
            })
        {
            self.missed_hunt_line();
        }
        if input.roar {
            self.roar();
        }
        if input.interact {
            self.interact();
        }
        if self.resolve_empty_stomach() {
            return;
        }
        self.update_animals(dt, world);
        if self.retreat.is_some() {
            return;
        }
        self.update_pride(dt, world);
        self.separate_bodies(world);
        for (i, (pos, name)) in DISCOVERIES.iter().enumerate() {
            if !self.discoveries[i] && access.contains(*pos) && self.player.pos.dist(*pos) < 10. {
                self.discoveries[i] = true;
                self.notice(*name);
                self.gain_xp(25);
                self.emit(Event::Discover, *pos);
            }
        }
        self.track_story(dt, world);
        self.advance_story();
        self.update_achievements();
    }
    fn update_rare_wildlife(&mut self, dt: f32, world: &World) {
        self.rare_wildlife_timer += dt;
        if self.rare_wildlife_timer < 120. {
            return;
        }
        self.rare_wildlife_timer = 0.;
        let mut rng = Rng(self.rng);
        let roll = rng.float();
        let species = if roll < 0.08 {
            Some(Species::Elephant)
        } else if roll < 0.20 {
            Some(Species::Giraffe)
        } else {
            None
        };
        if let Some(species) = species {
            let id = if species == Species::Giraffe { 80 } else { 81 };
            // One saved slot per species; a kill stays scarce and is not
            // regenerated by the ordinary prey respawn loop.
            let slot = self.animals.iter().position(|a| a.id == id);
            if slot.is_none_or(|i| !self.animals[i].alive() && self.animals[i].respawn == 0.) {
                let access = self.access();
                for _ in 0..32 {
                    let pos = V2::new(rng.range(-65., 65.), rng.range(-62., 52.));
                    let yaw = rng.range(0., 6.28);
                    if pos.dist(self.player.pos) < 28.
                        || [CAMP, WATER, CUB, BOSS, SPRING, HERD_BEND, NARA]
                            .into_iter()
                            .chain(STONES)
                            .any(|p| pos.dist(p) < 20.)
                        || !access.contains(pos)
                        || access.constrain_body(pos, yaw, species.body()).dist(pos) > 0.01
                        || !world.body_clear(pos, yaw, species.body())
                    {
                        continue;
                    }
                    let animal = Animal::new(id, species, pos, yaw);
                    if let Some(i) = slot {
                        self.animals[i] = animal;
                    } else {
                        self.animals.push(animal);
                    }
                    self.save_due = true;
                    break;
                }
            }
        }
        self.rng = rng.0;
    }

    fn update_animals(&mut self, dt: f32, world: &World) {
        world.begin_navigation_frame();
        let player = self.player.pos;
        let protected = player.dist(CAMP) < 9.;
        let access = self.access();
        let rescue_exit =
            self.chapter == CUB_RESCUE_CHAPTER + 1 && self.pride.cub && !self.campaign.flagged;
        let at_ravine =
            rescue_exit || (CUB_RESCUE_CHAPTER - 1..=CUB_RESCUE_CHAPTER).contains(&self.chapter);
        let left_ravine = at_ravine && player.dist(CUB) > CUB_CHASE_LIMIT;
        let story_crossing = self.on_story_crossing();
        let encounter_site = self.wild.encounter.as_ref().map(|e| e.pos);
        let raid_defender = self.raid_defender();
        let mut pack_turn = [false; 3];
        // 动物走到远处后离场，倒下的动物留到倒计时结束。
        self.animals.retain(|a| {
            (a.departure.is_none() || a.pos.dist(player) < 66.)
                && (!(100..200).contains(&a.id)
                    || a.alive()
                    || a.corpse > 0.
                    || a.id == AMBUSH_ID && self.chapter == 3
                    || a.id == HERD_ID && self.chapter == 15)
        });
        for a in &self.animals {
            // A packmate waits through the full pounce, including the landing,
            // so the player can finish an evasive jump before the next bite.
            if (200..230).contains(&a.id)
                && a.alive()
                && (a.windup > 0. || a.charge > 0. || a.strike_path.is_some())
            {
                pack_turn[((a.id - 200) / 10) as usize] = true;
            }
        }
        let mut attacks = Vec::new();
        let mut warning = false;
        for a in &mut self.animals {
            let defender = raid_defender.filter(|_| (300..310).contains(&a.id));
            let (player, target_yaw, protected) = defender
                .map(|(_, pos, yaw)| (pos, yaw, false))
                .unwrap_or((player, self.player.yaw, protected));
            let target_player = defender.map(|_| Player {
                pos: player,
                yaw: target_yaw,
                hunger: 100.,
                ..Player::default()
            });
            let target_player = target_player.as_ref().unwrap_or(&self.player);
            if !access.contains(a.home) {
                continue;
            }
            if a.alive() && (a.id == HERD_ID || a.departure.is_some()) {
                let destination = a.departure.unwrap_or(HERD_BEND);
                let walking = a.departure.is_some() || herd_can_advance(&self.player, a.pos);
                if a.pos.dist(destination) > 0.6 && walking && a.pos.dist(player) < 60. {
                    let before = a.pos;
                    (a.pos, a.yaw) = world.navigate(
                        access,
                        &mut a.navigation,
                        a.pos,
                        a.yaw,
                        destination,
                        dt * if a.species == Species::Zebra { 3. } else { 5.4 },
                        a.species.body(),
                        dt,
                        |_| true,
                    );
                    a.speed = a.pos.dist(before) / dt;
                    a.species.stride_phase(&mut a.phase, a.speed, dt);
                } else {
                    a.speed = 0.;
                }
                continue;
            }
            a.stagger_resist = (a.stagger_resist - dt).max(0.);
            if !a.alive() {
                a.corpse = (a.corpse - dt).max(0.);
                a.respawn = (a.respawn - dt).max(0.);
                if a.respawn == 0.
                    && a.corpse == 0.
                    && (a.id < 100
                        || a.id == AMBUSH_ID && self.chapter == 3
                        || a.id == HERD_ID && self.chapter == 15)
                    && a.species != Species::Rival
                    && !a.species.large()
                    && (matches!(a.id, AMBUSH_ID | HERD_ID)
                        || a.home.dist(player) > if a.id <= 2 { 12. } else { 25. }
                        || self.chapter <= 4 && a.id <= 2)
                {
                    *a = Animal::new(a.id, a.species, a.home, a.phase);
                }
                continue;
            }
            if a.species == Species::Rival && (self.chapter < BOSS_CHAPTER || self.boss_dead) {
                continue;
            }
            let distance = a.pos.dist(player);
            let roaming_hyena = a.species == Species::Hyena && (6..40).contains(&a.id);
            let blocking_crossing = story_crossing
                && (roaming_hyena
                    || defender.is_none() && (300..310).contains(&a.id)
                    || (220..230).contains(&a.id));
            if blocking_crossing {
                a.alert = 0.;
                a.windup = 0.;
                a.charge = 0.;
                a.strike_path = None;
            }
            if distance > 45. {
                a.speed = 0.;
                continue;
            }
            if a.stun > 0. {
                a.stun = (a.stun - dt).max(0.);
                a.cooldown = (a.cooldown - dt).max(0.);
                // Impulse movement ignores the camp guard; ordinary AI keeps
                // predators out of the den once the stagger ends.
                a.pos = access
                    .move_body(
                        world,
                        a.pos,
                        a.yaw,
                        a.pos + a.knock * dt,
                        a.yaw,
                        a.species.body(),
                    )
                    .0;
                a.knock = a.knock * (1. - dt * 5.5);
                a.speed = 0.;
                a.phase += dt * 5.;
                continue;
            }
            a.knock = V2::default();
            a.cooldown = (a.cooldown - dt).max(0.);
            a.alert = (a.alert - dt).max(0.);
            let detection = if defender.is_some() {
                38.
            } else if self.player.stalking {
                3.1 - self.player.skills[1] as f32 * 0.25
            } else if self.player.speed > 6. {
                18.
            } else {
                11.
            };
            let cub_guard = at_ravine && CUB_PURSUERS.contains(&a.id);
            let leaving_cub = rescue_exit && a.health == Species::Hyena.health() && distance > 3.4;
            let back_to_cub =
                cub_guard && (left_ravine || leaving_cub || a.pos.dist(CUB) > CUB_CHASE_LIMIT);
            let back_to_patrol = roaming_hyena
                && (a.pos.dist(a.home) > HYENA_PATROL_RADIUS
                    || player.dist(a.home) > HYENA_PATROL_ESCAPE);
            let back_to_site = crate::wild::encounter_guard_returning(a, player, encounter_site);
            let back_to_ridge =
                a.species == Species::Rival && player.dist(a.home) > RIVAL_ESCAPE_LIMIT;
            let back_to_large =
                a.species.large() && (a.pos.dist(a.home) > 16. || player.dist(a.home) > 23.);
            if back_to_cub || back_to_patrol || back_to_site || back_to_ridge || back_to_large {
                a.alert = 0.;
            }
            let returning = blocking_crossing
                || a.species == Species::Nomad
                    && (a.pos.dist(a.home) > 23. || player.dist(a.home) > 30.)
                || back_to_cub
                || back_to_patrol
                || back_to_site
                || back_to_ridge
                || back_to_large;
            if distance < detection && !protected && !returning && !a.species.large() {
                a.alert = 6.;
            }
            if a.species.large() && a.health < a.species.health() && !returning {
                a.alert = 6.;
            }
            if a.charge > 0. {
                let start = a.pos;
                a.charge = (a.charge - dt).max(0.);
                a.speed = CHARGE_SPEED;
                let next = access
                    .move_body(
                        world,
                        a.pos,
                        a.yaw,
                        a.pos + V2::from_angle(a.yaw) * a.speed * dt,
                        a.yaw,
                        a.species.body(),
                    )
                    .0;
                if next.dist(CAMP) > 9. && next.dist(a.home) <= RIVAL_CHASE_LIMIT {
                    a.pos = next;
                } else {
                    a.charge = 0.;
                }
                a.speed = start.dist(a.pos) / dt;
                a.species.stride_phase(&mut a.phase, a.speed, dt);
                let to_player = player - a.pos;
                let forward = V2::from_angle(a.yaw);
                let nose = a.pos + forward * CHARGE_NOSE;
                if !protected
                    && !a.charge_hit
                    && to_player.dot(forward) > 0.
                    && Body::LION.closest(player, self.player.yaw, nose).dist(nose)
                        <= Body::LION.radius + CHARGE_RADIUS
                    && world.melee_clear(a.pos, player)
                {
                    attacks.push((defender.map(|(member, _, _)| member), a.species.damage()));
                    a.charge_hit = true;
                }
                if a.charge == 0. {
                    a.cooldown = 1.75;
                }
                continue;
            }
            if a.windup > 0. {
                a.windup = (a.windup - dt).max(0.);
                a.speed = 0.;
                if a.windup <= BITE_CONTACT && !(a.species == Species::Rival && a.rush) {
                    let t = BITE_CYCLE - BITE_CONTACT + a.windup;
                    let (origin, _) = *a.strike_path.get_or_insert((a.pos, a.pos));
                    let reach = a.melee_travel();
                    let to = origin + V2::from_angle(a.yaw) * (bite_arc(t).0 * reach);
                    let body = a.species.body();
                    let delta = to - a.pos;
                    let from = a.pos;
                    let steps = (delta.len() / 0.12).ceil().max(1.) as u32;
                    for i in 1..=steps {
                        let next = access
                            .move_body(
                                world,
                                a.pos,
                                a.yaw,
                                from + delta * (i as f32 / steps as f32),
                                a.yaw,
                                body,
                            )
                            .0;
                        if next.dist(CAMP) <= 9.
                            || body_contact((next, a.yaw, body), (player, target_yaw, Body::LION)).1
                                > 0.
                        {
                            break;
                        }
                        a.pos = next;
                    }
                    a.strike_path = Some((origin, a.pos));
                }
                if a.windup == 0. {
                    if a.species == Species::Rival && a.rush && !protected {
                        a.charge = CHARGE_TIME;
                        a.charge_hit = false;
                    } else if !protected && a.melee_at(a.pos).threatens(target_player, world) {
                        attacks.push((defender.map(|(member, _, _)| member), a.species.damage()));
                    }
                    a.cooldown = a.recovery();
                }
                continue;
            }
            if let Some((origin, impact)) = a.strike_path {
                let elapsed = a.recovery() - a.cooldown;
                let fraction = bite_arc(a.strike_timer()).0;
                let to = origin + (impact - origin) * fraction;
                a.pos = access
                    .move_body(world, a.pos, a.yaw, to, a.yaw, a.species.body())
                    .0;
                a.speed = 0.;
                let settled = if (200..230).contains(&a.id) {
                    PACK_SETTLE_SECONDS
                } else {
                    BITE_LANDED - BITE_CONTACT
                };
                if elapsed >= settled {
                    a.strike_path = None;
                }
                continue;
            }
            let aggressive =
                a.species.dangerous() && (a.species.predator() || a.health < a.species.health());
            let direction;
            let speed;
            if a.alert > 0. && !protected && !returning {
                if aggressive {
                    let attack_range = if a.species == Species::Rival {
                        11.
                    } else if a.species.large() {
                        5.5
                    } else if a.species == Species::Nomad {
                        4.9
                    } else {
                        4.5
                    };
                    let pack = (200..230)
                        .contains(&a.id)
                        .then(|| ((a.id - 200) / 10) as usize);
                    if distance < attack_range
                        && a.cooldown == 0.
                        && pack.is_none_or(|i| !pack_turn[i])
                        && world.melee_clear(a.pos, player)
                    {
                        if let Some(i) = pack {
                            pack_turn[i] = true;
                        }
                        a.windup = if a.species == Species::Rival {
                            a.rush = distance >= 5.1;
                            if a.rush { 0.95 } else { 0.58 }
                        } else if a.species.large() {
                            0.9
                        } else if a.species == Species::Nomad {
                            0.56
                        } else {
                            0.7
                        };
                        warning |= defender.is_none();
                        (a.pos, a.yaw) = access.move_body(
                            world,
                            a.pos,
                            a.yaw,
                            a.pos,
                            (player - a.pos).angle(),
                            a.species.body(),
                        );
                        a.speed = 0.;
                        continue;
                    }
                    let delta = player - a.pos;
                    direction = if a.species == Species::Nomad && distance > 4. && a.id % 3 != 0 {
                        delta
                            + V2::from_angle(
                                delta.angle() + if a.id % 2 == 0 { 1.57 } else { -1.57 },
                            ) * distance.min(6.)
                    } else {
                        delta
                    };
                    speed = if a.cooldown > 0.6 {
                        0.9
                    } else {
                        a.species.speed()
                    };
                } else {
                    direction = a.pos - player;
                    speed = a.species.speed()
                        * if a.id == AMBUSH_ID && a.sena_hit {
                            0.50
                        } else {
                            1.
                        };
                }
            } else {
                let wander = V2::new(
                    (self.time * 0.085 + a.id as f32 * 1.7).sin() * 6.,
                    (self.time * 0.07 + a.id as f32).cos() * 6.,
                );
                direction = a.home
                    + if blocking_crossing
                        || back_to_patrol
                        || back_to_site
                        || back_to_large
                        || a.species == Species::Rival
                    {
                        V2::default()
                    } else if cub_guard {
                        wander * 0.27
                    } else if a.id == AMBUSH_ID {
                        V2::default()
                    } else if a.id == 0 && self.chapter == 0 {
                        wander * 0.24
                    } else {
                        wander
                    }
                    - a.pos;
                speed = if returning && direction.len() > 1. {
                    4.
                } else if direction.len() > 1. {
                    0.85
                } else {
                    0.
                };
            }
            let body = a.species.body();
            let before = a.pos;
            let species = a.species;
            let home = a.home;
            let legal_step = |p: V2| {
                p.dist(CAMP) > 7.
                    && (species != Species::Rival
                        || p.dist(home) <= RIVAL_CHASE_LIMIT
                        || p.dist(home) < before.dist(home))
            };
            let (next, yaw) = world.navigate(
                access,
                &mut a.navigation,
                a.pos,
                a.yaw,
                a.pos + direction,
                speed * dt,
                body,
                dt,
                legal_step,
            );
            a.pos = next;
            a.yaw = yaw;
            a.speed = a.pos.dist(before) / dt;
            a.species.stride_phase(&mut a.phase, a.speed, dt);
        }
        if warning {
            self.events.push(Event::Threat);
        }
        for (defender, damage) in attacks {
            if let Some(member) = defender {
                let health = if member == 0 {
                    &mut self.pride.health
                } else {
                    &mut self.pride.companions[member - 1].health
                };
                *health = (*health - damage).max(0.);
                self.save_due = true;
            } else {
                self.hurt_player(damage);
            }
        }
    }
    fn update_pride(&mut self, dt: f32, world: &World) {
        self.update_companions(dt, world);
        if !self.pride.recruited {
            return;
        }
        self.pride.cooldown = (self.pride.cooldown - dt).max(0.);
        let duty = self.active_duty(0);
        let access = self.access();
        let escort = self.chapter == 17 && self.player.pos.dist(STONES[2]) < 18.;
        let rendezvous = escort && self.territories[2];
        let cover_cub = self.sneaking_to_cub();
        let first_hunt = self.chapter == 3;
        let clearing_water = self.water_scene_active();
        let ambush = self.ambush_zebra().filter(|(_, a)| a.alive());
        // A claimed stone is a safe story meeting, even if Sena's duties are paused.
        let with_player = rendezvous
            || clearing_water
            || self.pride.health > 10.
                && (first_hunt || !self.work_paused() && (duty == Duty::Hunt || escort));
        let target = if escort || cover_cub || clearing_water {
            None
        } else if first_hunt && with_player {
            ambush
                .filter(|(_, a)| a.alert > 0. && a.pos.dist(self.player.pos) < 20.)
                .map(|(i, _)| i)
        } else if duty == Duty::Guard {
            self.raid_target(self.pride.pos)
        } else if !with_player {
            None
        } else {
            self.animals
                .iter()
                .enumerate()
                .filter(|(_, a)| {
                    a.active()
                        && a.alert > 0.
                        && access.contains(a.home)
                        && access.contains(a.pos)
                        && a.pos.dist(self.player.pos) < 13.
                        && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                        && a.id != HERD_ID
                })
                .min_by(|(_, a), (_, b)| {
                    a.pos
                        .dist(self.pride.pos)
                        .total_cmp(&b.pos.dist(self.pride.pos))
                })
                .map(|(i, _)| i)
        };
        let follow = match target {
            _ if clearing_water => crate::narrative::WATER_OUTLET + V2::new(-1.8, 1.3),
            _ if rendezvous => STONES[2],
            Some(i) => self.animals[i].pos,
            None if ambush.is_some_and(|(_, a)| a.alert == 0.)
                && self.pride.health > 10.
                && self.player.pos.dist(AMBUSH_ZEBRA) < 27. =>
            {
                if self.pride.pos.z < AMBUSH_ZEBRA.z + 1. && self.pride.pos.x > AMBUSH_SWEEP.x + 1.8
                {
                    AMBUSH_SWEEP
                } else {
                    AMBUSH_FLANK
                }
            }
            None => {
                if !with_player {
                    match duty {
                        Duty::Guard => CAMP + V2::new(-3., -8.),
                        _ => CAMP + V2::new(-3., 2.),
                    }
                } else {
                    self.player.pos + V2::from_angle(self.player.yaw + 2.3) * 3.
                }
            }
        };
        let delta = follow - self.pride.pos;
        let pursuit = first_hunt && target.is_some();
        // Keep the bodies apart while Sena pins the zebra instead of
        // letting her sprint push it out of reach of the player.
        let stop = if pursuit { 3.2 } else { 1.4 };
        let before = self.pride.pos;
        if delta.len() > stop {
            let speed = if cover_cub {
                if delta.len() > 8. { 4.2 } else { 2.1 }
            } else if pursuit {
                8.1
            } else if delta.len() > 8. {
                7.5
            } else {
                4.2
            };
            (self.pride.pos, self.pride.yaw) = world.navigate(
                access,
                &mut self.pride.navigation,
                self.pride.pos,
                self.pride.yaw,
                follow,
                (dt * speed).min(delta.len() - stop),
                Body::LION.scaled(0.86),
                dt,
                |_| true,
            );
        }
        self.pride.speed = self.pride.pos.dist(before) / dt;
        crate::gait::advance(
            &mut self.pride.stride_phase,
            "lioness",
            self.pride.speed,
            dt,
            0.86,
            cover_cub,
        );
        if self.pride.pos.dist(CAMP) < 8.
            || duty == Duty::Guard
                && self.wild.encounter.is_none()
                && self.pride.pos.dist(CAMP + V2::new(-3., -8.)) < 2.
        {
            self.pride.health =
                (self.pride.health + dt * 8.).min(120. + self.player.skills[2] as f32 * 12.);
        }
        if let Some(i) = target {
            let prey = &self.animals[i];
            if self.pride.pos.dist(prey.pos) < if first_hunt { 3.4 } else { 4.2 }
                && self.pride.cooldown == 0.
                && world.melee_clear(self.pride.pos, prey.pos)
            {
                let enemy = prey.species.dangerous();
                let intercept = first_hunt && !prey.sena_hit;
                let damage = if first_hunt {
                    // Sena can hold the zebra for the player but cannot finish it alone.
                    (prey.health - 1.).clamp(0., 17.)
                } else {
                    11. + self.player.skills[2] as f32 * 2.
                };
                if damage == 0. {
                    return;
                }
                self.pride.cooldown = SENA_STRIKE_INTERVAL;
                self.animals[i].sena_hit = true;
                self.hurt_animal_from(i, damage, self.pride.pos);
                if intercept {
                    self.animals[i].stun = 1.25;
                }
                if enemy && duty != Duty::Guard {
                    self.pride.health = (self.pride.health - 4.).max(0.);
                }
            }
        }
    }
    fn update_companions(&mut self, dt: f32, world: &World) {
        let access = self.access();
        for member in 1..4 {
            if !self.hunter_available(member) || self.hunter_on_mission(member) {
                continue;
            }
            let duty = self.active_duty(member);
            let mut companion = self.pride.companions[member - 1].clone();
            companion.cooldown = (companion.cooldown - dt).max(0.);
            let hunting = duty == Duty::Hunt && companion.health > 10.;
            let target = if duty == Duty::Guard {
                self.raid_target(companion.pos)
            } else {
                hunting
                    .then(|| {
                        self.animals
                            .iter()
                            .enumerate()
                            .filter(|(_, a)| {
                                a.active()
                                    && a.alert > 0.
                                    && access.contains(a.home)
                                    && access.contains(a.pos)
                                    && a.pos.dist(self.player.pos) < 13.
                                    && (a.species != Species::Rival || self.chapter >= BOSS_CHAPTER)
                                    && a.id != HERD_ID
                            })
                            .min_by(|(_, a), (_, b)| {
                                a.pos
                                    .dist(companion.pos)
                                    .total_cmp(&b.pos.dist(companion.pos))
                            })
                            .map(|(i, _)| i)
                    })
                    .flatten()
                    .filter(|_| !self.sneaking_to_cub())
            };
            let home = CAMP + V2::new(-8. + (member - 1) as f32 * 7., -4.);
            let follow = if let Some(i) = target {
                self.animals[i].pos
            } else if hunting {
                self.player.pos + V2::from_angle(self.player.yaw + 1.3 + member as f32) * 4.5
            } else if duty == Duty::Guard {
                CAMP + V2::new(4., -8.)
            } else {
                home
            };
            let delta = follow - companion.pos;
            let before = companion.pos;
            let body = Body::LION.scaled(Companion::scale(member));
            if delta.len() > 1.4 {
                let speed = if self.sneaking_to_cub() {
                    2.1
                } else if delta.len() > 8. {
                    7.5
                } else {
                    4.2
                };
                (companion.pos, companion.yaw) = world.navigate(
                    access,
                    &mut companion.navigation,
                    companion.pos,
                    companion.yaw,
                    follow,
                    (dt * speed).min(delta.len() - 1.4),
                    body,
                    dt,
                    |_| true,
                );
            }
            companion.speed = companion.pos.dist(before) / dt;
            crate::gait::advance(
                &mut companion.stride_phase,
                if member == 3 { "lion" } else { "lioness" },
                companion.speed,
                dt,
                Companion::scale(member),
                self.sneaking_to_cub(),
            );
            if companion.pos.dist(home) < 2.
                || companion.pos.dist(CAMP) < 8.
                || duty == Duty::Guard
                    && self.wild.encounter.is_none()
                    && companion.pos.dist(CAMP + V2::new(4., -8.)) < 2.
            {
                companion.health =
                    (companion.health + dt * 8.).min(120. + self.player.skills[2] as f32 * 12.);
            }
            if let Some(i) = target {
                if companion.pos.dist(self.animals[i].pos) < 4.2
                    && companion.cooldown == 0.
                    && world.melee_clear(companion.pos, self.animals[i].pos)
                {
                    let enemy = self.animals[i].species.dangerous();
                    companion.cooldown = SENA_STRIKE_INTERVAL;
                    self.animals[i].sena_hit = true;
                    self.hurt_animal_from(
                        i,
                        11. + self.player.skills[2] as f32 * 2.,
                        companion.pos,
                    );
                    if enemy && duty != Duty::Guard {
                        companion.health = (companion.health - 4.).max(0.);
                    }
                }
            }
            self.pride.companions[member - 1] = companion;
        }
    }
    fn separate_bodies(&mut self, world: &World) {
        let access = self.access();
        let companions_present: [bool; 3] = std::array::from_fn(|i| {
            self.hunter_available(i + 1)
                && !self.hunter_on_mission(i + 1)
                && matches!(self.duty(i + 1), Duty::Hunt | Duty::Guard)
        });
        let boss_active = self.chapter >= BOSS_CHAPTER && !self.boss_dead;
        let present = |a: &Animal| {
            a.alive() && access.contains(a.home) && (boss_active || a.species != Species::Rival)
        };
        let push =
            |from, yaw, delta, body| access.separate_body(world, from, yaw, from + delta, body);
        let p = &mut self.player;
        for _ in 0..3 {
            for i in 0..self.animals.len() {
                if !present(&self.animals[i]) || self.animals[i].pos.dist(p.pos) > 38. {
                    continue;
                }
                let a = &mut self.animals[i];
                let (direction, overlap) =
                    body_contact((a.pos, a.yaw, a.species.body()), (p.pos, p.yaw, Body::LION));
                if overlap > 0. {
                    a.pos = push(a.pos, a.yaw, direction * (overlap + 0.01), a.species.body());
                    let (direction, remaining) =
                        body_contact((p.pos, p.yaw, Body::LION), (a.pos, a.yaw, a.species.body()));
                    if remaining > 0. {
                        p.pos = push(p.pos, p.yaw, direction * (remaining + 0.01), Body::LION);
                    }
                }
                let (left, right) = self.animals.split_at_mut(i + 1);
                let a = &mut left[i];
                for b in right.iter_mut() {
                    if !present(b) || b.pos.dist(a.pos) >= 7. {
                        continue;
                    }
                    let (dir, overlap) = body_contact(
                        (a.pos, a.yaw, a.species.body()),
                        (b.pos, b.yaw, b.species.body()),
                    );
                    if overlap > 0. {
                        let shift = dir * (overlap * 0.5 + 0.005);
                        let start = a.pos;
                        a.pos = push(start, a.yaw, shift, a.species.body());
                        let resolved = (a.pos - start).dot(dir).max(0.);
                        b.pos = push(
                            b.pos,
                            b.yaw,
                            dir * -(overlap + 0.01 - resolved).max(0.),
                            b.species.body(),
                        );
                    }
                }
            }
            let pride = &mut self.pride;
            let companion = Body::LION.scaled(0.86);
            let (dir, overlap) = body_contact(
                (pride.pos, pride.yaw, companion),
                (p.pos, p.yaw, Body::LION),
            );
            if overlap > 0. {
                pride.pos = push(pride.pos, pride.yaw, dir * (overlap + 0.02), companion);
                let (dir, remaining) = body_contact(
                    (p.pos, p.yaw, Body::LION),
                    (pride.pos, pride.yaw, companion),
                );
                if remaining > 0. {
                    p.pos = push(p.pos, p.yaw, dir * (remaining + 0.01), Body::LION);
                }
            }
            for animal in self
                .animals
                .iter_mut()
                .filter(|a| present(a) && a.pos.dist(pride.pos) < 7.)
            {
                let (dir, overlap) = body_contact(
                    (animal.pos, animal.yaw, animal.species.body()),
                    (pride.pos, pride.yaw, companion),
                );
                if overlap > 0. {
                    animal.pos = push(
                        animal.pos,
                        animal.yaw,
                        dir * (overlap + 0.01),
                        animal.species.body(),
                    );
                }
            }
            for i in 0..3 {
                if !companions_present[i] {
                    continue;
                }
                let c = &mut pride.companions[i];
                let body = Body::LION.scaled(Companion::scale(i + 1));
                let (dir, overlap) = body_contact((c.pos, c.yaw, body), (p.pos, p.yaw, Body::LION));
                if overlap > 0. {
                    c.pos = push(c.pos, c.yaw, dir * (overlap + 0.02), body);
                }
                let (dir, overlap) =
                    body_contact((c.pos, c.yaw, body), (pride.pos, pride.yaw, companion));
                if overlap > 0. {
                    c.pos = push(c.pos, c.yaw, dir * (overlap + 0.02), body);
                }
                for animal in self
                    .animals
                    .iter_mut()
                    .filter(|a| present(a) && a.pos.dist(c.pos) < 7.)
                {
                    let (dir, overlap) = body_contact(
                        (animal.pos, animal.yaw, animal.species.body()),
                        (c.pos, c.yaw, body),
                    );
                    if overlap > 0. {
                        animal.pos = push(
                            animal.pos,
                            animal.yaw,
                            dir * (overlap + 0.01),
                            animal.species.body(),
                        );
                    }
                }
            }
            for i in 0..3 {
                for j in i + 1..3 {
                    if !companions_present[i] || !companions_present[j] {
                        continue;
                    }
                    let (left, right) = pride.companions.split_at_mut(j);
                    let a = &mut left[i];
                    let b = &mut right[0];
                    let body = Body::LION.scaled(Companion::scale(i + 1));
                    let (dir, overlap) = body_contact(
                        (a.pos, a.yaw, body),
                        (b.pos, b.yaw, Body::LION.scaled(Companion::scale(j + 1))),
                    );
                    if overlap > 0. {
                        a.pos = push(a.pos, a.yaw, dir * (overlap + 0.02), body);
                    }
                }
            }
        }
    }
    fn advance_story(&mut self) {
        if self.chapter >= CHAPTERS.len() {
            return;
        }
        let (done, total) = self.progress();
        if done < total {
            return;
        }
        let xp = CHAPTERS[self.chapter].xp;
        self.chapter += 1;
        self.chapter_flash = 5.;
        self.gain_xp(xp);
        self.emit(Event::Quest, self.player.pos);
        if self.chapter == CHAPTERS.len() {
            self.notice(Text(
                "Your pride has found its home. The wild is still yours.",
                "狮群终于拥有了家园。旷野仍等你探索。",
            ));
        } else {
            self.notice(CHAPTERS[self.chapter].title);
        }
        self.story_reward(self.chapter - 1);
        self.sync_story();
        self.narrative_chapter(true);
    }
    fn update_achievements(&mut self) {
        let flags = [
            self.stats.hunts > 0,
            self.stats.food >= 20,
            self.pride.recruited,
            self.pride.cub,
            self.discoveries.iter().all(|b| *b),
            self.territories.iter().all(|b| *b),
            self.boss_dead,
            self.stats.hunts >= 25,
            self.pride.cub_fed >= 18,
            self.chapter == CHAPTERS.len(),
        ];
        for (i, flag) in flags.into_iter().enumerate() {
            if flag && !self.achievements[i] {
                self.achievements[i] = true;
                self.save_due = true;
            }
        }
    }
    pub fn showcase(scene: &str) -> Self {
        let mut g = Self::new(1);
        if let Some((animal, frame)) = scene
            .strip_prefix("melee-")
            .and_then(|s| s.rsplit_once('-'))
        {
            let species = match animal {
                "hyena" => Species::Hyena,
                "buffalo" => Species::Buffalo,
                "warthog" => Species::Warthog,
                "nomad" => Species::Nomad,
                _ => Species::Rival,
            };
            let origin = V2::new(0., -20.);
            g.chapter = BOSS_CHAPTER;
            g.player.pos = origin
                + V2::new(
                    0.,
                    if species.predator() && species != Species::Hyena {
                        4.85
                    } else {
                        4.35
                    },
                );
            g.player.yaw = std::f32::consts::PI;
            let mut a = Animal::new(40, species, origin, 0.);
            a.windup = 0.32;
            g.animals = vec![a];
            let world = World::new();
            for _ in 0..frame.parse::<usize>().unwrap_or(0).min(24) {
                g.update_animals(1. / 30., &world);
            }
            g.time = 90.;
            g.notices.clear();
            return g;
        }
        match scene {
            "wildlife-giraffe" | "wildlife-elephant" => {
                let species = if scene == "wildlife-giraffe" {
                    Species::Giraffe
                } else {
                    Species::Elephant
                };
                g.chapter = OPEN_NORTH;
                g.story.chapter = OPEN_NORTH;
                g.territories = [true; 3];
                g.pride.stores = 24;
                g.pride.recruited = true;
                g.player.hunger = 100.;
                g.player.pos = V2::new(0., -40.);
                g.pride.pos = V2::new(-2., -37.);
                g.assign_duty(0, Duty::Idle);
                g.animals = vec![Animal::new(80, species, V2::new(0., -35.), 0.)];
                g.notice(Text(
                    "Large prey: bring hunters. Dodge the heavy strike.",
                    "大型猎物：带猎手同行，闪开重击。",
                ));
            }
            "den-food-book" => {
                g.chapter = OPEN_NORTH;
                g.story.chapter = OPEN_NORTH;
                g.territories = [true; 3];
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.stores = 12;
                g.add_food(FoodIn::Forage, 16);
                g.spend_food(FoodOut::Pride, 9);
                g.spend_food(FoodOut::Player, 3);
                g.close_food_day();
                g.collect_food(2);
                g.add_food(FoodIn::Forage, 4);
                g.spend_food(FoodOut::Pride, 2);
            }
            "field-water" | "field-pact" | "field-pact-atlas" => {
                g.chapter = if scene == "field-water" { 7 } else { 16 };
                g.story.chapter = g.chapter;
                g.territories = [true, g.chapter == 16, false];
                g.pride.stores = 2;
                g.player.pos = if scene == "field-water" {
                    WATER + V2::new(-11., 0.)
                } else {
                    SIDE_SPRING + V2::new(-5.5, 0.)
                };
            }
            "combat-charge" | "combat-counter" | "combat-melee" => {
                let counter = scene == "combat-counter";
                let melee = scene == "combat-melee";
                let world = World::new();
                g.chapter = BOSS_CHAPTER;
                g.story.chapter = BOSS_CHAPTER;
                g.territories = [true; 3];
                g.player.hunger = 80.;
                g.player.yaw = std::f32::consts::PI;
                let start = V2::new(
                    0.,
                    if counter {
                        -16.
                    } else if melee {
                        -15.3
                    } else {
                        -11.5
                    },
                );
                g.player.pos = world.resolve_body(start, g.player.yaw, Body::LION);
                let species = if melee {
                    Species::Nomad
                } else {
                    Species::Rival
                };
                let pos = world.resolve_body(V2::new(0., -20.), 0., species.body());
                let mut king = Animal::new(40, species, pos, 0.);
                king.yaw = (g.player.pos - pos).angle();
                king.alert = 8.;
                if counter {
                    king.cooldown = 1.6;
                } else if melee {
                    king.windup = 0.54;
                } else {
                    king.windup = 0.86;
                    king.rush = true;
                }
                g.animals = vec![king];
            }
            "journey-escort" | "journey-herd" => {
                let world = World::new();
                g.chapter = if scene == "journey-escort" { 9 } else { 15 };
                g.territories = [true, g.chapter == 15, false];
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.stores = 6;
                g.player.hunger = 75.;
                g.sync_story();
                g.campaign.flagged = g.chapter == 9;
                let pos = if g.chapter == 9 {
                    NACRE_FORD
                } else {
                    SIDE_SPRING + V2::new(3., -1.)
                };
                g.player.pos = world.resolve_body(pos, 0., Body::LION);
                g.player.yaw = (g.objective_pos() - g.player.pos).angle();
                g.pride.pos = world.resolve_body(g.player.pos + V2::new(-3.5, 0.), 0., Body::LION);
            }
            "encounter-rescue" | "encounter-carcass" => {
                g.chapter = 24;
                g.story.chapter = 24;
                g.territories = [true; 3];
                g.boss_dead = true;
                g.pride.stores = 6;
                let world = World::new();
                let site = LOOKOUT + V2::new(-11., -14.);
                g.start_encounter(
                    if scene.ends_with("rescue") {
                        crate::wild::EncounterKind::Rescue
                    } else {
                        crate::wild::EncounterKind::Carcass
                    },
                    site,
                    &world,
                );
                let site = g.wild.encounter.as_ref().unwrap().pos;
                g.player.yaw = std::f32::consts::PI;
                g.player.pos =
                    world.resolve_body(site + V2::new(0., 11.), g.player.yaw, Body::LION);
            }
            "outpost" => {
                let world = World::new();
                let den = crate::wild::RIVAL_DENS[0].pos;
                g.chapter = CHAPTERS.len();
                g.story.chapter = g.chapter;
                g.territories = [true; 3];
                g.boss_dead = true;
                g.campaign.pact = WaterPact::Separate;
                g.campaign.supply_clock = 90.;
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.cub_fed = 6;
                g.pride.stores = 18;
                g.player.skills = [2, 1, 1];
                g.player.level = 8;
                g.player.health = g.player.max_health();
                g.player.stamina = g.player.max_stamina();
                g.player.hunger = 75.;
                g.player.yaw = -std::f32::consts::FRAC_PI_2;
                g.player.pos = world.resolve_body(den + V2::new(14., 0.), g.player.yaw, Body::LION);
                g.pride.pos = g.player.pos + V2::new(3., 2.);
                g.update_wild(0., &world);
            }
            "pride" => {
                g.pride.recruited = true;
                g.pride.cub = true;
                g.pride.cub_fed = 8;
                g.chapter = 12;
                g.territories = [true, true, false];
                g.player.pos = CAMP + V2::new(0., -3.);
                g.pride.pos = CAMP + V2::new(-2., -1.);
                g.pride.stores = 19;
            }
            "water" => {
                g.player.pos = WATER + V2::new(-13., -7.);
                g.pride.recruited = true;
                g.pride.pos = g.player.pos + V2::new(-3., -1.);
                g.chapter = 6;
                g.territories[0] = true;
            }
            "water-choice" => {
                g.player.pos = SPRING + V2::new(0., 8.);
                g.pride.recruited = true;
                g.pride.pos = g.player.pos + V2::new(-3., 0.);
                g.pride.cub = true;
            }
            "edge" => {
                let world = World::new();
                g.player.pos = world.resolve_body(V2::new(77.3, 67.), 0.4, Body::LION);
                g.pride.recruited = true;
                g.pride.pos = g.player.pos + V2::new(-2.5, -3.);
                g.chapter = CHAPTERS.len();
                g.territories = [true; 3];
                g.boss_dead = true;
            }
            "foothill" | "foothill-locked" => {
                g.player.pos = V2::new(6., -28.8);
                if scene == "foothill" {
                    g.chapter = OPEN_SLOPE;
                    g.territories = [true, true, false];
                }
            }
            "ridge" => {
                g.player.pos = BOSS + V2::new(2., 6.);
                g.chapter = BOSS_CHAPTER;
                g.territories = [true; 3];
                g.player.level = 8;
                g.player.skills = [3, 2, 2];
                g.player.health = g.player.max_health();
                g.player.stamina = g.player.max_stamina();
                g.pride.recruited = true;
                g.pride.pos = g.player.pos + V2::new(-3., 0.);
                g.sync_story();
                if let Some(rival) = g.animals.iter_mut().find(|a| a.species == Species::Rival) {
                    rival.yaw = (g.player.pos - rival.pos).angle();
                    rival.windup = 0.7;
                }
            }
            _ => {
                g.player.pos = V2::new(0., -1.);
                g.chapter = 0;
                g.pride.stores = 3;
            }
        }
        g.fit_boundaries();
        g.time = 90.;
        g.notices.clear();
        g
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn tick(g: &mut Game, w: &World, n: usize, c: Control) {
        for _ in 0..n {
            g.update(1. / 60., c, w);
        }
    }
    #[test]
    fn rare_wildlife_is_scarce_safe_and_saved_without_duplicates() {
        let world = World::default();
        let mut g = Game::default();
        let mut appeared = [false; 2];
        for _ in 0..1000 {
            g.update_rare_wildlife(120., &world);
            for a in g.animals.iter().filter(|a| a.species.large()) {
                appeared[usize::from(a.species == Species::Elephant)] = true;
                assert!(a.pos.dist(CAMP) >= 20.);
                assert!(a.pos.dist(g.player.pos) >= 28.);
                assert!(world.body_clear(a.pos, a.yaw, a.species.body()));
            }
            assert!(g.animals.iter().filter(|a| a.species.large()).count() <= 2);
        }
        assert_eq!(appeared, [true, true]);
        let decoded: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(decoded.rng, g.rng);
        assert_eq!(decoded.rare_wildlife_timer, g.rare_wildlife_timer);
        assert_eq!(
            decoded.animals.iter().filter(|a| a.species.large()).count(),
            2
        );
        for a in g.animals.iter_mut().filter(|a| a.species.large()) {
            a.health = 0.;
            a.respawn = 5.;
        }
        g.update_animals(0.02, &world);
        assert!(
            g.animals
                .iter()
                .filter(|a| a.species.large())
                .all(|a| !a.alive())
        );
    }
    #[test]
    fn large_animals_are_peaceful_until_attacked_and_allow_escape() {
        let world = World::with_solids(vec![]);
        for species in [Species::Giraffe, Species::Elephant] {
            let mut g = Game::default();
            g.chapter = OPEN_NORTH;
            g.player.pos = V2::new(0., -35.);
            g.animals = vec![Animal::new(80, species, V2::new(0., -40.), 0.)];
            g.update_animals(0.02, &world);
            assert_eq!(g.animals[0].alert, 0.);
            g.hurt_animal(0, 26.);
            assert_eq!(g.animals[0].stun, 0.);
            g.update_animals(0.02, &world);
            assert_eq!(g.animals[0].windup, 0.9);
            g.roar();
            assert_eq!(g.animals[0].windup, 0.9);
            g.player.pos = V2::new(30., -40.);
            for _ in 0..300 {
                g.update_animals(0.02, &world);
            }
            assert_eq!(g.animals[0].alert, 0.);
            assert!(g.animals[0].pos.dist(g.animals[0].home) < 16.);
        }
    }
    #[test]
    fn hostile_melee_commits_hits_once_and_returns_on_hit_or_miss() {
        let world = World::with_solids(vec![]);
        let origin = V2::new(0., -20.);
        for species in [
            Species::Hyena,
            Species::Nomad,
            Species::Rival,
            Species::Buffalo,
            Species::Warthog,
            Species::Giraffe,
            Species::Elephant,
        ] {
            for evade in [false, true] {
                let mut g = Game::new(1);
                g.chapter = BOSS_CHAPTER;
                g.player.pos = origin
                    + V2::new(
                        0.,
                        if species.large() {
                            5.25
                        } else if matches!(species, Species::Rival | Species::Nomad) {
                            4.85
                        } else {
                            4.35
                        },
                    );
                g.player.yaw = std::f32::consts::PI;
                g.animals = vec![Animal::new(40, species, origin, 0.)];
                g.animals[0].health -= 1.;
                g.update_animals(0.02, &world);
                assert!(g.animals[0].windup > BITE_CONTACT);
                let mut peak = 0.0_f32;
                let mut hits = 0;
                for _ in 0..75 {
                    if evade && g.animals[0].strike_path.is_some() {
                        g.player.pos.x = 5.;
                    }
                    let hp = g.player.health;
                    g.events.clear();
                    g.update_animals(1. / 60., &world);
                    let a = &g.animals[0];
                    peak = peak.max(a.pos.dist(origin));
                    if g.player.health < hp {
                        hits += 1;
                        assert_eq!(a.windup, 0.);
                    }
                    if peak > 0. && a.strike_path.is_none() && a.cooldown > 0. {
                        break;
                    }
                }
                assert!(peak > 0.12, "{species:?} travel {peak}");
                assert_eq!(hits, usize::from(!evade), "{species:?}");
                assert!(g.animals[0].pos.dist(origin) < 0.01, "{species:?} landing");
                assert!(g.animals[0].cooldown > 0.8);
            }
        }
    }
    #[test]
    fn rival_charge_commits_to_aim_and_can_be_dodged() {
        let world = World::new();
        let mut hit = Game::default();
        hit.chapter = BOSS_CHAPTER;
        let origin = V2::new(0., -65.);
        hit.player.pos = origin + V2::new(0., 6.);
        hit.animals = vec![Animal::new(1, Species::Rival, origin, 0.)];
        hit.update_animals(0.016, &world);
        assert!(hit.animals[0].windup > 0.);
        let mut dodge = hit.clone();
        dodge.player.pos.x += 6.;
        for _ in 0..94 {
            hit.update_animals(0.016, &world);
            dodge.update_animals(0.016, &world);
        }
        assert!(hit.player.health < 100.);
        assert_eq!(dodge.player.health, 100.);
        assert!(hit.animals[0].pos.dist(origin) > 7.);
        assert!(hit.animals[0].cooldown > 1.);
    }
    #[test]
    fn rival_charge_reaches_the_player_before_body_separation() {
        let world = World::new();
        let mut straddling = Game::showcase("combat-charge");
        straddling.player.pos.x = 2.9;
        straddling.player.yaw = std::f32::consts::FRAC_PI_4;
        assert_eq!(
            straddling.combat_hint(&world).map(|h| h.cue),
            Some(CombatCue::Sidestep)
        );
        straddling.player.pos.x = 4.2;
        assert_eq!(
            straddling.combat_hint(&world).map(|h| h.cue),
            Some(CombatCue::WaitClear)
        );
        for fps in [20, 30, 60] {
            let dt = 1. / fps as f32;
            let dodge_at = (0.56 / dt).ceil() as usize;
            for yaw in [0., std::f32::consts::FRAC_PI_2, std::f32::consts::PI] {
                let mut g = Game::showcase("combat-charge");
                g.player.yaw = yaw;
                assert_eq!(
                    g.combat_hint(&world).map(|h| h.cue),
                    Some(CombatCue::Sidestep)
                );
                let mut dodged = g.clone();
                for frame in 0..(1.7 / dt).ceil() as usize {
                    g.update(dt, Control::default(), &world);
                    dodged.update(
                        dt,
                        Control {
                            movement: if frame >= dodge_at {
                                V2::new(-1., 0.)
                            } else {
                                V2::default()
                            },
                            jump: frame == dodge_at,
                            ..Control::default()
                        },
                        &world,
                    );
                }
                assert_eq!(g.player.health, 66., "stationary yaw {yaw} at {fps} fps");
                assert!(g.animals[0].charge_hit);
                assert_eq!(
                    dodged.player.health, 100.,
                    "sidestep from yaw {yaw} at {fps} fps"
                );
            }
        }
    }
    #[test]
    fn the_king_flanks_the_south_boulder_after_losing_sight_of_the_player() {
        let world = World::new();
        for fps in [20, 30, 60] {
            let mut g = Game::new(1);
            g.chapter = BOSS_CHAPTER;
            g.territories = [true; 3];
            g.campaign.pact = WaterPact::Shared;
            g.player.pos = V2::new(-42.401, -60.121);
            let mut king = Animal::new(40, Species::Rival, BOSS, 0.);
            king.pos = V2::new(-53., -56.872);
            king.yaw = (g.player.pos - king.pos).angle();
            king.alert = 6.;
            king.health = 11.3;
            assert!(!world.melee_clear(king.pos, g.player.pos));
            g.animals = vec![king];
            let mut warned = false;
            for step in 0..(fps * 4) {
                g.update_animals(1. / fps as f32, &world);
                let king = &g.animals[0];
                assert!(world.body_clear(king.pos, king.yaw, Species::Rival.body()));
                assert!(king.pos.dist(BOSS) <= RIVAL_CHASE_LIMIT);
                if king.windup > 0. {
                    assert!(world.melee_clear(king.pos, g.player.pos));
                    eprintln!(
                        "at {fps} Hz the king resumes combat after {:.2} s",
                        (step + 1) as f32 / fps as f32
                    );
                    warned = true;
                    break;
                }
            }
            assert!(
                warned,
                "king stays behind the rock at {fps} FPS: {:?}",
                g.animals[0].pos
            );
        }
    }
    #[test]
    fn the_king_breaks_off_at_the_ridge_and_the_charge_preview_stops_there() {
        let world = World::with_solids(vec![]);
        let home = V2::new(0., -55.);
        let mut g = Game::default();
        g.chapter = BOSS_CHAPTER;
        let mut king = Animal::new(40, Species::Rival, home, 0.);
        king.pos += V2::new(0., RIVAL_CHASE_LIMIT - 1.);
        king.alert = 5.;
        king.windup = 0.2;
        king.rush = true;
        g.player.pos = home + V2::new(0., RIVAL_ESCAPE_LIMIT + 1.);
        let lane = king.charge_lane().unwrap();
        assert!((lane.length - (1. + CHARGE_NOSE + CHARGE_RADIUS)).abs() < 0.001);
        g.animals = vec![king];
        let mut furthest: f32 = 0.;
        for _ in 0..240 {
            g.update_animals(1. / 60., &world);
            furthest = furthest.max(g.animals[0].pos.dist(home));
        }
        assert!(furthest <= RIVAL_CHASE_LIMIT + 0.001);
        assert!(g.animals[0].pos.dist(home) < 4.);
        assert_eq!(g.animals[0].alert, 0.);
        assert_eq!(g.player.health, 100.);

        g.animals[0] = Animal::new(40, Species::Rival, home, 0.);
        g.animals[0].pos += V2::new(0., RIVAL_CHASE_LIMIT + 0.2);
        g.player.pos = home + V2::new(0., RIVAL_CHASE_LIMIT - 3.);
        g.update_animals(1. / 60., &world);
        assert!(
            g.animals[0].windup > 0.,
            "the king still fights a nearby lion"
        );
    }
    #[test]
    fn melee_cue_matches_contact_in_front_but_not_at_the_flank_or_behind_cover() {
        let open = World::with_solids(vec![]);
        let origin = V2::new(0., -20.);
        let blocked = World::with_solids(vec![Solid {
            pos: origin + V2::new(0., 2.4),
            radius: 0.35,
            top: 2.,
        }]);
        let mut fighter = Animal::new(201, Species::Nomad, origin, 0.);
        fighter.alert = 5.;
        fighter.windup = 0.48;
        let mut seed = Game::default();
        seed.chapter = 6;
        seed.animals = vec![fighter];
        seed.player.yaw = std::f32::consts::PI;
        seed.player.pos = origin + V2::new(0., 4.7);
        let warning = seed.combat_hint(&open).unwrap();
        assert_eq!(warning.cue, CombatCue::Dodge);
        assert_eq!(warning.source, origin);
        assert_eq!(warning.bearing(seed.player.pos, 0.).0, "Behind you");
        let mut cover = seed.clone();
        assert!(cover.combat_hint(&blocked).is_none());
        let mut flank = seed.clone();
        flank.player.pos = origin + V2::new(4.4, 0.);
        assert!(flank.combat_hint(&open).is_none());
        for _ in 0..30 {
            seed.update_animals(1. / 60., &open);
            cover.update_animals(1. / 60., &blocked);
            flank.update_animals(1. / 60., &open);
        }
        assert_eq!(seed.player.health, 76.);
        assert_eq!(cover.player.health, 100.);
        assert_eq!(flank.player.health, 100.);
    }
    #[test]
    fn a_dodge_tap_keeps_its_direction_even_through_reload() {
        let arena = World::with_solids(vec![]);
        for hz in [20, 30, 60] {
            let mut base = Game::default();
            base.animals.clear();
            base.player.pos = V2::new(0., -22.);
            for (movement, target) in [
                (V2::new(0.65, 0.), V2::new(2.4, 0.)),
                (V2::default(), V2::new(0., -2.4)),
            ] {
                let mut g = base.clone();
                let dt = 1. / hz as f32;
                g.update(
                    dt,
                    Control {
                        movement,
                        jump: true,
                        ..Default::default()
                    },
                    &arena,
                );
                let data = serde_json::to_vec(&g).unwrap();
                g = serde_json::from_slice(&data).unwrap();
                for _ in 0..hz {
                    g.update(dt, Control::default(), &arena);
                }
                assert!(g.player.pos.dist(base.player.pos + target) < 0.001, "{hz}");
                assert!(
                    g.player.dodge_direction.is_none(),
                    "keeping a previous direction would affect a later press"
                );
            }
        }
        let mut at_wall = Game::default();
        at_wall.animals.clear();
        at_wall.chapter = OPEN_NORTH;
        at_wall.player.pos = V2::new(PLAY_X - 1., 0.);
        at_wall.update(
            0.05,
            Control {
                movement: V2::new(1., 0.),
                jump: true,
                ..Default::default()
            },
            &arena,
        );
        tick(&mut at_wall, &arena, 20, Control::default());
        assert!(arena.body_clear(at_wall.player.pos, at_wall.player.yaw, Body::LION));
        assert!(at_wall.player.pos.x <= PLAY_X - Body::LION.radius + 0.001);
    }
    #[test]
    fn dodge_height_drives_flight_and_one_landing_in_simulation_time() {
        let arena = World::with_solids(vec![]);
        for hz in [20, 30, 60] {
            let mut g = Game::default();
            g.animals.clear();
            let dt = 1. / hz as f32;
            g.update(
                dt,
                Control {
                    jump: true,
                    ..Default::default()
                },
                &arena,
            );
            let mut progress = g.player.jump_progress().unwrap();
            assert!((progress - dt / DODGE_FLIGHT).abs() < 0.0001);
            while g.player.jump > 0. {
                g.update(dt, Control::default(), &arena);
                if let Some(next) = g.player.jump_progress() {
                    assert!(next > progress && g.player.landing == 0.);
                    progress = next;
                }
            }
            assert!(progress > 0.85);
            assert_eq!(g.player.landing, JUMP_LAND_TIME);
            for _ in 0..=(JUMP_LAND_TIME * hz as f32).ceil() as u32 {
                g.update(dt, Control::default(), &arena);
            }
            assert_eq!(g.player.landing, 0.);
            assert!(g.player.jump_progress().is_none());
        }
    }

    #[test]
    fn holding_attack_does_not_interrupt_a_committed_dodge() {
        let arena = World::with_solids(vec![]);
        let mut g = Game::default();
        g.animals.clear();
        g.player.pos = V2::new(0., -22.);
        let attack = Control {
            attack: true,
            ..Control::default()
        };
        g.update(1. / 60., attack, &arena);
        assert!(g.player.attack > 0.);
        g.update(
            1. / 60.,
            Control {
                movement: V2::new(1., 0.),
                jump: true,
                ..attack
            },
            &arena,
        );
        while g.player.jump > 0. {
            assert_eq!(g.player.attack, 0.);
            g.update(1. / 60., attack, &arena);
        }
        assert!(g.player.pos.dist(V2::new(2.4, -22.)) < 0.001);
        assert_eq!(g.player.attack, 0.);
        g.update(1. / 60., attack, &arena);
        assert!(
            g.player.attack > 0.,
            "attack resumes as the paws return to the ground"
        );
    }
    #[test]
    fn rival_pack_leaves_time_to_land_between_bites() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.chapter = 10;
        g.player.pos = V2::new(48., 22.);
        g.player.invulnerable = 6.;
        g.animals = [V2::new(0., 3.5), V2::new(3.5, 0.), V2::new(0., -3.5)]
            .into_iter()
            .enumerate()
            .map(|(i, offset)| {
                Animal::new(210 + i as u32, Species::Nomad, g.player.pos + offset, 0.)
            })
            .collect();
        let mut contacts = Vec::new();
        for tick in 0..240 {
            let before: [bool; 3] = std::array::from_fn(|i| g.animals[i].windup > 0.);
            g.update_animals(1. / 60., &world);
            for (a, was_winding_up) in g.animals.iter().zip(before) {
                if was_winding_up && a.windup == 0. {
                    contacts.push(tick);
                }
            }
        }
        assert!(contacts.len() >= 3, "{contacts:?}");
        assert!(
            contacts.windows(2).all(|pair| pair[1] - pair[0] >= 46),
            "{contacts:?}"
        );
    }
    #[test]
    fn a_roaming_hyena_returns_to_its_range_instead_of_following_to_the_ambush() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.chapter = 3;
        g.player.pos = AMBUSH_APPROACH;
        let home = V2::new(-61., -22.);
        let pos = g.player.pos + V2::new(0., -6.);
        let mut hyena = Animal::new(18, Species::Hyena, home, 0.);
        hyena.pos = pos;
        hyena.alert = 6.;
        g.animals = vec![hyena];
        for _ in 0..90 {
            g.update_animals(1. / 60., &world);
        }
        let hyena = &g.animals[0];
        assert_eq!(hyena.alert, 0.);
        assert!(hyena.pos.dist(home) < pos.dist(home) - 5.);
        assert_eq!(g.player.health, 100.);
    }
    #[test]
    fn a_stationary_lion_cannot_finish_herding_but_following_the_rear_marker_can() {
        let terrain = World::new();
        let mut g = Game::showcase("journey-herd");
        g.player.pos = V2::new(-0.455, -41.099);
        for _ in 0..360 {
            g.update(1. / 60., Control::default(), &terrain);
        }
        assert_eq!(g.chapter, 15);
        let (_, zebra, bend) = g.herd_route().unwrap();
        assert!(zebra.dist(bend) > 1.3);
        for _ in 0..680 {
            if g.chapter != 15 {
                break;
            }
            let delta = g.objective_pos() - g.player.pos;
            g.update(
                1. / 60.,
                Control {
                    movement: delta.unit() * (delta.len() / 0.55).min(1.),
                    ..Default::default()
                },
                &terrain,
            );
        }
        assert_eq!(g.chapter, 16);
        assert_eq!(g.campaign.pact, WaterPact::Undecided);
    }
    #[test]
    fn sena_reaches_the_claimed_south_stone_when_injured_and_without_food() {
        let world = World::new();
        let mut g = Game::showcase("field-pact");
        g.chapter = 17;
        g.campaign.pact = WaterPact::Shared;
        g.animals.clear();
        g.wild.dens_seen = [true; 3];
        g.wild.safe_for = [600.; 3];
        g.wild.next_event = 600.;
        g.player.pos = STONES[2] + V2::new(4., 0.);
        g.player.hunger = 80.;
        g.pride.recruited = true;
        g.pride.stores = 0;
        g.pride.health = 8.;
        g.pride.pos = STONES[2] + V2::new(17., 3.);
        g.sync_story();
        g.animals.push(Animal::new(
            56,
            Species::Gazelle,
            STONES[2] + V2::new(9., 8.),
            1.,
        ));
        assert_eq!(g.objective_pos(), STONES[2]);
        g.update(
            1. / 60.,
            Control {
                roar: true,
                ..Control::default()
            },
            &world,
        );
        assert!(g.territories[2]);
        assert_eq!(g.chapter, 17);
        for _ in 0..600 {
            if g.chapter == 18 {
                break;
            }
            g.update(1. / 60., Control::default(), &world);
        }
        assert_eq!(g.chapter, 18, "Sena stalled at {:?}", g.pride.pos);
        assert_eq!(g.pride.stores, 14);
    }
    #[test]
    fn following_the_markers_completes_escorts_and_herding_with_movement() {
        let world = World::new();
        let mut opening = Game::showcase("journey-escort");
        let last_guide = opening.campaign.guide;
        assert_eq!(opening.objective_pos(), last_guide);
        for _ in 0..60 {
            opening.update(1. / 60., Control::default(), &world);
        }
        assert_eq!(opening.campaign.guide, last_guide);
        assert_eq!(opening.chapter, 9);
        let mut supply_escort = Game::showcase("journey-escort");
        supply_escort.chapter = 11;
        supply_escort.territories[1] = true;
        supply_escort.sync_story();
        let mut final_escort = Game::new(1);
        final_escort.chapter = 23;
        final_escort.pride.recruited = true;
        final_escort.pride.cub = true;
        final_escort.pride.stores = 8;
        final_escort.territories = [true; 3];
        final_escort.player.pos = CUB_PATH[0];
        final_escort.sync_story();
        assert_eq!(final_escort.objective_pos(), final_escort.campaign.guide);
        for mut game in [
            opening,
            supply_escort,
            Game::showcase("journey-herd"),
            final_escort,
        ] {
            let chapter = game.chapter;
            game.player.hunger = 75.;
            game.animals.retain(|a| a.id == HERD_ID);
            game.wild.dens_seen = [true; 3];
            game.wild.safe_for = [600.; 3];
            game.wild.next_event = 600.;
            for _ in 0..3000 {
                if game.chapter > chapter {
                    break;
                }
                let to = game.objective_pos() - game.player.pos;
                game.update(
                    1. / 30.,
                    Control {
                        movement: to.unit() * (to.len() / 0.5).min(1.),
                        interact: chapter == 11 && game.story_interaction_ready(),
                        ..Control::default()
                    },
                    &world,
                );
            }
            assert_eq!(
                game.chapter,
                chapter + 1,
                "chapter {chapter}: pos {:?}, guide {:?}, herd {:?}, next {:?}",
                game.player.pos,
                game.story_guide(),
                game.herd_route(),
                game.objective_pos(),
            );
            assert!(game.validate());
        }
    }
    #[test]
    fn complete_journey_has_reachable_reward_chain() {
        fn check(g: &mut Game, w: &World, expected: usize) {
            assert_eq!(g.chapter, expected, "progress: {:?}", g.progress());
            if expected == 1 {
                assert!(g.objective().is_none());
                assert_eq!(g.objective_hint().0, CHAPTERS[1].hint.0);
            } else if expected < CHAPTERS.len() {
                let p = g.objective().expect("active chapter has a marker").0;
                assert!(
                    g.access().contains(p),
                    "closed objective: {expected} at {p:?}"
                );
            } else {
                assert!(g.objective().is_none());
            }
            let save = crate::save::SaveData {
                game: Some(g.clone()),
                ..Default::default()
            };
            *g = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert_eq!(g.chapter, expected);
            assert!(w.body_clear(g.player.pos, g.player.yaw, Body::LION));
        }
        fn place(g: &mut Game, w: &World, pos: V2) {
            assert!(g.access().contains(pos));
            g.player.pos = w.resolve_body(pos, g.player.yaw, Body::LION);
        }
        fn action(g: &mut Game, w: &World, pos: V2, interact: bool, roar: bool) {
            place(g, w, pos);
            g.update(
                1. / 60.,
                Control {
                    interact,
                    roar,
                    ..Default::default()
                },
                w,
            );
        }
        fn defeat(g: &mut Game, is_target: impl Fn(&Animal) -> bool) {
            for i in 0..g.animals.len() {
                if is_target(&g.animals[i]) {
                    g.hurt_animal(i, 2000.);
                }
            }
        }
        fn escort(g: &mut Game, w: &World) {
            let start = g.chapter;
            for _ in 0..2200 {
                if g.chapter != start || g.story_interaction_ready() {
                    return;
                }
                let (from, _) = g.story_guide().unwrap();
                let p = if start == 11 && from.dist(CAMP) < 10. {
                    CAMP_APPROACH
                } else {
                    from + V2::new(0., -2.)
                };
                place(g, w, p);
                g.update(0.05, Control::default(), w);
            }
            panic!("guide stuck in chapter {start}: {:?}", g.story_guide());
        }
        fn follow_markers(g: &mut Game, w: &World, chapter: usize) {
            for &point in g.story_route() {
                action(g, w, point, false, false);
            }
            check(g, w, chapter + 1);
        }

        let w = World::new();
        let mut g = Game::new(1);
        // Use local waypoints and direct damage for territory battles so this
        // test exercises quest and save contracts independently of combat balance.
        let prey = 0;
        let approach = g.animals[prey].pos - V2::new(0., 2.);
        place(&mut g, &w, approach);
        g.player.yaw = 0.;
        g.bite_contact(&w);
        g.bite_contact(&w);
        g.interact();
        g.advance_story();
        check(&mut g, &w, 1);
        assert_eq!(g.pride.stores, 1);
        action(&mut g, &w, CAMP, true, false);
        check(&mut g, &w, 2);
        assert_eq!(g.pride.stores, 0);
        action(&mut g, &w, LOOKOUT, true, false);
        check(&mut g, &w, 3);
        let i = g.animals.iter().position(|a| a.id == 103).unwrap();
        g.animals[i].sena_hit = true;
        g.hurt_animal(i, 100.);
        let pos = g.animals[i].pos;
        action(&mut g, &w, pos, true, false);
        check(&mut g, &w, 4);
        action(&mut g, &w, CAMP, true, false);
        check(&mut g, &w, 5);
        assert!(g.access().contains(WATER));
        defeat(&mut g, |a| a.id == 105);
        action(&mut g, &w, STONES[0] + V2::new(3., 0.), false, true);
        check(&mut g, &w, 6);
        assert!(g.access().contains(WATER));
        action(&mut g, &w, WATER + V2::new(-11., 0.), true, false);
        check(&mut g, &w, 7);
        follow_markers(&mut g, &w, 7);
        defeat(&mut g, |a| matches!(a.id, 4 | 5));
        action(&mut g, &w, CUB, true, false);
        check(&mut g, &w, 9);
        action(&mut g, &w, NARA, true, false);
        escort(&mut g, &w);
        check(&mut g, &w, 10);
        tick(&mut g, &w, 1, Control::default()); // Spawn the crossing guards.
        assert_eq!(g.rival_alive(1), 3);
        assert_eq!(g.progress(), (0, 4));
        defeat(&mut g, |a| (210..220).contains(&a.id));
        assert_eq!(g.progress(), (3, 4));
        tick(&mut g, &w, 120, Control::default());
        action(&mut g, &w, STONES[1] + V2::new(-3., 0.), false, true);
        assert!(
            g.territories[1],
            "east claim: stamina={} cooldown={} distance={}",
            g.player.stamina,
            g.player.roar,
            g.player.pos.dist(STONES[1])
        );
        check(&mut g, &w, 11);
        assert!(g.access().contains(SPRING));
        escort(&mut g, &w);
        action(&mut g, &w, CAMP_APPROACH, true, false);
        check(&mut g, &w, 12);
        assert_eq!(g.waters(), 1);
        follow_markers(&mut g, &w, 12);
        action(&mut g, &w, OVERLOOK, true, false);
        check(&mut g, &w, 14);
        follow_markers(&mut g, &w, 14);
        for _ in 0..350 {
            if g.chapter != 15 {
                break;
            }
            let zebra = g.animals.iter().find(|a| a.id == HERD_ID).unwrap().pos;
            place(&mut g, &w, zebra - (HERD_BEND - zebra).unit() * 4.);
            g.update(0.05, Control::default(), &w);
        }
        check(&mut g, &w, 16);
        let at_bend = g.animals.iter().find(|a| a.id == HERD_ID).unwrap().pos;
        assert!(at_bend.dist(HERD_BEND) < 2.);
        tick(&mut g, &w, 24, Control::default());
        let leaving = g.animals.iter().find(|a| a.id == HERD_ID).unwrap();
        assert!(leaving.alive() && leaving.pos.dist(at_bend) > 1.);

        for pact in [WaterPact::Shared, WaterPact::Separate] {
            let mut g = g.clone();
            if pact == WaterPact::Shared {
                action(&mut g, &w, SPRING, true, false);
            } else {
                action(&mut g, &w, SIDE_SPRING, false, true);
                place(&mut g, &w, CAMP_APPROACH);
                tick(&mut g, &w, 450, Control::default());
            }
            check(&mut g, &w, 17);
            assert_eq!(g.campaign.pact, pact);
            assert!(g.access().contains(HERD_TRACKS[0]));
            assert_eq!(
                g.animals.iter().any(|a| a.id == 120 && a.alive()),
                pact == WaterPact::Separate
            );
            defeat(&mut g, |a| a.id == 120);
            let stone = STONES[2] + V2::new(3., 0.);
            action(&mut g, &w, stone, false, true);
            assert!(g.territories[2]);
            // Slot the companion into the visit radius; guide walking on
            // actual terrain is covered independently.
            g.pride.pos = stone + V2::new(0., -4.);
            let stock = g.pride.stores;
            let gifts = g.food_today().gifts;
            tick(&mut g, &w, 1, Control::default());
            check(&mut g, &w, 18);
            assert_eq!(g.pride.stores, stock.max(pact.opening_reserve()));
            assert_eq!(
                g.food_today().gifts - gifts,
                pact.opening_reserve().saturating_sub(stock)
            );
            assert_eq!((g.waters(), g.members()), (2, 6));
            action(&mut g, &w, HERD_TRACKS[0], true, false);
            check(&mut g, &w, 19);
            follow_markers(&mut g, &w, 19);
            let reserve = g.food_plan().1;
            place(&mut g, &w, CAMP_APPROACH);
            for _ in 0..3600 {
                if g.pride.stores >= reserve + 2 {
                    break;
                }
                g.update(0.05, Control::default(), &w);
            }
            assert!(g.pride.stores >= reserve + 2);
            action(&mut g, &w, RIDGE_RENDEZVOUS, true, false);
            check(&mut g, &w, 21);
            assert!(g.pride.stores >= reserve);
            let boss = g
                .animals
                .iter()
                .find(|a| a.species == Species::Rival)
                .unwrap();
            assert_eq!(boss.home, g.boss_clue());
            defeat(&mut g, |a| a.species == Species::Rival);
            tick(&mut g, &w, 1, Control::default());
            check(&mut g, &w, 22);
            action(&mut g, &w, DISCOVERIES[5].0, true, false);
            check(&mut g, &w, 23);
            escort(&mut g, &w);
            check(&mut g, &w, 24);
            assert!(g.achievements[9]);
        }
    }
    #[test]
    fn empty_den_does_not_create_food() {
        let mut g = Game::default();
        g.player.pos = CAMP;
        g.interact();
        assert_eq!(g.pride.stores, 0);
        assert!(!g.upgrade(9));
        g.player.points = 0;
        assert!(!g.upgrade(0));
    }
    #[test]
    fn defeat_keeps_progress_and_food_is_bounded() {
        let w = World::new();
        let mut g = Game::default();
        g.chapter = 5;
        g.territories[0] = true;
        g.pride.stores = 9;
        let fallen = V2::new(-30., -14.);
        g.player.pos = fallen;
        g.hurt_player(1000.);
        assert_eq!(g.pride.stores, 7);
        assert_eq!(g.player.pos, fallen);
        assert_eq!(
            g.retreat,
            Some(Retreat {
                cause: DefeatCause::Combat,
                meals_lost: 2
            })
        );
        let save = crate::save::SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = crate::save::SaveData::decode(&serde_json::to_vec(&save).unwrap())
            .unwrap()
            .game
            .unwrap();
        g.hurt_player(1000.);
        let time = g.time;
        g.update(
            0.05,
            Control {
                movement: V2::new(1., 0.),
                ..Control::default()
            },
            &w,
        );
        assert_eq!(
            (g.pride.stores, g.stats.defeats, g.player.pos, g.time),
            (7, 1, fallen, time)
        );
        g.complete_retreat(&w);
        g.complete_retreat(&w);
        assert_eq!((g.pride.stores, g.stats.defeats), (7, 1));
        assert_eq!(g.chapter, 5);
        assert!(g.territories[0]);
        assert!(g.player.pos.dist(CAMP) <= 4.);
        assert!(w.body_clear(g.player.pos, g.player.yaw, Body::LION));
        assert_eq!(g.player.health, g.player.max_health() * 0.5);
        assert!(g.validate());
        let i = 0;
        g.hurt_animal(i, 999.);
        g.player.pos = g.animals[i].pos;
        g.pride.stores = g.food_capacity();
        g.interact();
        assert_eq!(g.pride.stores, g.food_capacity());
        assert_eq!(g.animals[i].food, 1);
    }
    #[test]
    fn hunger_ends_the_run_when_food_and_fullness_reach_zero() {
        let w = World::new();
        let mut g = Game::new(1);
        g.player.hunger = 0.001;
        g.player.invulnerable = 5.;
        let mut has_food = g.clone();
        has_food.pride.stores = 2;
        has_food.update(0.02, Control::default(), &w);
        assert_eq!(has_food.player.hunger, 36.);
        assert_eq!(has_food.pride.stores, 1);
        assert_eq!(has_food.campaign.meals, 1);
        has_food.update(0.02, Control::default(), &w);
        assert!(has_food.retreat.is_none());
        assert_eq!((has_food.pride.stores, has_food.campaign.meals), (1, 1));

        g.update(0.02, Control::default(), &w);
        assert_eq!(
            g.retreat,
            Some(Retreat {
                cause: DefeatCause::Hunger,
                meals_lost: 0
            })
        );
        assert_eq!(g.player.health, 0.);
        assert_eq!(g.stats.defeats, 1);
        assert!(g.validate());
        g.complete_retreat(&w);
        assert_eq!(g.player.hunger, 35.);
        g.update(0.02, Control::default(), &w);
        assert!(g.retreat.is_none());
    }
    #[test]
    fn simulation_stays_finite_during_long_mixed_input_run() {
        let mut g = Game::default();
        let w = World::new();
        let mut rng = Rng(87);
        for i in 0..25000 {
            let c = Control {
                movement: V2::from_angle((i as f32 * 0.013).sin() * 4.),
                attack: i % 38 == 0,
                jump: i % 93 == 0,
                interact: i % 180 == 0,
                roar: i % 440 == 0,
                sprint: i % 600 < 250,
                stalk: i % 600 > 500,
            };
            g.update(0.016 + rng.float() * 0.006, c, &w);
            g.complete_retreat(&w);
            if i % 100 == 0 {
                assert!(g.validate(), "invalid simulation at {i}");
            }
        }
    }
    #[test]
    fn invalid_frame_time_does_not_poison_state() {
        let mut g = Game::default();
        let w = World::new();
        for dt in [f32::NAN, f32::INFINITY, -1., 0.] {
            g.update(dt, Control::default(), &w);
        }
        assert!(g.validate());
        assert_eq!(g.time, 0.);
    }
    #[test]
    fn roar_claim_requires_no_predator() {
        let mut g = Game::default();
        g.chapter = 5;
        g.sync_story();
        g.player.pos = STONES[0];
        let i = g.animals.iter().position(|a| a.id == 105).unwrap();
        g.animals[i].pos = STONES[0] + V2::new(5., 0.);
        g.roar();
        assert!(!g.territories[0]);
        g.animals[i].health = 0.;
        g.player.roar = 0.;
        g.player.stamina = 100.;
        g.roar();
        assert!(g.territories[0]);
    }
    #[test]
    fn claim_keeps_guard_remains_available_after_the_chapter_changes() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        g.chapter = 5;
        g.sync_story();
        g.player.pos = STONES[0];
        let index = g.animals.iter().position(|a| a.id == 105).unwrap();
        let position = g.animals[index].pos;
        g.hurt_animal(index, 500.);
        g.roar();
        g.advance_story();
        assert_eq!(g.chapter, 6);
        let remains = g.animals.iter().find(|a| a.id == 105).unwrap();
        assert_eq!(remains.pos, position);
        assert!(!remains.alive() && remains.corpse > 0.);
        g.update_animals(0.05, &world);
        assert!(g.animals.iter().any(|a| a.id == 105 && a.corpse > 0.));
    }
    #[test]
    fn roaming_hyena_breaks_off_at_story_crossings() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        for (chapter, player) in [(15, HERD_BEND + V2::new(0., 5.)), (18, HERD_TRACKS[0])] {
            g.chapter = chapter;
            g.player.pos = player;
            let home = player + V2::new(-18., 6.);
            let mut hyena = Animal::new(12, Species::Hyena, home, 0.);
            hyena.pos = g.player.pos + V2::new(2.5, 0.);
            hyena.alert = 6.;
            hyena.windup = 0.02;
            let start = hyena.pos;
            g.animals = vec![hyena];
            let health = g.player.health;
            for _ in 0..30 {
                g.update_animals(0.05, &world);
            }
            assert_eq!(g.player.health, health);
            assert_eq!(g.animals[0].windup, 0.);
            assert!(g.animals[0].pos.dist(home) < start.dist(home) - 2.);
        }
    }
    #[test]
    fn ford_roar_scatters_near_wounded_guards_but_leaves_the_claim_contested() {
        let mut g = Game::default();
        g.chapter = 10;
        g.sync_story();
        g.wild.dens_seen[1] = true;
        g.player.pos = STONES[1] + V2::new(-3., 0.);
        g.animals = [(1., 50.), (4., 51.), (18., 35.)]
            .into_iter()
            .enumerate()
            .map(|(i, (distance, hp))| {
                let mut a = Animal::new(
                    210 + i as u32,
                    Species::Nomad,
                    g.player.pos + V2::new(0., distance),
                    0.,
                );
                a.health = hp;
                a
            })
            .collect();
        assert!(g.objective_hint().0.starts_with("Y"));
        g.roar();
        assert_eq!(g.player.stamina, 80.);
        let retreating = &g.animals[0];
        let from = retreating.pos;
        assert!(retreating.alive() && retreating.departure.is_some());
        assert!(g.animals[1..].iter().all(Animal::active));
        assert_eq!(g.progress(), (1, 4));
        assert!(!g.territories[1]);
        let mut g: Game = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        let world = World::with_solids(vec![]);
        for _ in 0..20 {
            g.update_animals(0.05, &world);
        }
        assert!(g.animals[0].pos.dist(from) > 3.);
        assert_eq!(g.progress(), (1, 4));
    }
    #[test]
    fn rescue_and_recruit_cannot_skip_their_requirements() {
        let mut g = Game::default();
        g.player.pos = LOOKOUT;
        g.pride.stores = 2;
        g.interact();
        assert!(!g.pride.recruited);
        g.chapter = 2;
        g.interact();
        assert!(g.pride.recruited);
        g.chapter = 8;
        g.sync_story();
        g.player.stalking = false;
        g.player.pos = CUB;
        g.interact();
        assert!(!g.pride.cub);
        for a in &mut g.animals {
            if a.pos.dist(CUB) < 13. {
                a.health = 0.;
            }
        }
        g.interact();
        assert!(g.pride.cub);
    }
    #[test]
    fn closing_the_cub_scene_allows_a_neutral_input_before_leaving() {
        let mut g = Game::default();
        let world = World::new();
        g.chapter = 9;
        g.territories[0] = true;
        g.pride.cub = true;
        g.pride.recruited = true;
        g.pride.stores = 2;
        g.pride.pos = CUB_TRACK;
        g.player.pos = CUB + V2::new(-4., 4.);
        g.player.health = 66.;
        g.player.hunger = 60.;
        for _ in 0..60 {
            g.update(1. / 60., Control::default(), &world);
        }
        assert_eq!(g.player.health, 66.);
        assert!(
            g.animals
                .iter()
                .filter(|a| CUB_PURSUERS.contains(&a.id))
                .all(|a| a.alert == 0. && a.alive())
        );
        for _ in 0..1000 {
            if g.story_interaction_ready() {
                break;
            }
            let delta = g.objective_pos() - g.player.pos;
            g.update(
                1. / 60.,
                Control {
                    movement: delta.unit(),
                    stalk: true,
                    ..Control::default()
                },
                &world,
            );
        }
        assert!(g.story_interaction_ready());
        assert_eq!(g.player.health, 66.);
    }

    #[test]
    fn jumping_evades_melee_and_sprint_uses_stamina() {
        let mut g = Game::default();
        g.player.pos = V2::new(0., -25.);
        g.animals.clear();
        g.player.jump = 1.;
        g.hurt_player(30.);
        assert_eq!(g.player.health, 100.);
        let w = World::with_solids(vec![]);
        tick(
            &mut g,
            &w,
            45,
            Control {
                movement: V2::new(0., 1.),
                sprint: true,
                ..Default::default()
            },
        );
        assert!(g.player.stamina < 95.);
        assert!(g.stats.steps > 5.);
    }
    #[test]
    fn stick_deflection_scales_speed_without_diagonal_boost() {
        let world = World::with_solids(vec![]);
        for (movement, expected) in [
            (V2::new(0.25, 0.), 1.125),
            (V2::new(0.5, 0.), 2.25),
            (V2::new(1., 0.), 4.5),
            (V2::new(1., 1.), 4.5),
            (V2::default(), 0.),
        ] {
            let mut game = Game::default();
            game.player.pos = V2::default();
            tick(
                &mut game,
                &world,
                60,
                Control {
                    movement,
                    ..Default::default()
                },
            );
            assert!((game.player.pos.len() - expected).abs() < 0.001);
            assert!((game.player.speed - expected).abs() < 0.001);
        }
    }

    #[test]
    fn pounce_travels_out_and_back_without_crossing_a_rock() {
        for blocked in [false, true] {
            let origin = V2::new(0., -20.);
            let world = World::with_solids(if blocked {
                vec![Solid {
                    pos: origin + V2::new(0., 2.9),
                    radius: 0.4,
                    top: 2.,
                }]
            } else {
                vec![]
            });
            let mut g = Game::new(1);
            g.player.pos = origin;
            g.player.yaw = 0.;
            g.animals.clear();
            for _ in 0..3 {
                g.start_bite();
                let mut farthest = 0.0_f32;
                for _ in 0..32 {
                    g.update(1. / 60., Control::default(), &world);
                    farthest = farthest.max(g.player.pos.z - origin.z);
                    assert!(world.body_clear(g.player.pos, g.player.yaw, Body::LION));
                }
                assert!(g.player.pos.dist(origin) < 0.001);
                if blocked {
                    assert!(farthest < 0.7);
                } else {
                    assert!((farthest - BITE_DISTANCE).abs() < 0.001);
                }
            }
        }
    }
    #[test]
    fn bite_only_lands_on_closure_and_checks_current_reach() {
        let world = World::new();
        let mut g = Game::default();
        g.player.pos = V2::default();
        g.animals = vec![Animal::new(0, Species::Hyena, V2::new(0., 2.8), 0.)];
        g.animals[0].windup = 0.7;
        g.update(
            0.04,
            Control {
                attack: true,
                ..Default::default()
            },
            &world,
        );
        assert!(g.events.contains(&Event::Attack));
        let mut escaped = g.clone();
        escaped.animals[0].pos.z += 8.;
        for game in [&mut g, &mut escaped] {
            for _ in 0..4 {
                game.update(0.04, Control::default(), &world);
                assert!(!game.events.contains(&Event::Hit));
            }
            game.update(0.04, Control::default(), &world);
        }
        assert!(g.events.contains(&Event::Hit));
        assert!(!escaped.events.contains(&Event::Hit));
        let hp = g.animals[0].health;
        for _ in 0..7 {
            g.update(0.04, Control::default(), &world);
            assert_eq!(g.animals[0].health, hp);
        }
    }
    #[test]
    fn hits_apply_stun_knockback_and_interrupt_windups() {
        let world = World::new();
        let mut g = Game::default();
        g.animals = vec![Animal::new(0, Species::Hyena, V2::new(0., 3.), 0.)];
        g.player.pos = V2::default();
        g.player.yaw = 0.;
        g.animals[0].windup = 0.7;
        let start = g.animals[0].pos;
        g.bite_contact(&world);
        assert!(g.animals[0].stun > 0.);
        assert_eq!(g.animals[0].windup, 0.);
        assert!(g.animals[0].knock.len() > 1.);
        for _ in 0..12 {
            g.update(1. / 60., Control::default(), &world);
        }
        assert!(
            g.animals[0].pos.dist(start) > 0.5,
            "knockback shoves the animal"
        );

        // The boss keeps a shorter stagger so its charge remains threatening.
        let mut boss = Game::default();
        boss.chapter = BOSS_CHAPTER;
        boss.animals = vec![Animal::new(1, Species::Rival, V2::new(0., 3.), 0.)];
        boss.player.pos = V2::default();
        boss.bite_contact(&world);
        assert!(boss.animals[0].stun > 0. && boss.animals[0].stun < 0.4);
    }
    #[test]
    fn low_hunger_slows_stamina_recovery() {
        let world = World::new();
        let mut hungry = Game::default();
        hungry.player.stamina = 50.;
        hungry.player.hunger = 10.;
        let mut fed = Game::default();
        fed.player.stamina = 50.;
        fed.player.hunger = 80.;
        for _ in 0..30 {
            hungry.update(1. / 60., Control::default(), &world);
            fed.update(1. / 60., Control::default(), &world);
        }
        assert!(hungry.player.stamina < fed.player.stamina);
    }
    #[test]
    fn boss_windup_survives_bite_but_roar_interrupts_it() {
        let mut g = Game::default();
        g.chapter = BOSS_CHAPTER;
        g.player.pos = V2::new(0., -40.);
        g.animals = vec![Animal::new(1, Species::Rival, V2::new(0., -36.), 3.14)];
        g.animals[0].windup = 0.8;
        g.bite_contact(&World::new());
        assert_eq!(g.animals[0].windup, 0.8);
        assert_eq!(g.animals[0].stun, 0.);
        assert!(g.animals[0].health < Species::Rival.health());
        g.roar();
        assert_eq!(g.animals[0].windup, 0.);
        assert!(g.animals[0].cooldown >= 2.);
    }
    #[test]
    fn immediate_dodge_protects_the_frame_the_button_is_pressed() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        g.player.pos = V2::new(0., -28.);
        g.animals = vec![Animal::new(0, Species::Hyena, V2::new(0., -25.), 3.14)];
        g.animals[0].windup = 0.01;
        g.update(
            1. / 60.,
            Control {
                jump: true,
                movement: V2::new(1., 0.),
                ..Default::default()
            },
            &world,
        );
        assert_eq!(g.player.health, 100.);
        assert!(g.player.evade > 0. && g.player.jump < 0.7);
        assert!(g.player.pos.x > 4.5 / 60.);
    }

    #[test]
    fn a_rock_blocks_melee_for_both_sides() {
        let rock = Solid {
            pos: V2::new(0., -22.),
            radius: 0.25,
            top: 1.8,
        };
        let world = World::with_solids(vec![rock]);
        let mut g = Game::new(1);
        g.player.pos = rock.pos + V2::new(-2.19, 0.);
        g.player.yaw = std::f32::consts::FRAC_PI_2;
        g.animals = vec![Animal::new(
            50,
            Species::Hyena,
            rock.pos + V2::new(1.83, 0.),
            -std::f32::consts::FRAC_PI_2,
        )];
        g.animals[0].windup = 0.01;
        let mut open = g.clone();
        open.player.pos.z += 1.2;
        let mut attack = g.clone();
        attack.update(
            1. / 60.,
            Control {
                attack: true,
                ..Default::default()
            },
            &world,
        );
        attack.bite_contact(&world);
        assert_eq!(attack.target, None);
        assert_eq!(attack.animals[0].health, Species::Hyena.health());
        assert_eq!(attack.player.health, 100.);
        // A clear swing from the flank reaches the same target.
        open.bite_contact(&world);
        assert!(open.animals[0].health < Species::Hyena.health());
        // The hostile strike also lands when both fighters are clear of cover.
        g.player.pos.z += 1.;
        g.animals[0].pos.z += 1.;
        g.update(1. / 60., Control::default(), &world);
        assert!(g.player.health < 100.);
    }
    #[test]
    fn objective_tracks_required_food_and_hides_after_the_story() {
        let mut g = Game::default();
        g.chapter = 1;
        g.animals[0].health = 0.;
        g.animals[0].food = 3;
        g.animals[0].corpse = 20.;
        assert_eq!(g.objective_pos(), g.animals[0].pos);
        g.pride.stores = 2;
        assert!(g.objective().is_none());
        g.chapter = 4;
        assert_eq!(g.objective_pos(), CAMP);
        g.chapter = CHAPTERS.len();
        assert!(g.objective().is_none());
    }
    #[test]
    fn animal_bodies_separate_from_player_and_each_other() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        g.player.pos = V2::new(0., -25.);
        g.animals = vec![
            Animal::new(0, Species::Hyena, g.player.pos, 0.),
            Animal::new(1, Species::Buffalo, g.player.pos + V2::new(0.3, 0.2), 1.57),
        ];
        for _ in 0..10 {
            g.separate_bodies(&world);
        }
        for a in &g.animals {
            assert!(
                body_contact(
                    (a.pos, a.yaw, a.species.body()),
                    (g.player.pos, g.player.yaw, Body::LION)
                )
                .1 < 0.01
            );
        }
        let a = &g.animals[0];
        let b = &g.animals[1];
        assert!(
            body_contact(
                (a.pos, a.yaw, a.species.body()),
                (b.pos, b.yaw, b.species.body())
            )
            .1 < 0.01
        );
    }
    #[test]
    fn crowding_at_a_locked_ridge_separates_without_crossing_it() {
        let world = World::with_solids(vec![]);
        let access = Access::for_chapter(0);
        for (player, prey) in [
            (
                V2::new(access.east_at(0.) - 1.1, 0.),
                V2::new(access.east_at(0.) - 0.52, 0.),
            ),
            (
                V2::new(0., access.north_at(0.) + 2.8),
                V2::new(0.15, access.north_at(0.15) + 1.45),
            ),
        ] {
            let mut g = Game::default();
            g.player.pos = access.constrain_body(player, g.player.yaw, Body::LION);
            g.animals = vec![Animal::new(0, Species::Zebra, prey, 0.)];
            g.animals[0].pos = access.constrain_body(prey, 0., Species::Zebra.body());
            g.animals[0].home = g.animals[0].pos;
            let overlap = |g: &Game| {
                let a = &g.animals[0];
                body_contact(
                    (a.pos, a.yaw, a.species.body()),
                    (g.player.pos, g.player.yaw, Body::LION),
                )
                .1
            };
            assert!(overlap(&g) > 0.2);
            g.separate_bodies(&world);
            let a = &g.animals[0];
            let access = g.access();
            for (pos, yaw, body) in [
                (a.pos, a.yaw, a.species.body()),
                (g.player.pos, g.player.yaw, Body::LION),
            ] {
                assert!(
                    access.body_clear(pos, yaw, body),
                    "body crossed the locked ridge at {pos:?}"
                );
            }
            assert!(overlap(&g) < 0.01);
        }
    }

    #[test]
    fn sena_and_player_stay_inside_when_squeezed_at_the_locked_ridge() {
        let world = World::with_solids(vec![]);
        let mut g = Game::default();
        g.chapter = 5;
        g.pride.recruited = true;
        let access = g.access();
        g.player.pos = V2::new(access.east_at(0.) - 1.25, 0.);
        g.pride.pos = V2::new(access.east_at(0.) - 0.68 * 0.86, 0.);
        g.pride.yaw = 0.;
        g.animals.clear();
        for _ in 0..10 {
            g.separate_bodies(&world);
        }
        let companion = Body::LION.scaled(0.86);
        assert!(access.body_clear(g.pride.pos, g.pride.yaw, companion));
        assert!(access.body_clear(g.player.pos, g.player.yaw, Body::LION));
        assert!(
            body_contact(
                (g.pride.pos, g.pride.yaw, companion),
                (g.player.pos, g.player.yaw, Body::LION)
            )
            .1 < 0.01
        );
    }

    #[test]
    fn cooperative_hunt_records_senas_participation() {
        let mut g = Game::default();
        let world = World::with_solids(vec![]);
        g.player.pos = V2::new(0., -20.);
        g.pride.pos = V2::new(0., -15.);
        g.pride.recruited = true;
        g.pride.command = Duty::Hunt;
        g.animals = vec![Animal::new(0, Species::Gazelle, V2::new(0., -14.), 0.)];
        g.animals[0].alert = 3.;
        g.update_pride(1. / 60., &world);
        assert!(!g.animals[0].sena_hit);
        assert!(g.work_paused());
        g.collect_food(1);
        g.update_pride(1. / 60., &world);
        assert!(g.animals[0].sena_hit);
        g.hurt_animal(0, 100.);
        assert_eq!(g.stats.cooperative_hunts, 1);
    }

    #[test]
    fn every_recruited_hunter_can_assist_and_keeps_state_on_reload() {
        let world = World::with_solids(vec![]);
        for member in 1..4 {
            let mut g = Game::default();
            g.chapter = OPEN_NORTH;
            g.pride.stores = 12;
            g.player.pos = V2::new(0., -40.);
            assert!(g.assign_duty(member, Duty::Hunt));
            let c = &mut g.pride.companions[member - 1];
            c.pos = V2::new(0., -35.);
            g.animals = vec![Animal::new(0, Species::Gazelle, V2::new(0., -34.), 0.)];
            g.animals[0].alert = 3.;
            g.update_pride(1. / 60., &world);
            assert!(g.animals[0].sena_hit, "member {member}");
            assert!(g.pride.companions[member - 1].cooldown > 0.);
            g.hurt_animal(0, 100.);
            assert_eq!(g.stats.cooperative_hunts, 1);
            let data = crate::save::SaveData {
                game: Some(g.clone()),
                ..Default::default()
            };
            let loaded = crate::save::SaveData::decode(&serde_json::to_vec(&data).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert_eq!(loaded.duty(member), Duty::Hunt);
            assert_eq!(
                loaded.pride.companions[member - 1].pos,
                g.pride.companions[member - 1].pos
            );
            let mut old = serde_json::to_value(data).unwrap();
            old["game"]["pride"]
                .as_object_mut()
                .unwrap()
                .remove("companions");
            let loaded = crate::save::SaveData::decode(&serde_json::to_vec(&old).unwrap())
                .unwrap()
                .game
                .unwrap();
            assert_eq!(loaded.pride.companions[member - 1].health, 120.);
        }
    }

    #[test]
    fn hunting_excludes_absent_busy_starving_and_injured_companions() {
        let world = World::with_solids(vec![]);
        for (chapter, stores, health) in
            [(0, 12, 120.), (11, 12, 120.), (18, 0, 120.), (18, 12, 10.)]
        {
            let mut g = Game::default();
            g.chapter = chapter;
            g.pride.stores = stores;
            g.player.pos = V2::new(0., -40.);
            g.pride.home_duties[0] = Duty::Hunt;
            g.pride.companions[0].pos = V2::new(0., -35.);
            g.pride.companions[0].health = health;
            g.animals = vec![Animal::new(0, Species::Gazelle, V2::new(0., -34.), 0.)];
            g.animals[0].alert = 3.;
            g.update_pride(1. / 60., &world);
            assert!(
                !g.animals[0].sena_hit,
                "chapter {chapter}, stores {stores}, health {health}"
            );
        }
    }

    #[test]
    fn new_companions_respect_locked_ridges_when_bodies_push_them() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = OPEN_SLOPE;
        g.pride.stores = 12;
        g.assign_duty(1, Duty::Hunt);
        g.player.pos = V2::new(0., SOUTH_SLOPE + 2.);
        g.pride.companions[0].pos = g.player.pos;
        for _ in 0..90 {
            g.update(
                1. / 60.,
                Control {
                    movement: V2::new(0., -1.),
                    ..Default::default()
                },
                &world,
            );
            let c = &g.pride.companions[0];
            assert!(g.access().contains(c.pos));
            assert!(world.body_clear(c.pos, c.yaw, Body::LION.scaled(Companion::scale(1))));
        }
    }

    #[test]
    fn first_ambush_works_without_food_and_requires_the_players_bite() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = 3;
        g.pride.recruited = true;
        g.player.pos = AMBUSH_APPROACH;
        g.animals.clear();
        for _ in 0..360 {
            g.update(1. / 60., Control::default(), &world);
        }
        let (_, zebra) = g.ambush_zebra().unwrap();
        assert_eq!(zebra.health, Species::Zebra.health());
        assert!(
            g.pride.pos.dist(AMBUSH_FLANK) <= 1.5,
            "Sena stopped at {:?}",
            g.pride.pos
        );

        // Spook the zebra into Sena's lane without attacking it.
        g.player.pos = AMBUSH_ZEBRA + V2::new(2., -6.);
        for _ in 0..360 {
            g.update(1. / 60., Control::default(), &world);
            if g.ambush_zebra().is_some_and(|(_, zebra)| zebra.sena_hit) {
                break;
            }
        }
        let (_, zebra) = g.ambush_zebra().unwrap();
        assert!(zebra.sena_hit && zebra.alive());
        assert_eq!(g.pride.stores, 0);
        assert_eq!(g.stats.cooperative_hunts, 0);
        // Walking and pouncing must still work once Sena has intercepted it,
        // even without the stamina to sprint.
        g.player.stamina = 0.;
        for _ in 0..720 {
            let Some((_, zebra)) = g.ambush_zebra() else {
                break;
            };
            let delta = zebra.pos - g.player.pos;
            g.update(
                1. / 60.,
                Control {
                    movement: delta.unit(),
                    attack: delta.len() < 3.5,
                    ..Control::default()
                },
                &world,
            );
        }
        assert_eq!(
            g.chapter,
            4,
            "player at {:?}, zebra at {:?}, nearest obstacle {:?}, Sena at {:?}",
            g.player.pos,
            g.ambush_zebra().map(|(_, zebra)| (zebra.pos, zebra.health)),
            world.nearest_gap(g.player.pos),
            g.pride.pos
        );
        assert_eq!(g.stats.cooperative_hunts, 1);
    }

    #[test]
    fn first_ambush_can_be_retried_when_the_zebra_is_killed_solo() {
        let world = World::new();
        let mut g = Game::default();
        g.chapter = 3;
        g.pride.recruited = true;
        g.player.pos = AMBUSH_APPROACH;
        g.sync_story();
        let (i, _) = g.ambush_zebra().unwrap();
        g.hurt_animal(i, Species::Zebra.health());
        for _ in 0..780 {
            g.update(1. / 60., Control::default(), &world);
        }
        let (_, zebra) = g.ambush_zebra().unwrap();
        assert!(zebra.alive() && !zebra.sena_hit);
        assert_eq!(zebra.pos, AMBUSH_ZEBRA);
        assert_eq!(g.chapter, 3);
        assert_eq!(g.stats.cooperative_hunts, 0);
    }
}
