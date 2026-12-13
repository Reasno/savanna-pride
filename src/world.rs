use crate::{
    campaign::{CAMP_APPROACH, CUB_PATH, EAST_BANK_TRAIL, FORD_PATH, HERD_START},
    content::*,
    math::*,
};

const RIDGE_BOULDERS: [u8; 5] = [0, 1, 4, 6, 7];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PropKind {
    Acacia,
    Bush,
    Rock,
    PaintedRock,
    Grass,
    Flower,
    Bone,
}
#[derive(Clone, Copy)]
pub struct Prop {
    pub pos: V2,
    pub scale: f32,
    pub yaw: f32,
    pub kind: PropKind,
    pub tint: f32,
}

/// Faces of the perimeter rocks and limits of the playable area.
pub const PLAY_X: f32 = 85.5;
pub const PLAY_Z_NEG: f32 = -80.5;
pub const PLAY_Z_POS: f32 = 74.5;
pub const PERIMETER: [V2; 4] = [
    V2::new(-PLAY_X, PLAY_Z_NEG),
    V2::new(PLAY_X, PLAY_Z_NEG),
    V2::new(PLAY_X, PLAY_Z_POS),
    V2::new(-PLAY_X, PLAY_Z_POS),
];
/// Largest movement radius used by any agent; keeps bodies inside the wall.
pub const AGENT_RADIUS: f32 = 0.5;
pub const HORIZON_RADII: V2 = V2::new(14., 13.);
pub const HORIZON_SETBACK: f32 = 16.;

/// The skyline sits beyond an expanded rectangle. Its entire footprint
/// remains beyond the perimeter regardless of which corner it faces.
pub fn horizon_center(heading: V2, setback: f32) -> V2 {
    let north_south = if heading.z < 0. {
        -PLAY_Z_NEG
    } else {
        PLAY_Z_POS
    };
    let x = (PLAY_X + HORIZON_RADII.x + setback) / heading.x.abs();
    let z = (north_south + HORIZON_RADII.z + setback) / heading.z.abs();
    heading * x.min(z)
}

// Footprints cover the matching meshes in scene::draw_prop, including the
// second rock blob that reaches 1.2 times the prop scale.
const ROCK_RADIUS: f32 = 1.25;
const ROCK_TOP: f32 = 1.45;
const ACACIA_RADIUS: f32 = 0.38;
const ACACIA_TOP: f32 = 2.7;

pub const ACACIA_BRANCHES: [[f32; 3]; 4] = [
    [-1.5, 3.6, 0.],
    [1.6, 3.75, 0.3],
    [0., 4.15, -1.3],
    [0.2, 3.65, 1.3],
];

/// The two canopy lobes at the end of a branch, in tree-local space.
pub fn acacia_leaves([x, y, z]: [f32; 3]) -> [([f32; 3], [f32; 3]); 2] {
    [
        ([x, y + 0.13, z], [1.95, 0.57, 1.62]),
        ([x - 0.3, y + 0.42, z - 0.2], [1.42, 0.38, 1.23]),
    ]
}

/// A static obstacle. `radius` blocks movement; `top` is the obstacle height
/// above local terrain for the camera orbit.
#[derive(Clone, Copy, Debug)]
pub struct Solid {
    pub pos: V2,
    pub radius: f32,
    pub top: f32,
}

/// One boulder of the perimeter ridge. Front rows seal the playable edge,
/// tall back rows merge into the horizon mountains.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallBoulder {
    pub pos: V2,
    pub scale: f32,
    pub yaw: f32,
    pub tall: bool,
}

#[derive(Clone, Copy)]
pub struct Landscape {
    pub ridge: f32,
    pub shore: f32,
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

pub fn landscape(p: V2) -> Landscape {
    let foothill = -35. + (p.x * 0.115).sin() * 3.5 + (p.x * 0.047).sin() * 4.;
    let from_water = p - WATER;
    let water_distance = V2::new(from_water.x, from_water.z * 0.83).len();
    Landscape {
        ridge: ease((foothill + 13. - p.z) / 29.),
        shore: ease((31. - water_distance) / 20.),
    }
}

fn distance_to_segment(p: V2, a: V2, b: V2) -> f32 {
    let delta = b - a;
    let t = ((p - a).dot(delta) / delta.dot(delta)).clamp(0., 1.);
    p.dist(a + delta * t)
}

pub fn east_bank_trail_gap(p: V2) -> f32 {
    distance_to_segment(p, EAST_BANK_TRAIL[0], EAST_BANK_TRAIL[1]).min(distance_to_segment(
        p,
        EAST_BANK_TRAIL[1],
        EAST_BANK_TRAIL[2],
    ))
}

fn terrain_sample(p: V2) -> f32 {
    let hills =
        (p.x * 0.055).sin() * (p.z * 0.048).cos() * 1.6 + (p.x * 0.12 + p.z * 0.037).sin() * 0.35;
    let ridge = ease((-p.z - 24. + (p.x * 0.06).sin() * 4.) / 48.) * 3.4;
    let lake = (1. - p.dist(WATER) / 14.).clamp(0., 1.);
    (hills + ridge) * (1. - lake * 0.92) - lake * 1.4
}

const GRID_ORIGIN: f32 = -128.;
const GRID_SIZE: usize = 129;
static TERRAIN_GRID: std::sync::OnceLock<[[f32; GRID_SIZE]; GRID_SIZE]> =
    std::sync::OnceLock::new();

/// Height of the rendered two-meter terrain triangles, including their diagonal.
pub fn height(p: V2) -> f32 {
    let origin = V2::new((p.x / 2.).floor() * 2., (p.z / 2.).floor() * 2.);
    let x = (p.x - origin.x) / 2.;
    let z = (p.z - origin.z) / 2.;
    let gx = (origin.x - GRID_ORIGIN) * 0.5;
    let gz = (origin.z - GRID_ORIGIN) * 0.5;
    let limit = (GRID_SIZE - 1) as f32;
    let [a, b, c] = if (0.0..limit).contains(&gx) && (0.0..limit).contains(&gz) {
        // The mesh, moving bodies and camera sample the same fixed terrain.
        let grid = TERRAIN_GRID.get_or_init(|| {
            std::array::from_fn(|iz| {
                std::array::from_fn(|ix| {
                    terrain_sample(V2::new(
                        GRID_ORIGIN + ix as f32 * 2.,
                        GRID_ORIGIN + iz as f32 * 2.,
                    ))
                })
            })
        });
        let gx = gx as usize;
        let gz = gz as usize;
        [
            grid[gz][gx],
            if z >= x {
                grid[gz + 1][gx]
            } else {
                grid[gz][gx + 1]
            },
            grid[gz + 1][gx + 1],
        ]
    } else {
        [
            terrain_sample(origin),
            terrain_sample(
                origin
                    + if z >= x {
                        V2::new(0., 2.)
                    } else {
                        V2::new(2., 0.)
                    },
            ),
            terrain_sample(origin + V2::new(2., 2.)),
        ]
    };
    let (major, minor) = if z >= x { (z, x) } else { (x, z) };
    a * (1. - major) + b * (major - minor) + c * minor
}

/// Horizontal capsule covering the visible body, muzzle and tail.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub back: f32,
    pub front: f32,
    pub radius: f32,
}
impl Body {
    pub const LION: Self = Self {
        back: 1.95,
        front: 1.23,
        radius: 0.68,
    };
    pub fn scaled(self, scale: f32) -> Self {
        Self {
            back: self.back * scale,
            front: self.front * scale,
            radius: self.radius * scale,
        }
    }
    pub fn closest(self, pos: V2, yaw: f32, point: V2) -> V2 {
        self.closest_along(pos, V2::from_angle(yaw), point)
    }
    fn closest_along(self, pos: V2, forward: V2, point: V2) -> V2 {
        pos + forward * (point - pos).dot(forward).clamp(-self.back, self.front)
    }
    pub fn extents(self, yaw: f32) -> (V2, V2) {
        self.extents_along(V2::from_angle(yaw))
    }
    fn extents_along(self, forward: V2) -> (V2, V2) {
        let a = forward * -self.back;
        let b = forward * self.front;
        (
            V2::new(a.x.min(b.x) - self.radius, a.z.min(b.z) - self.radius),
            V2::new(a.x.max(b.x) + self.radius, a.z.max(b.z) + self.radius),
        )
    }
}

/// Closest points on two body axes, used to separate animals without center overlap.
pub fn body_contact(a: (V2, f32, Body), b: (V2, f32, Body)) -> (V2, f32) {
    let between = a.0 - b.0;
    let reach = a.2.radius + b.2.radius + a.2.back.max(a.2.front) + b.2.back.max(b.2.front);
    if between.dot(between) >= reach * reach {
        return (V2::default(), 0.);
    }
    let fa = V2::from_angle(a.1);
    let fb = V2::from_angle(b.1);
    let mut best = (V2::new(1., 0.), f32::MAX);
    for (first, first_forward, second, second_forward, sign) in
        [(a, fa, b, fb, 1.), (b, fb, a, fa, -1.)]
    {
        for end in [-first.2.back, first.2.front] {
            let point = first.0 + first_forward * end;
            let delta = point - second.2.closest_along(second.0, second_forward, point);
            let distance_squared = delta.dot(delta);
            if distance_squared < best.1 {
                best = (delta * sign, distance_squared);
            }
        }
    }
    let cross = |u: V2, v: V2| u.x * v.z - u.z * v.x;
    let denom = cross(fa, fb);
    if denom.abs() > 0.0001 {
        let delta = b.0 - a.0;
        let ta = cross(delta, fb) / denom;
        let tb = cross(delta, fa) / denom;
        if (-a.2.back..=a.2.front).contains(&ta) && (-b.2.back..=b.2.front).contains(&tb) {
            best = (a.0 - b.0, 0.);
        }
    }
    let direction = if best.0.len() < 0.001 {
        V2::new(fa.z, -fa.x)
    } else {
        best.0.unit()
    };
    (direction, (a.2.radius + b.2.radius - best.1.sqrt()).max(0.))
}
pub fn water_depth(p: V2) -> f32 {
    (10. - p.dist(WATER)).max(0.) / 10.
}

/// Den colliders match the boulder extents in scene::den.
fn den_solids() -> Vec<Solid> {
    vec![
        Solid {
            pos: CAMP + V2::new(-3.1, 1.7),
            radius: 2.3,
            top: 3.75,
        },
        Solid {
            pos: CAMP + V2::new(3.1, 1.7),
            radius: 2.35,
            top: 3.3,
        },
        Solid {
            pos: CAMP + V2::new(0., 3.5),
            radius: 2.6,
            top: 3.0,
        },
    ]
}

/// Deterministic perimeter ridge. Front-row boulders form a continuous face
/// on the playable edge; the back row rises behind them toward the horizon.
fn perimeter_wall(rng: &mut Rng) -> Vec<WallBoulder> {
    let front_offset = 4.2;
    let back_offset = 8.6;
    let step = 5.2;
    let mut wall = Vec::new();
    let push = |wall: &mut Vec<WallBoulder>, pos: V2, tall: bool, rng: &mut Rng| {
        let scale = if tall {
            rng.range(1.25, 1.55)
        } else {
            rng.range(0.95, 1.12)
        };
        wall.push(WallBoulder {
            pos,
            scale,
            yaw: rng.range(0., std::f32::consts::TAU),
            tall,
        });
    };
    // (fixed front-row coordinate, tangent low, tangent high, axis)
    for (fixed, low, high, horizontal) in [
        (PLAY_X + front_offset, PLAY_Z_NEG, PLAY_Z_POS, true),
        (-PLAY_X - front_offset, PLAY_Z_NEG, PLAY_Z_POS, true),
        (PLAY_Z_POS + front_offset, -PLAY_X, PLAY_X, false),
        (PLAY_Z_NEG - front_offset, -PLAY_X, PLAY_X, false),
    ] {
        let mut t = low;
        while t <= high + step * 0.5 {
            let tangent = (t + rng.range(-0.5, 0.5)).clamp(low - 1., high + 1.);
            let front = if horizontal {
                V2::new(fixed, tangent)
            } else {
                V2::new(tangent, fixed)
            };
            push(&mut wall, front, false, rng);
            let back_fixed = if fixed >= 0. {
                fixed + back_offset - front_offset
            } else {
                fixed - back_offset + front_offset
            };
            let back_tangent = (t + step * 0.5).clamp(low, high);
            let back = if horizontal {
                V2::new(back_fixed, back_tangent)
            } else {
                V2::new(back_tangent, back_fixed)
            };
            push(&mut wall, back, true, rng);
            t += step;
        }
    }
    // Corner clusters seal the diagonal seams between adjacent sides.
    for sx in [-1., 1.] {
        for sz in [-1., 1.] {
            let z = if sz > 0. { PLAY_Z_POS } else { PLAY_Z_NEG };
            let corner = V2::new(sx * (PLAY_X + front_offset), z + sz * front_offset);
            push(&mut wall, corner, false, rng);
            push(
                &mut wall,
                V2::new(sx * (PLAY_X + back_offset), z + sz * back_offset),
                true,
                rng,
            );
        }
    }
    wall
}

// Index the actual camera footprints, so a point sample only checks its cell.
const CAMERA_CELL: f32 = 8.;
const CAMERA_SIDE: usize = 24;

#[derive(Clone, Copy)]
struct CameraSolid {
    pos: V2,
    shape: CameraShape,
}

#[derive(Clone, Copy)]
enum CameraShape {
    Column {
        radius_sq: f32,
        ceiling: f32,
    },
    Leaves {
        y: f32,
        inverse_radii: [f32; 3],
        heading: V2,
    },
}

struct CameraObstacles {
    cells: Vec<Vec<CameraSolid>>,
}

impl CameraObstacles {
    fn new(solids: &[Solid], props: &[Prop]) -> Self {
        let mut index = Self {
            cells: vec![Vec::new(); CAMERA_SIDE * CAMERA_SIDE],
        };
        for solid in solids {
            index.insert(solid.pos, solid.radius + 0.3, height(solid.pos) + solid.top);
        }
        // The den lintel blocks the camera above the walkable entrance.
        index.insert(CAMP + V2::new(0., 3.5), 4.3, height(CAMP) + 4.6);
        for tree in props.iter().filter(|p| p.kind == PropKind::Acacia) {
            let heading = V2::from_angle(tree.yaw);
            let base = height(tree.pos);
            for (offset, radii) in ACACIA_BRANCHES.into_iter().flat_map(acacia_leaves) {
                let pos = tree.pos
                    + V2::new(
                        offset[0] * heading.z + offset[2] * heading.x,
                        offset[2] * heading.z - offset[0] * heading.x,
                    ) * tree.scale;
                let radii = radii.map(|r| r * tree.scale + 0.28);
                index.insert_shape(
                    pos,
                    radii[0].max(radii[2]),
                    CameraShape::Leaves {
                        y: base + offset[1] * tree.scale,
                        inverse_radii: radii.map(f32::recip),
                        heading,
                    },
                );
            }
        }
        index
    }

    fn cell(value: f32) -> usize {
        (value / CAMERA_CELL + (CAMERA_SIDE / 2) as f32)
            .floor()
            .clamp(0., (CAMERA_SIDE - 1) as f32) as usize
    }

    fn insert(&mut self, pos: V2, radius: f32, ceiling: f32) {
        self.insert_shape(
            pos,
            radius,
            CameraShape::Column {
                radius_sq: radius * radius,
                ceiling,
            },
        );
    }
    fn insert_shape(&mut self, pos: V2, radius: f32, shape: CameraShape) {
        let solid = CameraSolid { pos, shape };
        let xs = Self::cell(pos.x - radius)..=Self::cell(pos.x + radius);
        let zs = Self::cell(pos.z - radius)..=Self::cell(pos.z + radius);
        for z in zs {
            for x in xs.clone() {
                self.cells[z * CAMERA_SIDE + x].push(solid);
            }
        }
    }

    fn blocks(&self, pos: V2, y: f32) -> bool {
        self.cells[Self::cell(pos.z) * CAMERA_SIDE + Self::cell(pos.x)]
            .iter()
            .any(|solid| {
                let delta = pos - solid.pos;
                match solid.shape {
                    CameraShape::Column { radius_sq, ceiling } => {
                        y < ceiling && delta.dot(delta) < radius_sq
                    }
                    CameraShape::Leaves {
                        y: base,
                        inverse_radii,
                        heading,
                    } => {
                        let dy = (y - base) * inverse_radii[1];
                        if dy.abs() >= 1. {
                            return false;
                        }
                        let dx = (delta.x * heading.z - delta.z * heading.x) * inverse_radii[0];
                        let dz = delta.dot(heading) * inverse_radii[2];
                        dx * dx + dy * dy + dz * dz < 1.
                    }
                }
            })
    }
}

pub struct World {
    pub props: Vec<Prop>,
    solids: Vec<Solid>,
    pub wall: Vec<WallBoulder>,
    camera_obstacles: CameraObstacles,
}

impl Default for World {
    fn default() -> Self {
        Self::new()
    }
}
impl World {
    pub fn new() -> Self {
        let mut rng = Rng(6721428);
        let mut props = Vec::new();
        for i in 0..1450 {
            let pos = V2::new(
                rng.range(-(PLAY_X - 2.), PLAY_X - 2.),
                rng.range(PLAY_Z_NEG + 2., PLAY_Z_POS - 2.),
            );
            if pos.dist(CAMP) < 9.
                || pos.dist(WATER) < 15.
                || pos.dist(LOOKOUT) < 5.
                || pos.dist(CUB) < 4.
                || STONES.iter().any(|p| p.dist(pos) < 5.)
                || pos.dist(BOSS) < 7.
            {
                continue;
            }
            let kind = if i < 75 {
                PropKind::Acacia
            } else if i < 125 {
                PropKind::Rock
            } else if i < 220 {
                PropKind::Bush
            } else if i < 1280 {
                PropKind::Grass
            } else {
                PropKind::Flower
            };
            props.push(Prop {
                pos,
                scale: rng.range(0.7, 1.5),
                yaw: rng.range(0., 6.28),
                kind,
                tint: rng.float(),
            });
        }
        let trails = [
            (V2::new(0., -8.), PAINTED_STONES),
            (PAINTED_STONES, SPRING_BANK),
            (NARA, NACRE_FORD),
            (NACRE_FORD, FORD_PATH),
            (FORD_PATH, CAMP_APPROACH),
            (DISCOVERIES[5].0, CUB_PATH[0]),
            (CUB_PATH[0], CUB_PATH[1]),
            (CUB_PATH[1], CUB_PATH[2]),
            (HERD_START - (HERD_BEND - HERD_START).unit() * 7., HERD_BEND),
            (NORTH_TRAIL_START, HERD_TRACKS[0]),
            (HERD_TRACKS[0], HERD_TRACKS[1]),
            (HERD_TRACKS[1], RIDGE_RENDEZVOUS),
            (RIDGE_RENDEZVOUS, BOSS),
            (RIDGE_RENDEZVOUS, BOSS + V2::new(5., 4.)),
            (BOSS, DISCOVERIES[5].0),
        ];
        props.retain(|p| {
            let gap = east_bank_trail_gap(p.pos);
            if p.kind == PropKind::Grass && gap < 1.55 && p.tint < 0.8 {
                return false;
            }
            if p.kind != PropKind::Rock && p.kind != PropKind::Acacia {
                return true;
            }
            let margin = 3.4 + p.scale;
            gap > margin
                && p.pos.dist(BOSS) > 16.
                && trails
                    .iter()
                    .all(|&(a, b)| distance_to_segment(p.pos, a, b) > margin)
        });
        props.push(Prop {
            pos: LOOKOUT + V2::new(-2., -1.),
            scale: 2.,
            yaw: 0.,
            kind: PropKind::Acacia,
            tint: 0.5,
        });
        for (offset, scale, yaw, tint) in [
            (V2::new(3.4, -0.65), 1.9, -0.35, 0.31),
            (V2::new(5.7, 1.1), 1.02, 0.3, 0.62),
            (V2::new(6.8, -2.3), 0.83, 0.64, 0.78),
        ] {
            props.push(Prop {
                pos: PAINTED_STONES + offset,
                scale,
                yaw,
                tint,
                kind: PropKind::PaintedRock,
            });
        }
        // The north wall and southwest approach leave room for a full
        // sidestep and a turn around the cover rocks.
        for i in RIDGE_BOULDERS {
            props.push(Prop {
                pos: BOSS + V2::from_angle(i as f32 * 1.1) * 10.,
                scale: 2.1,
                yaw: i as f32 * 0.6,
                kind: PropKind::Rock,
                tint: 0.3,
            });
        }
        for i in 0..5 {
            props.push(Prop {
                pos: DISCOVERIES[2].0 + V2::new(i as f32 * 1.2 - 2., 0.),
                scale: 1.,
                yaw: 0.3,
                kind: PropKind::Bone,
                tint: 0.5,
            });
        }
        let mut solids = den_solids();
        solids.extend(STONES.iter().map(|&pos| Solid {
            pos,
            radius: 1.75,
            top: 3.3,
        }));
        for prop in &props {
            match prop.kind {
                PropKind::Rock | PropKind::PaintedRock => solids.push(Solid {
                    pos: prop.pos,
                    radius: ROCK_RADIUS * prop.scale,
                    top: ROCK_TOP * prop.scale,
                }),
                PropKind::Acacia => solids.push(Solid {
                    pos: prop.pos,
                    radius: ACACIA_RADIUS * prop.scale,
                    top: ACACIA_TOP * prop.scale,
                }),
                _ => {}
            }
        }
        Self::from_geometry(props, solids, perimeter_wall(&mut Rng(99177331)))
    }
    /// An isolated terrain fixture for simulation tests and benchmarks.
    pub fn with_solids(solids: Vec<Solid>) -> Self {
        Self::from_geometry(Vec::new(), solids, Vec::new())
    }
    fn from_geometry(props: Vec<Prop>, solids: Vec<Solid>, wall: Vec<WallBoulder>) -> Self {
        Self {
            camera_obstacles: CameraObstacles::new(&solids, &props),
            props,
            solids,
            wall,
        }
    }
    pub fn constrain(&self, p: V2, radius: f32) -> V2 {
        self.resolve_body(
            p,
            0.,
            Body {
                back: 0.,
                front: 0.,
                radius,
            },
        )
    }
    pub fn resolve_body(&self, p: V2, yaw: f32, body: Body) -> V2 {
        self.resolve_body_with_limits(p, yaw, body, PLAY_X, PLAY_Z_NEG)
    }
    pub(crate) fn resolve_body_with_limits(
        &self,
        mut p: V2,
        yaw: f32,
        body: Body,
        east: f32,
        north: f32,
    ) -> V2 {
        let forward = V2::from_angle(yaw);
        let (lo, hi) = body.extents_along(forward);
        let body_reach = body.radius + body.back.max(body.front) + 0.015;
        for _ in 0..12 {
            let before = p;
            for solid in &self.solids {
                let reach = solid.radius + body_reach;
                if (p.x - solid.pos.x).abs() > reach || (p.z - solid.pos.z).abs() > reach {
                    continue;
                }
                let diff = body.closest_along(p, forward, solid.pos) - solid.pos;
                let distance_squared = diff.dot(diff);
                let limit = solid.radius + body.radius + 0.015;
                if distance_squared < limit * limit {
                    let d = distance_squared.sqrt();
                    let dir = if d < 0.001 {
                        V2::new(forward.z, -forward.x)
                    } else {
                        diff * (1. / d)
                    };
                    p += dir * (limit - d);
                }
            }
            p.x = p.x.clamp(-PLAY_X - lo.x, east - hi.x);
            p.z = p.z.clamp(north - lo.z, PLAY_Z_POS - hi.z);
            if p.dist(before) < 0.0005 {
                break;
            }
        }
        p
    }
    pub fn body_clear(&self, p: V2, yaw: f32, body: Body) -> bool {
        let forward = V2::from_angle(yaw);
        let (lo, hi) = body.extents_along(forward);
        p.x + lo.x >= -PLAY_X - 0.001
            && p.x + hi.x <= PLAY_X + 0.001
            && p.z + lo.z >= PLAY_Z_NEG - 0.001
            && p.z + hi.z <= PLAY_Z_POS + 0.001
            && self.solids.iter().all(|s| {
                if s.pos.x < p.x + lo.x - s.radius
                    || s.pos.x > p.x + hi.x + s.radius
                    || s.pos.z < p.z + lo.z - s.radius
                    || s.pos.z > p.z + hi.z + s.radius
                {
                    return true;
                }
                let delta = body.closest_along(p, forward, s.pos) - s.pos;
                let radius = (s.radius + body.radius - 0.001).max(0.);
                delta.dot(delta) >= radius * radius
            })
    }
    pub fn melee_clear(&self, from: V2, to: V2) -> bool {
        self.path_obstructions(from, to, 0.).next().is_none()
    }

    fn path_obstructions(
        &self,
        from: V2,
        to: V2,
        clearance: f32,
    ) -> impl Iterator<Item = (&Solid, f32)> {
        let link = to - from;
        let length_squared = link.dot(link);
        let min_x = from.x.min(to.x);
        let max_x = from.x.max(to.x);
        let min_z = from.z.min(to.z);
        let max_z = from.z.max(to.z);
        self.solids.iter().filter_map(move |s| {
            let radius = s.radius + clearance;
            if length_squared < 0.0001
                || s.pos.x < min_x - radius
                || s.pos.x > max_x + radius
                || s.pos.z < min_z - radius
                || s.pos.z > max_z + radius
            {
                return None;
            }
            let offset = s.pos - from;
            let t = (offset.dot(link) / length_squared).clamp(0., 1.);
            let gap = offset - link * t;
            (gap.dot(gap) < radius * radius).then_some((s, t))
        })
    }

    /// Follow the obstacle's shoulder rather than pushing straight into it.
    /// The preferred side is the shorter arc toward the target. The caller
    /// can try the other shoulder when a wall or pursuit limit blocks it.
    pub(crate) fn detour_directions(&self, from: V2, to: V2, body: Body) -> Option<[V2; 2]> {
        let (obstacle, _) = self
            .path_obstructions(from, to, body.radius + 0.12)
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let radial = from - obstacle.pos;
        let outward = radial.unit();
        let tangent = V2::new(-outward.z, outward.x);
        let side = if tangent.dot(to - obstacle.pos) >= 0. {
            tangent
        } else {
            tangent * -1.
        };
        let radius = obstacle.radius + body.radius + body.front.max(body.back) + 0.25;
        let correction = outward * ((radius - radial.len()) * 0.8).clamp(-0.2, 1.);
        Some([(side + correction).unit(), (correction - side).unit()])
    }
    /// Substeps cover translation and rotation; an unsolved corner keeps the last safe pose.
    pub fn move_body(&self, from: V2, yaw: f32, to: V2, facing: f32, body: Body) -> (V2, f32) {
        let delta = to - from;
        let turn = angle_lerp(yaw, facing, 1.) - yaw;
        let steps = ((delta.len() / 0.18).max(turn.abs() / 0.08).ceil() as usize).clamp(1, 128);
        let mut p = self.resolve_body(from, yaw, body);
        let mut angle = yaw;
        for _ in 0..steps {
            let next_angle = angle + turn / steps as f32;
            let next = self.resolve_body(p + delta * (1. / steps as f32), next_angle, body);
            if self.body_clear(next, next_angle, body) {
                p = next;
                angle = next_angle;
            } else {
                break;
            }
        }
        (p, angle)
    }
    /// True when a camera-orbit sample is inside terrain or an obstacle.
    pub fn camera_blocked(&self, p: V2, y: f32) -> bool {
        if p.x.abs() > PLAY_X - 0.3 || p.z < PLAY_Z_NEG + 0.3 || p.z > PLAY_Z_POS - 0.3 {
            return true;
        }
        if y < height(p) + 0.35 {
            return true;
        }
        self.camera_obstacles.blocks(p, y)
    }
    /// Gap between an agent center and the nearest solid surface.
    pub fn nearest_gap(&self, p: V2) -> (V2, f32, f32) {
        self.solids
            .iter()
            .map(|s| (s.pos, s.radius, p.dist(s.pos) - s.radius))
            .min_by(|a, b| a.2.total_cmp(&b.2))
            .unwrap_or((p, 0., f32::MAX))
    }
    pub fn body_gap(&self, p: V2, yaw: f32, body: Body) -> f32 {
        self.solids
            .iter()
            .map(|s| body.closest(p, yaw, s.pos).dist(s.pos) - s.radius - body.radius)
            .fold(f32::MAX, f32::min)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn body_sweep_blocks_nose_rotation_and_fast_motion() {
        let world = World::with_solids(vec![Solid {
            pos: V2::default(),
            radius: 2.,
            top: 3.,
        }]);
        let body = Body::LION;
        let (p, yaw) = world.move_body(V2::new(0., -10.), 0., V2::new(0., 10.), 0., body);
        assert!(p.z < -3.8, "body nose must stop before the rock: {p:?}");
        assert!(world.body_clear(p, yaw, body));
        let (p, yaw) = world.move_body(p, yaw, p, std::f32::consts::PI, body);
        assert!(
            world.body_clear(p, yaw, body),
            "turning the tail cannot enter a rock"
        );
    }
    #[test]
    fn camera_obstacle_cells_keep_footprints_across_seams() {
        let world = World::new();
        for (center, radius, top) in world
            .solids
            .iter()
            .map(|s| (s.pos, s.radius + 0.3, height(s.pos) + s.top))
            .chain([(CAMP + V2::new(0., 3.5), 4.3, height(CAMP) + 4.6)])
        {
            for angle in (0..32).map(|i| i as f32 * std::f32::consts::TAU / 32.) {
                let p = center + V2::from_angle(angle) * (radius - 0.01);
                assert!(world.camera_obstacles.blocks(p, top - 0.01), "{p:?}");
            }
        }
        assert!(!world.camera_obstacles.blocks(CAMP, 100.));
    }
    #[test]
    fn dense_obstacles_and_corners_keep_the_whole_body_clear() {
        let world = World::new();
        let mut p = V2::new(0., -25.);
        let mut yaw = 0.;
        let mut rng = Rng(374);
        for _ in 0..8000 {
            let facing = rng.range(-3.14, 3.14);
            (p, yaw) = world.move_body(
                p,
                yaw,
                p + V2::from_angle(facing) * 0.39,
                facing,
                Body::LION,
            );
            assert!(
                world.body_clear(p, yaw, Body::LION),
                "collision at {p:?}, {yaw}"
            );
        }
        for corner in [V2::new(PLAY_X, PLAY_Z_NEG), V2::new(-PLAY_X, PLAY_Z_POS)] {
            for yaw in [0., 1., 2., 3., 4., 5.] {
                let p = world.resolve_body(corner, yaw, Body::LION);
                assert!(world.body_clear(p, yaw, Body::LION));
            }
        }
        for stone in STONES {
            let p = world.resolve_body(stone, 0., Body::LION);
            assert!(p.dist(stone) > 2.4);
            assert!(world.body_clear(p, 0., Body::LION));
        }
    }
    #[test]
    fn capsule_contact_detects_crossed_and_parallel_animals() {
        for yaw in [0., std::f32::consts::FRAC_PI_2, std::f32::consts::PI] {
            let a = (V2::default(), 0., Body::LION);
            let mut b = (V2::new(0.1, 0.2), yaw, Body::LION);
            for _ in 0..8 {
                let (dir, overlap) = body_contact(b, a);
                b.0 += dir * (overlap + 0.005);
            }
            assert!(body_contact(a, b).1 < 0.001);
        }
    }
    #[test]
    fn ridge_boulders_are_solid_and_the_arena_center_is_open() {
        let world = World::new();
        for i in RIDGE_BOULDERS {
            let center = BOSS + V2::from_angle(i as f32 * 1.1) * 10.;
            assert!(world.constrain(center, 0.55).dist(center) > 2.4);
        }
        assert!(world.constrain(BOSS, 0.55).dist(BOSS) < 0.001);
        let near_wall = BOSS + V2::new(8., -11.);
        let inner = BOSS + V2::new(1., -6.);
        assert!(world.melee_clear(near_wall, inner));
        let yaw = (inner - near_wall).angle();
        for i in 0..=12 {
            let p = near_wall + (inner - near_wall) * (i as f32 / 12.);
            assert!(world.body_clear(p, yaw, Body::LION));
        }
    }
    #[test]
    fn rock_colliders_cover_the_full_visual_footprint() {
        let world = World::new();
        for prop in world
            .props
            .iter()
            .filter(|p| matches!(p.kind, PropKind::Rock | PropKind::PaintedRock))
        {
            let solid = world
                .solids
                .iter()
                .find(|s| s.pos == prop.pos)
                .expect("every rock has a solid collider");
            // The second mesh blob reaches 1.2 times the prop scale.
            assert!(solid.radius >= 1.2 * prop.scale);
            assert!(solid.top >= 1.4 * prop.scale);
        }
    }
    #[test]
    fn den_colliders_match_the_shelter_mesh() {
        let world = World::new();
        let left = world
            .solids
            .iter()
            .find(|s| s.pos.dist(CAMP + V2::new(-3.1, 1.7)) < 0.01)
            .unwrap();
        assert!(left.radius >= 2.3 && left.top >= 3.7);
        let right = world
            .solids
            .iter()
            .find(|s| s.pos.dist(CAMP + V2::new(3.1, 1.7)) < 0.01)
            .unwrap();
        assert!(right.radius >= 2.35 && right.top >= 3.2);
    }
    #[test]
    fn playable_clamp_keeps_agents_inside_the_ridge() {
        let world = World::new();
        for p in [
            V2::new(200., 0.),
            V2::new(-200., 0.),
            V2::new(0., 200.),
            V2::new(0., -200.),
            V2::new(200., 200.),
        ] {
            let q = world.constrain(p, AGENT_RADIUS);
            assert!(q.x.abs() <= PLAY_X && q.z >= PLAY_Z_NEG && q.z <= PLAY_Z_POS);
        }
    }
    #[test]
    fn backing_rocks_do_not_protrude_past_the_perimeter_faces() {
        let world = World::new();
        // Front-row local mesh radius is 3.1 (see scene::boundary).
        const MESH_RADIUS: f32 = 3.1;
        let east_west_x = PLAY_X + 4.2;
        let north_z = PLAY_Z_POS + 4.2;
        let south_z = PLAY_Z_NEG - 4.2;
        for b in world.wall.iter().filter(|b| !b.tall) {
            let face = MESH_RADIUS * b.scale;
            if (b.pos.x.abs() - east_west_x).abs() < 0.6 {
                assert!(b.pos.x.abs() - face >= PLAY_X + AGENT_RADIUS + 0.05);
            }
            if (b.pos.z - north_z).abs() < 0.6 {
                assert!(b.pos.z - face >= PLAY_Z_POS + AGENT_RADIUS + 0.05);
            }
            if (b.pos.z - south_z).abs() < 0.6 {
                assert!(b.pos.z + face <= PLAY_Z_NEG - AGENT_RADIUS - 0.05);
            }
        }
    }
    #[test]
    fn decorative_hills_stay_beyond_all_four_sides() {
        for i in 0..360 {
            let heading = V2::from_angle(i as f32 * std::f32::consts::TAU / 360.);
            let p = horizon_center(heading, HORIZON_SETBACK);
            assert!(
                p.x.abs() - HORIZON_RADII.x > PLAY_X + 15.
                    || p.z - HORIZON_RADII.z > PLAY_Z_POS + 15.
                    || p.z + HORIZON_RADII.z < PLAY_Z_NEG - 15.,
                "horizon footprint approaches playfield: {p:?}"
            );
        }
    }
    #[test]
    fn foothill_and_shore_change_gradually_across_the_trails() {
        let at = |p: V2| {
            let mix = landscape(p);
            (mix.ridge, mix.shore, height(p))
        };
        assert!(at(CAMP).0 < 0.05 && at(CAMP).1 < 0.05);
        assert!(at(V2::new(0., -70.)).0 > 0.95 && at(WATER).1 > 0.95);
        for x in [-60., -30., 0., 30., 50., 70.] {
            for z in -69..25 {
                let (r, s, h) = at(V2::new(x, z as f32));
                let (next_r, next_s, next_h) = at(V2::new(x, z as f32 + 1.));
                assert!((r - next_r).abs() < 0.06 && (s - next_s).abs() < 0.075);
                assert!((h - next_h).abs() < 0.4, "abrupt ground near {x}, {z}");
            }
        }
    }
    #[test]
    fn props_and_landmarks_stay_inside_the_playable_area() {
        let world = World::new();
        for prop in &world.props {
            assert!(
                prop.pos.x.abs() < PLAY_X && prop.pos.z > PLAY_Z_NEG && prop.pos.z < PLAY_Z_POS
            );
        }
        for p in [CAMP, WATER, LOOKOUT, CUB, BOSS]
            .into_iter()
            .chain(STONES.iter().copied())
            .chain(DISCOVERIES.iter().map(|(p, _)| *p))
        {
            assert!(p.x.abs() < PLAY_X && p.z > PLAY_Z_NEG && p.z < PLAY_Z_POS);
        }
    }
}
