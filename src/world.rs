use crate::{
    campaign::{
        CAMP_APPROACH, CUB_PATH, EAST_BANK_TRAIL, EAST_WATER_TRAIL, FORD_PATH, HERD_START,
        SPRING_NORTH_APPROACH,
    },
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
const RANGE_SCALE: f32 = std::f32::consts::SQRT_2;
pub const PLAY_X: f32 = 85.5 * RANGE_SCALE;
pub const PLAY_Z_NEG: f32 = -80.5 * RANGE_SCALE;
pub const PLAY_Z_POS: f32 = 74.5 * RANGE_SCALE;
pub const TILE_RADIUS: i32 = 6;
const PERIMETER_POINTS: usize = 96;
const CORE_X: f32 = 54.;
const CORE_Z_NEG: f32 = -52.;
const CORE_Z_POS: f32 = 48.;

/// Continuous ridge curves through an asymmetric set of landscape anchors.
pub fn perimeter() -> &'static [V2; PERIMETER_POINTS] {
    static POINTS: std::sync::OnceLock<[V2; PERIMETER_POINTS]> = std::sync::OnceLock::new();
    POINTS.get_or_init(|| {
        let anchors = [
            V2::new(-84., -48.),
            V2::new(-74., -77.),
            V2::new(-44., -80.5),
            V2::new(-5., -80.5),
            V2::new(34., -80.3),
            V2::new(65., -63.),
            V2::new(83., -34.),
            V2::new(85., -1.),
            V2::new(82., 33.),
            V2::new(68., 60.),
            V2::new(39., 72.),
            V2::new(0., 74.),
            V2::new(-37., 69.),
            V2::new(-66., 53.),
            V2::new(-82., 25.),
            V2::new(-85., -10.),
        ];
        std::array::from_fn(|i| {
            let segment = i / 6;
            let t = (i % 6) as f32 / 6.;
            let t2 = t * t;
            let t3 = t2 * t;
            let [a, b, c, d] =
                std::array::from_fn(|j| anchors[(segment + j) % anchors.len()] * RANGE_SCALE);
            // A periodic cubic B-spline keeps position and curvature continuous.
            (a * (1. - t).powi(3)
                + b * (3. * t3 - 6. * t2 + 4.)
                + c * (-3. * t3 + 3. * t2 + 3. * t + 1.)
                + d * t3)
                * (1. / 6.)
        })
    })
}

fn perimeter_planes() -> &'static [(V2, f32); PERIMETER_POINTS] {
    static PLANES: std::sync::OnceLock<[(V2, f32); PERIMETER_POINTS]> = std::sync::OnceLock::new();
    PLANES.get_or_init(|| {
        std::array::from_fn(|i| {
            let a = perimeter()[i];
            let delta = perimeter()[(i + 1) % PERIMETER_POINTS] - a;
            let normal = V2::new(delta.z, -delta.x).unit();
            (normal, normal.dot(a))
        })
    })
}

fn perimeter_clear(p: V2, forward: V2, body: Body) -> bool {
    let (lo, hi) = body.extents_along(forward);
    if p.x + lo.x < -PLAY_X - 0.001
        || p.x + hi.x > PLAY_X + 0.001
        || p.z + lo.z < PLAY_Z_NEG - 0.001
        || p.z + hi.z > PLAY_Z_POS + 0.001
    {
        return false;
    }
    if p.x + lo.x >= -CORE_X
        && p.x + hi.x <= CORE_X
        && p.z + lo.z >= CORE_Z_NEG
        && p.z + hi.z <= CORE_Z_POS
    {
        return true;
    }
    perimeter_planes().iter().all(|&(n, limit)| {
        let along = forward.dot(n);
        p.dot(n) + (-body.back * along).max(body.front * along) + body.radius <= limit + 0.001
    })
}

/// Keep a spawn or saved body on the interior side of the visible ridge.
pub(crate) fn constrain_to_perimeter(mut p: V2, yaw: f32, body: Body) -> V2 {
    let forward = V2::from_angle(yaw);
    for _ in 0..12 {
        if perimeter_clear(p, forward, body) {
            break;
        }
        for &(normal, limit) in perimeter_planes() {
            let along = forward.dot(normal);
            let excess =
                p.dot(normal) + (-body.back * along).max(body.front * along) + body.radius - limit;
            if excess > 0. {
                p += normal * -excess;
            }
        }
    }
    p
}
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

pub(crate) fn distance_to_segment(p: V2, a: V2, b: V2) -> f32 {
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

pub const SPRING_WATER_LEVEL: f32 = 1.46;

/// Normalized distance through the spring's uneven, elongated shoreline.
pub fn spring_distance(p: V2) -> f32 {
    let d = p - SPRING;
    let x = (d.x + 0.65 * (d.z * 0.7).sin()) / 5.2;
    let z = (d.z + 0.35 * (d.x * 0.6).sin()) / 3.65;
    V2::new(x, z).len()
}

fn terrain_sample(p: V2) -> f32 {
    let hills =
        (p.x * 0.055).sin() * (p.z * 0.048).cos() * 1.6 + (p.x * 0.12 + p.z * 0.037).sin() * 0.35;
    let ridge = ease((-p.z - 24. + (p.x * 0.06).sin() * 4.) / 48.) * 3.4;
    let lake = (1. - p.dist(WATER) / 14.).clamp(0., 1.);
    let terrain = (hills + ridge) * (1. - lake * 0.92) - lake * 1.4;
    let radius = spring_distance(p);
    let basin = SPRING_WATER_LEVEL - 0.42 + radius * radius * 0.42;
    let bank = terrain.max(SPRING_WATER_LEVEL + 0.3);
    let influence = ease((1.65 - radius) / 0.65);
    let local = bank + (basin - bank) * influence;
    // A broad low approach runs south from the bank. The meadow on its west
    // side stays level enough for the pride to meet by the spring.
    let d = p - SPRING;
    let apron = 1.65 + 3.5 * ease(d.z / 7.) * ease((d.x + 3.) / 3.);
    terrain + (local - terrain) * ease((1.5 + apron - radius) / apron)
}

const GRID_ORIGIN: f32 = -128.;
const GRID_SIZE: usize = 129;
static TERRAIN_GRID: std::sync::OnceLock<[[f32; GRID_SIZE]; GRID_SIZE]> =
    std::sync::OnceLock::new();

/// Height of the rendered two-meter terrain triangles, including their diagonal.
pub fn terrain_height(p: V2) -> f32 {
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

/// The same triangles support paws, shadows, movement and the camp rock mesh.
const CAMP_ROCK_BASE_FACES: [[usize; 3]; 44] = [
    [8, 0, 1],
    [8, 1, 2],
    [8, 2, 3],
    [8, 3, 4],
    [8, 4, 5],
    [8, 5, 6],
    [8, 6, 7],
    [8, 7, 0],
    [9, 10, 12],
    [9, 12, 11],
    [11, 12, 14],
    [11, 14, 13],
    [13, 14, 16],
    [13, 16, 6],
    [6, 16, 15],
    [6, 15, 5],
    [5, 15, 4],
    [7, 13, 6],
    [7, 11, 13],
    [17, 18, 10],
    [17, 10, 9],
    [17, 9, 11],
    [17, 11, 19],
    [19, 11, 13],
    [19, 13, 21],
    [21, 13, 7],
    [18, 20, 12],
    [18, 12, 10],
    [20, 22, 14],
    [20, 14, 12],
    [22, 23, 16],
    [22, 16, 14],
    [23, 24, 15],
    [23, 15, 16],
    [24, 4, 15],
    [0, 25, 26],
    [0, 26, 1],
    [1, 26, 27],
    [1, 27, 2],
    [2, 27, 28],
    [2, 28, 3],
    [3, 28, 29],
    [3, 29, 4],
    [4, 29, 24],
];
const CAMP_ROCK_BASE_OUTLINE: [usize; 15] =
    [0, 25, 26, 27, 28, 29, 24, 23, 22, 20, 18, 17, 19, 21, 7];
pub const CAMP_SUMMIT: V2 = V2::new(CAMP.x, CAMP.z + 10.5);
pub const CAMP_ASCENT_BASE: V2 = V2::new(CAMP.x + 5.2, CAMP.z - 2.5);
pub const CAMP_ASCENT_CREST: V2 = V2::new(CAMP.x + 5.2, CAMP.z + 10.5);
struct CampRock {
    vertices: Vec<[f32; 3]>,
    faces: Vec<[usize; 3]>,
    outline: Vec<usize>,
    cells: Vec<Vec<usize>>,
}
const CAMP_ROCK_COLUMNS: usize = 18;
const CAMP_ROCK_ROWS: usize = 16;
fn camp_rock_cell(p: V2) -> (usize, usize) {
    let d = p - CAMP;
    (
        ((d.x + 18.) * 0.5).floor().clamp(0., 17.) as usize,
        ((d.z + 4.) * 0.5).floor().clamp(0., 15.) as usize,
    )
}
fn camp_rock() -> &'static CampRock {
    static ROCK: std::sync::OnceLock<CampRock> = std::sync::OnceLock::new();
    ROCK.get_or_init(|| {
        let base = terrain_height(CAMP);
        let anchors = [
            (-2.8, 6.5, 3.7),
            (-4.6, 9., 4.),
            (-3.8, 12.9, 4.7),
            (-1.3, 14., 5.4),
            (2.4, 13.7, 4.6),
            (4., 11.3, 4.95),
            (3.6, 8.4, 4.4),
            (1.3, 6.8, 3.6),
            (0., 10., 5.1),
            (3.1, -0.5, 0.),
            (7.4, -0.3, 0.),
            (2.9, 3., 1.45),
            (8.2, 3.5, 1.55),
            (3.6, 6., 3.05),
            (8.7, 6.4, 3.15),
            (7.3, 13.5, 5.05),
            (8., 8.5, 4.45),
            (2., -2., 0.),
            (8.3, -1.5, 0.),
            (1.5, 3.5, 0.),
            (12.8, 3.3, 0.),
            (2.3, 6., 0.),
            (14.8, 7.8, 0.),
            (13.7, 13.2, 0.),
            (10.8, 19., 0.),
            (-12.3, 4.8, 0.),
            (-14.5, 9.8, 0.),
            (-12.8, 17.5, 0.),
            (-1.3, 23., 0.),
            (5.5, 22., 0.),
        ];
        let point = |(x, z, rise): (f32, f32, f32)| {
            // Wide bends run through the entire flank, including its support mesh.
            let x = x + 0.75 * (z * 0.48).sin() * ease(z / 4.) * (x / 5.).clamp(-1., 1.);
            let p = CAMP + V2::new(x, z);
            [
                p.x,
                if rise == 0. {
                    terrain_height(p) + 0.04
                } else {
                    (base + rise).max(terrain_height(p) + 0.04)
                },
                p.z,
            ]
        };
        let mut vertices: Vec<_> = anchors.into_iter().map(point).collect();
        let mut edges = Vec::<(usize, usize, usize)>::new();
        let mut midpoint = |a: usize, b: usize| {
            let (a, b) = (a.min(b), a.max(b));
            if let Some(&(_, _, index)) = edges.iter().find(|&&(u, v, _)| u == a && v == b) {
                return index;
            }
            let (ax, az, ah) = anchors[a];
            let (bx, bz, bh) = anchors[b];
            let mut x = (ax + bx) * 0.5;
            let mut z = (az + bz) * 0.5;
            // Rounded soil contacts have no teeth or separate blocking boulders.
            let n = CAMP_ROCK_BASE_OUTLINE.len();
            for i in 0..n {
                let u = CAMP_ROCK_BASE_OUTLINE[i];
                let v = CAMP_ROCK_BASE_OUTLINE[(i + 1) % n];
                if (u.min(v), u.max(v)) == (a, b) && ah == 0. && bh == 0. {
                    let (px, pz, _) = anchors[CAMP_ROCK_BASE_OUTLINE[(i + n - 1) % n]];
                    let (qx, qz, _) = anchors[CAMP_ROCK_BASE_OUTLINE[(i + 2) % n]];
                    x += ((ax + bx - px - qx) / 16.).clamp(-0.8, 0.8);
                    z += ((az + bz - pz - qz) / 16.).clamp(-0.8, 0.8);
                }
            }
            let index = vertices.len();
            vertices.push(point((x, z, (ah + bh) * 0.5)));
            edges.push((a, b, index));
            index
        };
        let mut faces = Vec::new();
        for [a, b, c] in CAMP_ROCK_BASE_FACES {
            let ab = midpoint(a, b);
            let bc = midpoint(b, c);
            let ca = midpoint(c, a);
            faces.extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
        }
        let mut outline = Vec::new();
        for i in 0..CAMP_ROCK_BASE_OUTLINE.len() {
            let a = CAMP_ROCK_BASE_OUTLINE[i];
            let b = CAMP_ROCK_BASE_OUTLINE[(i + 1) % CAMP_ROCK_BASE_OUTLINE.len()];
            outline.extend([a, midpoint(a, b)]);
        }
        // Small support triangles follow the soil below the skirt, so the
        // terrain cannot cut a serrated edge through the visible rock.
        let mut refined_edges = Vec::<(usize, usize, usize)>::new();
        let mut refine = |a: usize, b: usize| {
            let (a, b) = (a.min(b), a.max(b));
            if let Some(&(_, _, index)) = refined_edges.iter().find(|&&(u, v, _)| u == a && v == b)
            {
                return index;
            }
            let mut p = std::array::from_fn(|i| (vertices[a][i] + vertices[b][i]) * 0.5);
            p[1] = p[1].max(terrain_height(V2::new(p[0], p[2])) + 0.04);
            let index = vertices.len();
            vertices.push(p);
            refined_edges.push((a, b, index));
            index
        };
        let mut refined_faces = Vec::new();
        for [a, b, c] in faces {
            let ab = refine(a, b);
            let bc = refine(b, c);
            let ca = refine(c, a);
            refined_faces.extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
        }
        let mut refined_outline = Vec::new();
        for i in 0..outline.len() {
            let a = outline[i];
            let b = outline[(i + 1) % outline.len()];
            refined_outline.extend([a, refine(a, b)]);
        }
        // Broad weathered shoulders curve across the flank as well as along it.
        // The central ascent lane and the summit retain their supporting heights.
        for p in &mut vertices {
            let d = V2::new(p[0], p[2]) - CAMP;
            let flank = ease((d.x.abs() - 6.5) / 3.);
            let bend = 0.65 * (d.z * 0.42 + 0.8).sin() * flank;
            p[0] += bend;
            let front = ease((9. - d.z) / 3.) * ease((-d.x - 2.8) / 3.);
            let arc = (std::f32::consts::PI * ((-d.x - 2.8) / 10.).clamp(0., 1.)).sin();
            p[2] -= 1.5 * front * arc;
            let ground = terrain_height(V2::new(p[0], p[2]));
            let rise = (p[1] - ground).max(0.);
            let shoulder = (std::f32::consts::PI * (rise / 5.4).clamp(0., 1.))
                .sin()
                .powi(2);
            let roundness = if d.x > 0. { 0.5 } else { 0.2 };
            p[1] = (p[1] + roundness * shoulder * flank * (0.85 + 0.15 * (d.z * 0.55).sin()))
                .max(ground + 0.04);
        }
        // Rounded rock faces share their complete skin with the support surface.
        // Each horizontal section narrows toward the shoulder, without overhangs.
        let n = refined_outline.len();
        let winding: f32 = (0..n)
            .map(|i| {
                let a = vertices[refined_outline[i]];
                let b = vertices[refined_outline[(i + 1) % n]];
                a[0] * b[2] - b[0] * a[2]
            })
            .sum();
        let mut rings = Vec::new();
        for t in [0_f32, 0.35, 0.7] {
            let mut ring = Vec::new();
            for i in 0..n {
                let top = vertices[refined_outline[i]];
                let prev = vertices[refined_outline[(i + n - 1) % n]];
                let next = vertices[refined_outline[(i + 1) % n]];
                let before = V2::new(top[0] - prev[0], top[2] - prev[2]).unit();
                let after = V2::new(next[0] - top[0], next[2] - top[2]).unit();
                let normal =
                    V2::new(before.z + after.z, -before.x - after.x).unit() * winding.signum();
                let width = 0.8 + 0.1 * (top[0] * 0.4 + top[2] * 0.7).sin();
                let p = V2::new(top[0], top[2]) + normal * (width * (1. - t * t));
                let ground = terrain_height(p) + 0.04;
                let y = (ground + (top[1] - ground) * t).max(ground);
                ring.push(vertices.len());
                vertices.push([p.x, y, p.z]);
            }
            rings.push(ring);
        }
        rings.push(refined_outline);
        for pair in rings.windows(2) {
            for i in 0..n {
                let k = (i + 1) % n;
                let (a, b, c, d) = (pair[0][i], pair[0][k], pair[1][k], pair[1][i]);
                refined_faces.extend([[a, b, c], [a, c, d]]);
            }
        }
        let mut cells = vec![Vec::new(); CAMP_ROCK_COLUMNS * CAMP_ROCK_ROWS];
        for (index, face) in refined_faces.iter().enumerate() {
            let points = face.map(|i| V2::new(vertices[i][0], vertices[i][2]));
            let min = V2::new(
                points.iter().map(|p| p.x).fold(f32::INFINITY, f32::min),
                points.iter().map(|p| p.z).fold(f32::INFINITY, f32::min),
            );
            let max = V2::new(
                points.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max),
                points.iter().map(|p| p.z).fold(f32::NEG_INFINITY, f32::max),
            );
            let (x0, z0) = camp_rock_cell(min - V2::new(0.0001, 0.0001));
            let (x1, z1) = camp_rock_cell(max + V2::new(0.0001, 0.0001));
            for z in z0..=z1 {
                for x in x0..=x1 {
                    cells[z * CAMP_ROCK_COLUMNS + x].push(index);
                }
            }
        }
        CampRock {
            vertices,
            faces: refined_faces,
            outline: rings.remove(0),
            cells,
        }
    })
}
pub fn camp_rock_vertices() -> &'static [[f32; 3]] {
    &camp_rock().vertices
}
pub fn camp_rock_faces() -> &'static [[usize; 3]] {
    &camp_rock().faces
}
pub fn camp_rock_outline() -> &'static [usize] {
    &camp_rock().outline
}
fn near_camp_rock(p: V2) -> bool {
    let d = p - CAMP;
    (-19.0..=19.).contains(&d.x) && (-5.0..=27.).contains(&d.z)
}
pub fn camp_rock_height(p: V2) -> Option<f32> {
    let d = p - CAMP;
    if !(-16.5..=16.5).contains(&d.x) || !(-4.0..=24.5).contains(&d.z) {
        return None;
    }
    let rock = camp_rock();
    let vertices = &rock.vertices;
    let mut top: Option<f32> = None;
    let (x, z) = camp_rock_cell(p);
    for &index in &rock.cells[z * CAMP_ROCK_COLUMNS + x] {
        let [a, b, c] = rock.faces[index];
        let [a, b, c] = [vertices[a], vertices[b], vertices[c]];
        let cross = |u: V2, v: V2| u.x * v.z - u.z * v.x;
        let ab = V2::new(b[0] - a[0], b[2] - a[2]);
        let ac = V2::new(c[0] - a[0], c[2] - a[2]);
        let ap = V2::new(p.x - a[0], p.z - a[2]);
        let divisor = cross(ab, ac);
        let u = cross(ap, ac) / divisor;
        let v = cross(ab, ap) / divisor;
        if u >= -0.00001 && v >= -0.00001 && u + v <= 1.00001 {
            let y = a[1] + u * (b[1] - a[1]) + v * (c[1] - a[1]);
            top = Some(top.map_or(y, |previous| previous.max(y)));
        }
    }
    top
}

pub fn height(p: V2) -> f32 {
    let terrain = terrain_height(p);
    camp_rock_height(p).map_or(terrain, |rock| terrain.max(rock))
}
pub fn camp_support_clear(p: V2, yaw: f32, body: Body) -> bool {
    if !near_camp_rock(p) {
        return true;
    }
    let forward = V2::from_angle(yaw);
    let right = V2::new(forward.z, -forward.x);
    let center = height(p);
    [-body.back, 0., body.front].into_iter().all(|along| {
        [-body.radius, 0., body.radius]
            .into_iter()
            .all(|side| (height(p + forward * along + right * side) - center).abs() <= 1.45)
    })
}

/// Highest terrain beneath the body's footprint, including an overhanging tail.
pub fn body_floor(p: V2, yaw: f32, body: Body) -> f32 {
    let forward = V2::from_angle(yaw);
    let right = V2::new(forward.z, -forward.x);
    [-body.back, 0., body.front]
        .into_iter()
        .flat_map(|along| {
            [-body.radius, 0., body.radius]
                .into_iter()
                .map(move |side| height(p + forward * along + right * side))
        })
        .fold(height(p), f32::max)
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

/// Local shelter footprints shared with the Blender camp authoring tool.
pub const CAMP_SHELTER: [(V2, f32, f32); 1] = [(V2::new(-4., 2.6), 2.05, 5.4)];
pub const CAMP_CANOPIES: [([f32; 3], [f32; 3]); 5] = [
    ([-4.7, 4.85, 3.3], [1.25, 0.55, 1.15]),
    ([-3.5, 5.05, 2.5], [1.6, 0.55, 1.45]),
    ([-2.1, 4.85, 1.], [1.7, 0.52, 1.5]),
    ([-4.3, 4.7, 1.2], [1.3, 0.5, 1.25]),
    ([-2.8, 4.7, 3.65], [1.25, 0.5, 1.2]),
];

fn den_solids() -> Vec<Solid> {
    CAMP_SHELTER
        .into_iter()
        .map(|(offset, radius, top)| Solid {
            pos: CAMP + offset,
            radius,
            top,
        })
        .collect()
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
    for (i, &a) in perimeter().iter().enumerate() {
        let delta = perimeter()[(i + 1) % perimeter().len()] - a;
        let normal = perimeter_planes()[i].0;
        let pieces = (delta.len() / step).ceil() as usize;
        for j in 0..pieces {
            let front = a + delta * (j as f32 / pieces as f32) + normal * front_offset;
            let back = a + delta * ((j as f32 + 0.5) / pieces as f32) + normal * back_offset;
            push(&mut wall, front, false, rng);
            push(&mut wall, back, true, rng);
        }
    }
    wall
}

// Index the actual camera footprints, so a point sample only checks its cell.
const CAMERA_CELL: f32 = 8.;
const CAMERA_SIDE: usize = 36;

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
        for (center, radii) in CAMP_CANOPIES {
            let radii = radii.map(|r| r + 0.2);
            index.insert_shape(
                CAMP + V2::new(center[0], center[2]),
                radii[0].max(radii[2]),
                CameraShape::Leaves {
                    y: height(CAMP) + center[1],
                    inverse_radii: radii.map(f32::recip),
                    heading: V2::new(0., 1.),
                },
            );
        }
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
    navigation_budget: std::cell::Cell<u8>,
}

/// Short-lived route state; paths are rebuilt from the current terrain.
#[derive(Clone, Debug, Default)]
pub struct Navigation {
    route: Vec<V2>,
    target: V2,
    retry: f32,
    blocked: f32,
    side: f32,
    probe_goal: V2,
    probe_gap: f32,
    probe_time: f32,
    recovery: MovementRecovery,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct MovementRecovery {
    anchor: V2,
    time: f32,
    requested: f32,
    heading: V2,
    destination: Option<V2>,
}

impl MovementRecovery {
    /// Ignore small oscillations and only react to sustained movement intent.
    fn stalled(&mut self, from: V2, travel: f32, dt: f32) -> bool {
        if self.time == 0. || from.dist(self.anchor) >= 0.28 {
            self.anchor = from;
            self.time = 0.;
            self.requested = 0.;
        }
        self.time += dt;
        self.requested += travel;
        if self.time >= 0.85 && self.requested >= 0.65 {
            self.time = 0.;
            true
        } else {
            false
        }
    }

    pub(crate) fn steer(&mut self, heading: V2) {
        if self.heading.dot(heading) < 0.65 {
            *self = Self::default();
        }
        self.heading = heading;
    }

    pub(crate) fn active(&self) -> bool {
        self.destination.is_some()
    }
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
        for i in 0..4350 {
            let pos = if i < 1450 {
                V2::new(rng.range(-83.5, 83.5), rng.range(-78.5, 72.5))
            } else {
                V2::new(
                    rng.range(-(PLAY_X - 2.), PLAY_X - 2.),
                    rng.range(PLAY_Z_NEG + 2., PLAY_Z_POS - 2.),
                )
            };
            if i >= 1450 && pos.x.abs() <= 83.5 && (-78.5..=72.5).contains(&pos.z) {
                continue;
            }
            if pos.dist(CAMP) < 9.
                || pos.dist(WATER) < 15.
                || pos.dist(LOOKOUT) < 5.
                || pos.dist(CUB) < 4.
                || [STONES[0], STONES[1], V2::new(-26., -48.)]
                    .iter()
                    .any(|p| p.dist(pos) < 5.)
                || pos.dist(V2::new(-48., -67.)) < 7.
            {
                continue;
            }
            let kind = if i % 1450 < 75 {
                PropKind::Acacia
            } else if i % 1450 < 125 {
                PropKind::Rock
            } else if i % 1450 < 220 {
                PropKind::Bush
            } else if i % 1450 < 1280 {
                PropKind::Grass
            } else {
                PropKind::Flower
            };
            let prop = Prop {
                pos,
                scale: rng.range(0.7, 1.5),
                yaw: rng.range(0., 6.28),
                kind,
                tint: rng.float(),
            };
            if !near_camp_rock(pos)
                && pos.dist(WEST_BOUNDARY) >= 5.
                && pos.dist(THORN_HUNT_GROUND) >= 10.
                && pos.dist(THORN_DEN) >= 10.
                && pos.dist(REED_DEN) >= 10.
                && pos.dist(ASH_DEN) >= 10.
            {
                props.push(prop);
            }
        }
        let trails = [
            (V2::new(0., -8.), V2::new(2., -25.)),
            (CUB_TRACK, V2::new(35., -24.)),
            (V2::new(35., -24.), V2::new(8., -24.)),
            (V2::new(8., -24.), PAINTED_STONES),
            (PAINTED_STONES, NARA_SHADE),
            (NARA_SHADE, WEST_BOUNDARY),
            (SPRING_BANK, SPRING_NORTH_APPROACH),
            (SPRING_BANK, THORN_HUNT_GROUND),
            (STONES[1] + V2::new(-4., -4.), MIGRATION_HUNT),
            (MIGRATION_HUNT, HERD_TRACKS[0]),
            (HERD_TRACKS[1], PAINTED_STONES),
            (SPRING_BANK, SPRING_SIGN),
            (V2::new(0., -8.), PAINTED_STONES),
            (PAINTED_STONES, SPRING_BANK),
            (BOSS, SPRING_NORTH_APPROACH),
            (SPRING_NORTH_APPROACH, SPRING_BANK),
            (SPRING_NORTH_APPROACH, EAST_WATER_TRAIL[1]),
            (EAST_WATER_TRAIL[0], EAST_WATER_TRAIL[1]),
            (EAST_WATER_TRAIL[1], EAST_WATER_TRAIL[2]),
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
            if spring_distance(p.pos) < 1.15 {
                return false;
            }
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
        props.push(Prop {
            pos: NARA_SHADE + V2::new(-3., 2.),
            kind: PropKind::Acacia,
            scale: 1.65,
            yaw: 1.2,
            tint: 0.65,
        });
        for (offset, scale, yaw, tint) in [
            (V2::new(3.4, -0.65), 1.9, -0.35, 0.31),
            (V2::new(5.7, 1.1), 1.02, 0.3, 0.62),
            (V2::new(6.8, -2.3), 0.83, 0.64, 0.78),
        ] {
            props.push(Prop {
                pos: PAINTED_STONES + V2::new(2., 0.) + offset,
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
                pos: NACRE_FORD + V2::new(i as f32 * 1.2 - 2., 0.),
                scale: 1.,
                yaw: 0.3,
                kind: PropKind::Bone,
                tint: 0.5,
            });
        }
        let mut solids = den_solids();
        solids.extend(BOUNDARY_STONES.iter().map(|&pos| Solid {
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
            navigation_budget: std::cell::Cell::new(1),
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
        p: V2,
        yaw: f32,
        body: Body,
        east: f32,
        north: f32,
    ) -> V2 {
        self.resolve_body_mode(p, yaw, body, east, north, true)
    }
    fn resolve_body_mode(
        &self,
        mut p: V2,
        yaw: f32,
        body: Body,
        east: f32,
        north: f32,
        grounded: bool,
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
            p = crate::campaign::Access { east, north }.constrain_body(p, yaw, body);
            if p.x.abs() + body_reach > CORE_X
                || p.z - body_reach < CORE_Z_NEG
                || p.z + body_reach > CORE_Z_POS
            {
                for &(n, limit) in perimeter_planes() {
                    let along = forward.dot(n);
                    let excess =
                        p.dot(n) + (-body.back * along).max(body.front * along) + body.radius
                            - limit;
                    if excess > 0. {
                        p += n * -excess;
                    }
                }
            }
            if p.dist(before) < 0.0005 {
                break;
            }
        }
        if grounded && near_camp_rock(p) && !camp_support_clear(p, yaw, body) {
            let access = crate::campaign::Access { east, north };
            'supported: for step in 1..=12 {
                for i in 0..16 {
                    let q = p + V2::from_angle(i as f32 * std::f32::consts::TAU / 16.)
                        * (step as f32 * 0.25);
                    if self.body_clear(q, yaw, body) && access.body_clear(q, yaw, body) {
                        p = q;
                        break 'supported;
                    }
                }
            }
        }
        p
    }
    pub fn body_clear(&self, p: V2, yaw: f32, body: Body) -> bool {
        camp_support_clear(p, yaw, body) && self.body_clear_air(p, yaw, body)
    }
    fn body_clear_air(&self, p: V2, yaw: f32, body: Body) -> bool {
        let forward = V2::from_angle(yaw);
        let (lo, hi) = body.extents_along(forward);
        p.x + lo.x >= -PLAY_X - 0.001
            && p.x + hi.x <= PLAY_X + 0.001
            && p.z + lo.z >= PLAY_Z_NEG - 0.001
            && p.z + hi.z <= PLAY_Z_POS + 0.001
            && perimeter_clear(p, forward, body)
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

    pub(crate) fn begin_navigation_frame(&self) {
        self.navigation_budget.set(1);
    }

    /// Try a short sidestep or backstep, retaining the chosen direction across
    /// frames. Keep the body's orientation until it has room to turn again.
    pub(crate) fn recover_movement(
        &self,
        access: crate::campaign::Access,
        recovery: &mut MovementRecovery,
        from: V2,
        yaw: f32,
        body: Body,
        wanted: V2,
        travel: f32,
        dt: f32,
        allowed: &impl Fn(V2) -> bool,
    ) -> Option<V2> {
        let clear = |p| self.body_clear(p, yaw, body) && access.body_clear(p, yaw, body);
        if recovery.destination.is_none() && recovery.stalled(from, travel, dt) {
            if clear(from) {
                'search: for radius in [1.6, 0.8] {
                    for turn in [1.05, -1.05, 1.57, -1.57, 2.35, -2.35, std::f32::consts::PI] {
                        let end = from + V2::from_angle(wanted.angle() + turn) * radius;
                        let mut previous = from;
                        let valid = (1..=16).all(|i| {
                            let p = from + (end - from) * (i as f32 / 16.);
                            let ok = clear(p)
                                && allowed(p)
                                && (!(near_camp_rock(p) || near_camp_rock(previous))
                                    || (height(p) - height(previous)).abs()
                                        <= p.dist(previous) * 0.8 + 0.025);
                            previous = p;
                            ok
                        });
                        if valid {
                            recovery.destination = Some(end);
                            break 'search;
                        }
                    }
                }
            } else {
                // An overlapping body already uses this collision correction
                // direction. Only follow it toward a nearby, legal exit.
                let end = self.resolve_body_with_limits(from, yaw, body, access.east, access.north);
                if end.dist(from) <= 3. && clear(end) && allowed(end) {
                    recovery.destination = Some(end);
                }
            }
        }
        let end = recovery.destination?;
        let gap = end.dist(from);
        // A story transition or a large external correction can invalidate the escape.
        if gap <= 0.01 || gap > 3.1 {
            recovery.destination = None;
            return None;
        }
        let next = from + (end - from).unit() * gap.min(2.4 * dt).min(travel);
        let (p, _) = access.move_body(self, from, yaw, next, yaw, body);
        if p.dist(next) > 0.005 || !allowed(p) || (clear(from) && !clear(p)) {
            recovery.destination = None;
            return None;
        }
        if p.dist(end) <= 0.01 {
            recovery.destination = None;
        }
        Some(p)
    }

    /// A descending leap can rest on an overhanging part of the body while
    /// its original heading is blocked. Find a nearby landing at or below
    /// the current foot height, then follow it using the airborne sweep.
    pub(crate) fn recover_ledge_landing(
        &self,
        access: crate::campaign::Access,
        recovery: &mut MovementRecovery,
        from: V2,
        yaw: f32,
        feet_y: f32,
        travel: f32,
        dt: f32,
    ) -> Option<V2> {
        if recovery.destination.is_none() && recovery.stalled(from, travel, dt) {
            'search: for ring in 1..=6 {
                for i in 0..16 {
                    let offset = V2::from_angle(yaw + i as f32 * std::f32::consts::TAU / 16.)
                        * (ring as f32 * 0.5);
                    let end = from + offset;
                    if !camp_support_clear(end, yaw, Body::LION) {
                        continue;
                    }
                    let steps = ring * 5;
                    if (1..=steps).all(|step| {
                        let p = from + offset * (step as f32 / steps as f32);
                        access.body_clear(p, yaw, Body::LION)
                            && self.body_clear_air(p, yaw, Body::LION)
                            && body_floor(p, yaw, Body::LION) <= feet_y + 0.02
                    }) {
                        recovery.destination = Some(end);
                        break 'search;
                    }
                }
            }
        }
        let end = recovery.destination?;
        let gap = from.dist(end);
        if gap <= 0.01 {
            // Stay at the chosen landing point until the vertical motion ends.
            return Some(from);
        }
        let to = from + (end - from).unit() * gap.min(2.4 * dt);
        let next = self.move_body_air(from, yaw, to, feet_y, access);
        if next.dist(to) > 0.005 {
            recovery.destination = None;
            return None;
        }
        Some(next)
    }

    /// Plan within a local grid only when steering meets an obstruction.
    /// Every edge checks the full body and the caller's territorial limits.
    fn navigation_route(
        &self,
        access: crate::campaign::Access,
        from: V2,
        target: V2,
        body: Body,
        allowed: &impl Fn(V2) -> bool,
    ) -> Vec<V2> {
        const SIDE: usize = 25;
        const CELL: f32 = 1.5;
        const CENTER: usize = (SIDE / 2) * SIDE + SIDE / 2;
        let point = |i: usize| {
            from + V2::new(
                (i % SIDE) as f32 - (SIDE / 2) as f32,
                (i / SIDE) as f32 - (SIDE / 2) as f32,
            ) * CELL
        };
        let delta = target - from;
        let goal = from + delta.unit() * delta.len().min(15.);
        let mut cost = [f32::INFINITY; SIDE * SIDE];
        let mut parent = [usize::MAX; SIDE * SIDE];
        let mut closed = [false; SIDE * SIDE];
        let mut open = vec![CENTER];
        cost[CENTER] = 0.;
        let mut best = CENTER;
        let mut best_gap = from.dist(goal);
        for _ in 0..240 {
            let Some((slot, _)) = open.iter().enumerate().min_by(|(_, a), (_, b)| {
                (cost[**a] + point(**a).dist(goal)).total_cmp(&(cost[**b] + point(**b).dist(goal)))
            }) else {
                break;
            };
            let index = open.swap_remove(slot);
            if closed[index] {
                continue;
            }
            closed[index] = true;
            let at = point(index);
            let gap = at.dist(goal);
            if gap < best_gap {
                best = index;
                best_gap = gap;
            }
            if gap < CELL {
                break;
            }
            for dz in -1..=1 {
                for dx in -1..=1 {
                    if dx == 0 && dz == 0 {
                        continue;
                    }
                    let x = (index % SIDE) as i32 + dx;
                    let z = (index / SIDE) as i32 + dz;
                    if x < 0 || z < 0 || x >= SIDE as i32 || z >= SIDE as i32 {
                        continue;
                    }
                    let next = z as usize * SIDE + x as usize;
                    if closed[next] {
                        continue;
                    }
                    let end = point(next);
                    let direction = end - at;
                    let yaw = direction.angle();
                    let next_cost = cost[index] + direction.len();
                    if next_cost >= cost[next] {
                        continue;
                    }
                    let clear = (0..=4).all(|step| {
                        let p = at + direction * (step as f32 / 4.);
                        allowed(p)
                            && access.body_clear(p, yaw, body)
                            && self.body_clear(p, yaw, body)
                    });
                    if !clear {
                        continue;
                    }
                    cost[next] = next_cost;
                    parent[next] = index;
                    if !open.contains(&next) {
                        open.push(next);
                    }
                }
            }
        }
        if best == CENTER || best_gap > from.dist(goal) - 0.75 {
            return Vec::new();
        }
        let mut route = Vec::new();
        while best != CENTER {
            route.push(point(best));
            best = parent[best];
        }
        route.reverse();
        route
    }

    /// Steer ordinary travel without redirecting committed attacks.
    pub(crate) fn navigate(
        &self,
        access: crate::campaign::Access,
        nav: &mut Navigation,
        from: V2,
        yaw: f32,
        target: V2,
        travel: f32,
        body: Body,
        dt: f32,
        allowed: impl Fn(V2) -> bool,
    ) -> (V2, f32) {
        if travel <= 0.0001 || from.dist(target) < 0.05 {
            nav.recovery = MovementRecovery::default();
            return (from, yaw);
        }
        if let Some(p) = self.recover_movement(
            access,
            &mut nav.recovery,
            from,
            yaw,
            body,
            target - from,
            travel,
            dt,
            &allowed,
        ) {
            nav.route.clear();
            nav.retry = 0.;
            nav.probe_time = 0.;
            return (p, yaw);
        }
        nav.retry = (nav.retry - dt).max(0.);
        if nav.target.dist(target) > 4. {
            nav.route.clear();
            nav.retry = 0.;
            nav.side = 0.;
            nav.target = target;
        }
        while nav.route.first().is_some_and(|p| p.dist(from) < 0.65) {
            nav.route.remove(0);
        }
        let direction = target - from;
        let look = from + direction.unit() * direction.len().min(5.);
        let straight = self
            .path_obstructions(from, look, body.radius + 0.16)
            .next()
            .is_none()
            && self.body_clear(look, direction.angle(), body)
            && access.body_clear(look, direction.angle(), body)
            && allowed(look);
        if straight {
            nav.route.clear();
            nav.side = 0.;
            nav.target = target;
        } else if nav.retry == 0. && nav.route.is_empty() && self.navigation_budget.get() > 0 {
            self.navigation_budget.set(self.navigation_budget.get() - 1);
            nav.route = self.navigation_route(access, from, target, body, &allowed);
            nav.retry = 0.9;
            nav.target = target;
        }
        let waypoint = nav.route.first().copied().unwrap_or(target);
        let wanted = waypoint - from;
        if nav.probe_goal.dist(waypoint) > 0.8 || nav.probe_time == 0. {
            nav.probe_goal = waypoint;
            nav.probe_gap = wanted.len();
            nav.probe_time = 0.;
        }
        nav.probe_time += dt;
        if nav.probe_time >= 0.9 {
            if !straight && wanted.len() > nav.probe_gap - 0.15 {
                nav.route.clear();
                nav.retry = 0.;
                nav.side *= -1.;
            }
            nav.probe_time = 0.;
        }
        let take = |direction: V2| {
            let face = angle_lerp(yaw, direction.angle(), (dt * 6.).min(1.));
            let (p, angle) = access.move_body(
                self,
                from,
                yaw,
                from + direction.unit() * travel.min(wanted.len()),
                face,
                body,
            );
            (allowed(p)
                && self.body_clear(p, angle, body)
                && (p - from).dot(direction.unit()) > travel.min(wanted.len()) * 0.25)
                .then_some((p, angle))
        };
        let mut next = if straight || !nav.route.is_empty() {
            take(wanted)
        } else {
            None
        };
        if next.is_none() {
            if nav.side == 0. {
                nav.side = self
                    .detour_directions(from, target, body)
                    .map_or(1., |dirs| {
                        if dirs[0].dot(V2::from_angle(wanted.angle() + 1.57)) >= 0. {
                            1.
                        } else {
                            -1.
                        }
                    });
            }
            // Keep the chosen shoulder until the route opens or stalls.
            for turn in [0.55, 1., 1.57, 2.2, 2.8, -0.55, -1., -1.57, 0.] {
                let direction = V2::from_angle(wanted.angle() + turn * nav.side);
                if let Some(step) = take(direction) {
                    next = Some(step);
                    break;
                }
            }
        }
        if let Some(next) = next {
            nav.blocked = 0.;
            return next;
        }
        nav.blocked += dt;
        if nav.blocked >= 0.35 {
            nav.route.clear();
            nav.retry = 0.;
            nav.side *= -1.;
            nav.blocked = 0.;
        }
        (from, yaw)
    }
    /// Substeps cover translation and rotation; an unsolved corner keeps the last safe pose.
    pub fn move_body(&self, from: V2, yaw: f32, to: V2, facing: f32, body: Body) -> (V2, f32) {
        self.move_body_with_limits(from, yaw, to, facing, body, crate::campaign::Access::FULL)
    }
    /// A leap keeps its altitude across a ledge while respecting walls and locked regions.
    pub(crate) fn move_body_air(
        &self,
        from: V2,
        yaw: f32,
        to: V2,
        feet_y: f32,
        access: crate::campaign::Access,
    ) -> V2 {
        let delta = to - from;
        let steps = (delta.len() / 0.10).ceil().clamp(1., 128.) as usize;
        let mut p = from;
        for _ in 0..steps {
            let next = self.resolve_body_mode(
                p + delta * (1. / steps as f32),
                yaw,
                Body::LION,
                access.east,
                access.north,
                false,
            );
            if !access.body_clear(next, yaw, Body::LION)
                || !self.body_clear_air(next, yaw, Body::LION)
                || height(next) > feet_y.max(height(p)) + 0.025
                || body_floor(next, yaw, Body::LION)
                    > if camp_rock_height(from).is_some() {
                        feet_y.max(body_floor(p, yaw, Body::LION)) + 0.025
                    } else {
                        feet_y + 0.025
                    }
            {
                break;
            }
            p = next;
        }
        p
    }
    pub(crate) fn move_body_with_limits(
        &self,
        from: V2,
        yaw: f32,
        to: V2,
        facing: f32,
        body: Body,
        access: crate::campaign::Access,
    ) -> (V2, f32) {
        let delta = to - from;
        let turn = angle_lerp(yaw, facing, 1.) - yaw;
        let steps = ((delta.len() / 0.18).max(turn.abs() / 0.08).ceil() as usize).clamp(1, 128);
        let mut p = from;
        let mut angle = yaw;
        if !self.body_clear(from, yaw, body) || !access.body_clear(from, yaw, body) {
            let safe = self.resolve_body_with_limits(from, yaw, body, access.east, access.north);
            let correction = safe - from;
            return (
                from + correction.unit() * correction.len().min(delta.len() + 0.02),
                yaw,
            );
        }
        for _ in 0..steps {
            let next_angle = angle + turn / steps as f32;
            let next = self.resolve_body_with_limits(
                p + delta * (1. / steps as f32),
                next_angle,
                body,
                access.east,
                access.north,
            );
            // Turning and contact correction share the translation budget.
            // A tight corner stops the pose instead of moving its center abruptly.
            if next.dist(from) > delta.len() + 0.02 {
                break;
            }
            if (near_camp_rock(p) || near_camp_rock(next))
                && (height(next) - height(p)).abs() > p.dist(next) * 0.8 + 0.025
            {
                break;
            }
            if access.body_clear(next, next_angle, body) && self.body_clear(next, next_angle, body)
            {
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
        if !perimeter_clear(
            p,
            V2::default(),
            Body {
                back: 0.,
                front: 0.,
                radius: 0.3,
            },
        ) {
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
    /// Clearance for the whole side-lying animal, including its extended legs.
    pub fn rest_ground(&self, pos: V2, body: Body) -> bool {
        let radius = body.back.max(body.front) + body.radius + 0.35;
        if !self.body_clear(
            pos,
            0.,
            Body {
                back: 0.,
                front: 0.,
                radius,
            },
        ) {
            return false;
        }
        let flat = |p| {
            camp_rock_height(p).is_none()
                && water_depth(p) == 0.
                && (height(p) - height(pos)).abs() < 0.32
        };
        flat(pos)
            && (0..8).all(|i| {
                flat(pos + V2::from_angle(i as f32 * std::f32::consts::FRAC_PI_4) * radius)
            })
    }
    pub(crate) fn rest_site(&self, origin: V2, body: Body, access: crate::campaign::Access) -> V2 {
        // The front of the camp rock is a cliff; descend its open rear slope.
        let origin = if camp_rock_height(origin).is_some()
            && height(origin) > terrain_height(origin) + 0.4
            && origin.z > CAMP.z + 5.
        {
            V2::new(origin.x, CAMP.z + 28.)
        } else {
            origin
        };
        if self.rest_ground(origin, body) && access.contains(origin) {
            return origin;
        }
        for ring in 1..=12 {
            for direction in 0..16 {
                let pos = origin
                    + V2::from_angle(direction as f32 * std::f32::consts::TAU / 16.)
                        * (2. * ring as f32);
                if access.body_clear(pos, 0., body) && self.rest_ground(pos, body) {
                    return pos;
                }
            }
        }
        crate::content::CAMP + V2::new(0., -8.)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stalled_navigation_backs_out_through_the_only_legal_exit() {
        let world = World::with_solids(vec![]);
        let start = V2::new(0., -40.);
        let target = start + V2::new(0., 10.);
        let mut from = start;
        let mut nav = Navigation::default();
        let dt = 1. / 30.;
        for frame in 0..45 {
            world.begin_navigation_frame();
            let (p, _) = world.navigate(
                crate::campaign::Access::FULL,
                &mut nav,
                from,
                0.,
                target,
                3. * dt,
                Body::LION,
                dt,
                |p| p.x.abs() < 0.001 && p.z <= start.z,
            );
            if frame < 24 {
                assert_eq!(p, start, "brief obstruction triggered recovery");
            }
            assert!(p.z <= start.z && p.dist(from) <= 0.081);
            from = p;
        }
        assert!(from.z < start.z - 1.);
    }

    #[test]
    fn spring_passage_has_a_gentle_grade_and_a_view_at_the_bank() {
        let blocked = |from: V2, target: V2, eye: f32| {
            let y = terrain_height(from) + eye;
            (1..100).any(|i| {
                let t = i as f32 / 100.;
                terrain_height(from + (target - from) * t) > y + (SPRING_WATER_LEVEL - y) * t
            })
        };
        for (from, to) in [
            (WEST_BOUNDARY, SPRING_BANK),
            (crate::west_threat::WEST_THREAT, SPRING_WATCH),
            (PAINTED_STONES, SPRING_BANK),
            (SPRING_WATCH, SPRING_BANK),
            (SPRING_SIGN, SPRING_BANK),
            (SPRING_NORTH_APPROACH, SPRING_BANK),
        ] {
            let delta = to - from;
            let steps = (delta.len() / 0.25).ceil() as usize;
            let stride = delta * (1. / steps as f32);
            for i in 0..steps {
                let p = from + stride * i as f32;
                let grade = (terrain_height(p + stride) - terrain_height(p)).abs() / stride.len();
                assert!(
                    grade <= 0.21,
                    "steep approach from {from:?} to {to:?} at {p:?}: {grade:.3}"
                );
            }
        }
        assert!(!blocked(SPRING_BANK, SPRING, 1.65));
    }
    #[test]
    fn migration_and_spring_tracks_can_be_walked_with_a_full_lion_body() {
        let world = World::new();
        for (a, b) in [
            (STONES[1] + V2::new(-4., -4.), MIGRATION_HUNT),
            (MIGRATION_HUNT, HERD_TRACKS[0]),
            (HERD_TRACKS[1], PAINTED_STONES),
            (PAINTED_STONES, SPRING_BANK),
            (SPRING_BANK, SPRING_SIGN),
            (PAINTED_STONES, NARA_SHADE),
            (SPRING_BANK, THORN_HUNT_GROUND + V2::new(0., -5.)),
        ] {
            let delta = b - a;
            let steps = (delta.len() * 4.).ceil() as usize;
            for i in 0..=steps {
                let p = a + delta * (i as f32 / steps as f32);
                assert!(
                    world.body_clear(p, delta.angle(), Body::LION),
                    "{a:?} → {b:?} blocked at {p:?}"
                );
            }
        }
    }
    #[test]
    fn navigation_routes_around_cover_inside_curved_access_limits() {
        let access = crate::campaign::Access::for_chapter(0);
        let start = V2::new(access.east_at(0.) - 5., -7.);
        let target = V2::new(start.x, 7.);
        let world = World::with_solids(vec![Solid {
            pos: V2::new(start.x, 0.),
            radius: 2.,
            top: 4.,
        }]);
        let allowed = |p: V2| p.x >= start.x - 8.;
        let route = world.navigation_route(access, start, target, Body::LION, &allowed);
        assert!(!route.is_empty(), "cover must have a usable detour");
        assert!(route.last().unwrap().dist(target) < 1.5);
        let mut from = start;
        for end in route {
            let direction = end - from;
            for step in 0..=12 {
                let p = from + direction * (step as f32 / 12.);
                assert!(allowed(p));
                assert!(access.body_clear(p, direction.angle(), Body::LION));
                assert!(world.body_clear(p, direction.angle(), Body::LION));
            }
            from = end;
        }
    }

    #[test]
    fn curved_perimeter_blocks_bodies_and_camera_at_all_corners() {
        let world = World::with_solids(Vec::new());
        for x in [-PLAY_X, PLAY_X] {
            for z in [PLAY_Z_NEG, PLAY_Z_POS] {
                let corner = V2::new(x, z);
                assert!(!world.body_clear(corner, 0., Body::LION));
                assert!(world.camera_blocked(corner, 100.));
                for i in 0..32 {
                    let yaw = i as f32 * std::f32::consts::TAU / 32.;
                    let p = world.resolve_body(corner, yaw, Body::LION);
                    assert!(world.body_clear(p, yaw, Body::LION), "{p:?}, {yaw}");
                    assert!(p.dist(corner) > 5.);
                    assert!(!world.camera_blocked(p, 100.));
                    let (p, yaw) = world.move_body(p, yaw, corner, yaw + 0.5, Body::LION);
                    assert!(world.body_clear(p, yaw, Body::LION));
                }
            }
        }
        for site in STONES
            .into_iter()
            .chain([CAMP, WATER, SPRING, BOSS, CUB, LOOKOUT])
            .chain([CAMP_APPROACH, FORD_PATH])
            .chain(CUB_PATH)
            .chain(EAST_BANK_TRAIL)
        {
            assert!(perimeter_clear(site, V2::default(), Body::LION), "{site:?}");
        }
    }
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
        for stone in BOUNDARY_STONES {
            let p = world.resolve_body(stone, 0., Body::LION);
            assert!(p.dist(stone) > 2.4);
            assert!(world.body_clear(p, 0., Body::LION));
        }
        assert!(world.body_clear(STONES[0], 0., Body::LION));
        assert!(!world.camera_blocked(STONES[0], height(STONES[0]) + 1.));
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
        for (offset, radius, top) in CAMP_SHELTER {
            let solid = world
                .solids
                .iter()
                .find(|s| s.pos.dist(CAMP + offset) < 0.01)
                .unwrap();
            assert_eq!(solid.radius, radius);
            assert_eq!(solid.top, top);
        }
        // The meeting point and the broad, south-facing entrance fit a whole lion.
        for z in [-5., -3., -1., 0.] {
            assert!(world.body_clear(CAMP + V2::new(0., z), 0., Body::LION));
        }
        for i in 0..32 {
            assert!(world.body_clear(CAMP, i as f32 * std::f32::consts::TAU / 32., Body::LION));
        }
    }
    #[test]
    fn camp_canopy_blocks_the_camera_above_the_open_resting_ground() {
        let world = World::new();
        let ([x, y, z], _) = CAMP_CANOPIES[2];
        let p = CAMP + V2::new(x, z);
        let base = height(CAMP);
        assert!(world.camera_obstacles.blocks(p, base + y));
        assert!(!world.camera_obstacles.blocks(p, base + 2.));
    }
    #[test]
    fn camp_flank_walks_to_the_summit_and_back_without_jumping() {
        let world = World::new();
        for lane in [4.6, 5.2, 5.8] {
            let mut p = CAMP + V2::new(lane, -2.5);
            let mut yaw = 0.;
            for target in [
                CAMP + V2::new(lane, 10.5),
                CAMP + V2::new(0., 10.5),
                CAMP + V2::new(lane, 10.5),
                CAMP + V2::new(lane, -2.5),
            ] {
                for _ in 0..300 {
                    let d = target - p;
                    if d.len() < 0.12 {
                        break;
                    }
                    let before = height(p);
                    (p, yaw) = world.move_body(
                        p,
                        yaw,
                        p + d.unit() * d.len().min(0.10),
                        d.angle(),
                        Body::LION,
                    );
                    assert!((height(p) - before).abs() < 0.16);
                    assert!(world.body_clear(p, yaw, Body::LION));
                }
                assert!(
                    p.dist(target) < 0.2,
                    "flank stopped at {p:?}, target {target:?}"
                );
                if target.x == CAMP.x {
                    assert!(height(p) > terrain_height(CAMP) + 4.8);
                }
            }
            assert!(
                (height(p) - terrain_height(p)).abs() < 0.1,
                "flank foot at {p:?}: {} above terrain",
                height(p) - terrain_height(p)
            );
        }
    }
    #[test]
    fn small_animals_cross_camp_flanks_without_stalling() {
        let world = World::new();
        for body in [
            Body::LION.scaled(0.45),
            crate::game::Species::Hyena.body(),
            crate::game::Species::Gazelle.body(),
            Body::LION.scaled(0.86),
            Body::LION,
        ] {
            for (start, target) in [
                (V2::new(16.5, 6.5), V2::new(5.2, 7.5)),
                (V2::new(-14., 10.), V2::new(-1., 10.)),
                (V2::new(1., 24.), V2::new(0., 10.5)),
                (V2::new(16.5, 3.), V2::new(9., 12.5)),
                (V2::new(-13.5, 17.5), V2::new(3., 20.)),
                (V2::new(-16., 7.), V2::new(-9., 0.)),
            ]
            .into_iter()
            .flat_map(|(start, target)| [(start, target), (target, start)])
            {
                let mut p = CAMP + start;
                let target = CAMP + target;
                let mut yaw = (target - p).angle();
                let mut nav = Navigation::default();
                for _ in 0..800 {
                    if p.dist(target) < 0.4 {
                        break;
                    }
                    world.begin_navigation_frame();
                    let before = p;
                    (p, yaw) = world.navigate(
                        crate::campaign::Access::FULL,
                        &mut nav,
                        p,
                        yaw,
                        target,
                        0.15,
                        body,
                        0.05,
                        |_| true,
                    );
                    assert!(p.dist(before) <= 0.17);
                    assert!(world.body_clear(p, yaw, body));
                    assert!((height(p) - height(before)).abs() < 0.17);
                }
                assert!(p.dist(target) < 0.4, "{body:?}: {start:?} stopped at {p:?}");
            }
        }
    }
    #[test]
    fn camp_cliffs_stop_the_whole_lion_without_dropping_it() {
        let world = World::new();
        let start = CAMP + V2::new(0., 9.5);
        let (p, yaw) = world.move_body(
            start,
            std::f32::consts::PI,
            CAMP + V2::new(0., 0.),
            std::f32::consts::PI,
            Body::LION,
        );
        assert!(p.z - CAMP.z > 7.);
        assert!(height(p) - terrain_height(p) > 3.);
        assert!(world.body_clear(p, yaw, Body::LION));
        let from = CAMP + V2::new(0., 2.);
        let (p, yaw) = world.move_body(from, 0., CAMP + V2::new(0., 9.5), 0., Body::LION);
        assert!(
            height(p) - terrain_height(p) < 0.1,
            "a sheer face cannot be climbed: {p:?}, {} above terrain",
            height(p) - terrain_height(p)
        );
        assert!(world.body_clear(p, yaw, Body::LION));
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
        for b in world.wall.iter().filter(|b| !b.tall) {
            let face = MESH_RADIUS * b.scale;
            assert!(
                perimeter_planes()
                    .iter()
                    .any(|&(n, limit)| b.pos.dot(n) - face >= limit + AGENT_RADIUS + 0.05),
                "backing rock protrudes at {:?}",
                b.pos
            );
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
            (mix.ridge, mix.shore, terrain_height(p))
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
