//! Articulated, original animal designs. Dimensions are in world meters.
use crate::geometry::{Geometry, Transform, add, blend};
use savanna_pride::{game::Species, math::V2, world::height};

#[derive(Clone, Copy, Default)]
pub enum JumpPose {
    #[default]
    None,
    Airborne(f32),
    Landing(f32),
}

pub struct Pose {
    pub pos: V2,
    pub yaw: f32,
    pub scale: f32,
    pub phase: f32,
    pub speed: f32,
    pub jump: f32,
    pub jump_pose: JumpPose,
    pub attack: f32,
    pub stalk: bool,
    pub roar: bool,
    pub dead: bool,
    /// 2 = full model, 1 = skip facial micro parts, 0 = far silhouette only.
    pub detail: u8,
}
impl Pose {
    pub fn still(pos: V2, yaw: f32, scale: f32) -> Self {
        Self {
            pos,
            yaw,
            scale,
            phase: 0.,
            speed: 0.,
            jump: 0.,
            jump_pose: JumpPose::None,
            attack: 0.,
            stalk: false,
            roar: false,
            dead: false,
            detail: 2,
        }
    }
}
fn setup(g: &mut Geometry, p: &Pose) {
    g.transform = Transform::new([p.pos.x, height(p.pos) + p.jump, p.pos.z], p.yaw, p.scale);
}
pub fn shadow(g: &mut Geometry, p: &Pose, distance: f32) {
    let opacity = ((28. - distance) / 9.).clamp(0., 1.);
    if opacity <= 0. {
        return;
    }
    let (s, c) = p.yaw.sin_cos();
    let width = p.scale * 1.0;
    let length = p.scale * 1.72;
    let reach_x = (c * width).hypot(s * length);
    let reach_z = (s * width).hypot(c * length);
    let x = (2. * (p.pos.x - reach_x)).floor() as i32;
    let z = (2. * (p.pos.z - reach_z)).floor() as i32;
    let alpha = |v: V2| {
        let local = v - p.pos;
        let u = (local.x * c - local.z * s) / width;
        let v = (local.x * s + local.z * c) / length;
        let edge = ((1.0 - u * u - v * v) * 1.5).clamp(0., 1.);
        (edge * edge * (3. - 2. * edge) * (98. - 22. * p.jump.min(1.5)) * opacity) as u8
    };
    // Half-meter cells use the terrain's diagonal, so the shadow doesn't
    // cut through a slope when the animal crosses between terrain triangles.
    for ix in x..(2. * (p.pos.x + reach_x)).ceil() as i32 {
        for iz in z..(2. * (p.pos.z + reach_z)).ceil() as i32 {
            let a = V2::new(ix as f32 * 0.5, iz as f32 * 0.5);
            let corners = [
                a,
                a + V2::new(0., 0.5),
                a + V2::new(0.5, 0.5),
                a + V2::new(0.5, 0.),
            ];
            let alphas = corners.map(alpha);
            if alphas.iter().any(|&a| a != 0) {
                g.translucent_quad(
                    corners.map(|v| [v.x, height(v) + 0.035, v.z]),
                    [47, 35, 25],
                    alphas,
                );
            }
        }
    }
}

#[cfg(test)]
mod shadow_tests {
    use super::*;

    #[test]
    fn shadow_stays_above_both_terrain_triangles_while_turning() {
        use savanna_pride::content::{SPRING, WATER};
        let mut mesh = Geometry::default();
        for origin in [SPRING, WATER + V2::new(-11., 0.), V2::new(2., -33.)] {
            for i in 0..12 {
                mesh.clear();
                let mark = origin + V2::new(i as f32 * 0.14, 0.19);
                shadow(&mut mesh, &Pose::still(mark, i as f32 * 0.31, 1.28), 9.);
                assert!(!mesh.vertices.is_empty());
                assert!(mesh.colors.chunks_exact(4).any(|c| c[3] == 0));
                assert!(mesh.colors.chunks_exact(4).any(|c| c[3] > 75));
                for tri in mesh.vertices.chunks_exact(9) {
                    let center = |i| (tri[i] + tri[i + 3] + tri[i + 6]) / 3.;
                    let gap = center(1) - height(V2::new(center(0), center(2)));
                    assert!((0.034..=0.036).contains(&gap), "shadow gap {gap}");
                }
            }
        }
        mesh.clear();
        shadow(&mut mesh, &Pose::still(V2::default(), 0., 1.), 28.);
        assert!(mesh.vertices.is_empty());
    }
}

fn ground_body(g: &mut Geometry, start: usize, p: &Pose, paw_contact_only: bool) {
    let base = height(p.pos);
    let contact = if matches!(p.jump_pose, JumpPose::Airborne(_)) {
        (1. - p.jump / 0.65).clamp(0., 1.)
    } else {
        1.
    };
    if contact == 0. {
        return;
    }
    for vertex in g.vertices[start..].chunks_exact_mut(3) {
        let weight = if paw_contact_only {
            // Keep paws on the slope without bending the head and mane at
            // terrain edges. Blend the correction smoothly up the limbs.
            let local_y = (vertex[1] - base - p.jump) / p.scale;
            let t = ((0.95 - local_y) / 0.71).clamp(0., 1.);
            t * t * (3. - 2. * t)
        } else {
            1.
        };
        if weight > 0. {
            vertex[1] += (height(V2::new(vertex[0], vertex[2])) - base) * weight * contact;
        }
    }
}
pub fn lion(g: &mut Geometry, p: &Pose, male: bool, coat: u32) {
    let start = g.vertices.len();
    setup(g, p);
    crate::lion::draw(g, p, male, coat);
    ground_body(g, start, p, true);
}
pub fn collapse(g: &mut Geometry, p: &Pose, coat: u32, amount: f32) {
    let start = g.vertices.len();
    setup(g, p);
    crate::lion::draw(g, p, true, coat);
    rest_on_side(&mut g.vertices[start..], p, amount * 1.35);
}

pub fn carcass(g: &mut Geometry, p: &Pose, species: Species) {
    let start = g.vertices.len();
    let mut resting = Pose::still(p.pos, p.yaw, p.scale);
    resting.detail = p.detail;
    resting.dead = true;
    if matches!(species, Species::Rival | Species::Nomad) {
        setup(g, &resting);
        crate::lion::draw(g, &resting, species == Species::Rival, 2);
        // Relax the lower limbs toward the belly before laying the body down.
        let (sy, cy) = p.yaw.sin_cos();
        for vertex in g.vertices[start..].chunks_exact_mut(3) {
            let up = (vertex[1] - height(p.pos)) / p.scale;
            let tuck = ((0.85 - up) / 0.85).clamp(0., 1.);
            let along = (vertex[0] - p.pos.x) * sy + (vertex[2] - p.pos.z) * cy;
            let shift = if along > 0. { -0.22 } else { 0.22 } * tuck * p.scale;
            vertex[0] += sy * shift;
            vertex[2] += cy * shift;
            vertex[1] += 0.24 * tuck * p.scale;
        }
    } else {
        animal_mesh(g, &resting, species);
    }
    let angle = if species == Species::Buffalo {
        1.38
    } else {
        1.5
    };
    rest_on_side(&mut g.vertices[start..], &resting, angle);
}

/// A hollow rib cage, articulated legs and a species-specific skull.
pub fn skeleton(g: &mut Geometry, p: &Pose, species: Species) {
    let start = g.vertices.len();
    setup(g, p);
    let bone = 0xdcd1ad;
    let light = 0xf0e6c6;
    let dark = 0x675d46;
    let (width, length, skull) = match species {
        Species::Gazelle => (0.34, 0.8, 0.20),
        Species::Zebra => (0.49, 0.95, 0.28),
        Species::Buffalo => (0.66, 1.1, 0.39),
        Species::Warthog => (0.46, 0.86, 0.31),
        Species::Giraffe => (0.72, 1.65, 0.32),
        Species::Elephant => (1.05, 1.65, 0.7),
        _ => (0.44, 0.9, 0.28),
    };
    let ribs = if p.detail == 0 { 4 } else { 6 };
    let spine_y = width + 0.18;
    g.beam(
        [0., spine_y, -length],
        [0., spine_y, length * 0.72],
        0.075,
        0.055,
        bone,
        5,
    );
    for i in 0..ribs {
        let t = i as f32 / (ribs - 1) as f32;
        let z = -length * 0.56 + t * length * 1.08;
        let spread = width * (0.78 + 0.22 * (t * std::f32::consts::PI).sin());
        g.blob([0., spine_y + 0.015, z], [0.105, 0.08, 0.065], light);
        for side in [-1., 1.] {
            let a = [0., spine_y, z];
            let b = [side * spread * 0.8, spine_y - 0.13, z + 0.02];
            let c = [side * spread, 0.24, z + 0.08];
            let d = [side * spread * 0.48, 0.13, z + 0.13];
            for (from, to) in [(a, b), (b, c), (c, d)] {
                g.beam(from, to, 0.042, 0.036, bone, 4);
            }
        }
    }
    g.beam(
        [0., 0.13, -length * 0.3],
        [0., 0.13, length * 0.5],
        0.05,
        0.04,
        bone,
        4,
    );
    // The pelvis and shoulder blades keep the leg bones attached to the spine.
    for z in [-length * 0.78, length * 0.58] {
        for side in [-1., 1.] {
            g.ellipsoid(
                [side * width * 0.32, spine_y - 0.12, z],
                [0.16, 0.19, 0.13],
                bone,
                2,
                5,
            );
            let hip = [side * width * 0.38, spine_y - 0.16, z];
            let joint = [side * width * 1.3, 0.17, z - 0.2];
            let foot = [
                side * width * 1.65,
                0.11,
                z + if z > 0. { -0.63 } else { 0.35 },
            ];
            g.beam(hip, joint, 0.067, 0.052, bone, 5);
            g.blob(joint, [0.085, 0.075, 0.085], light);
            g.beam(joint, foot, 0.042, 0.027, light, 4);
            g.blob(foot, [0.09, 0.05, 0.11], bone);
        }
    }
    let head_z = length
        + if species == Species::Giraffe {
            2.2
        } else {
            0.35
        };
    g.beam(
        [0., spine_y, length * 0.7],
        [0.09, 0.26, head_z - 0.15],
        0.07,
        0.05,
        bone,
        5,
    );
    g.ellipsoid([0.09, 0.25, head_z], [skull, 0.23, 0.32], light, 3, 7);
    g.blob(
        [0.09, 0.17, head_z + 0.30],
        [skull * 0.72, 0.115, 0.23],
        bone,
    );
    g.beam(
        [-skull * 0.6, 0.09, head_z],
        [-skull * 0.42, 0.09, head_z + 0.45],
        0.05,
        0.035,
        bone,
        4,
    );
    g.beam(
        [skull * 0.85, 0.09, head_z],
        [skull * 0.60, 0.09, head_z + 0.45],
        0.05,
        0.035,
        bone,
        4,
    );
    for side in [-1., 1.] {
        g.blob(
            [0.09 + side * skull * 0.78, 0.31, head_z + 0.06],
            [0.07, 0.09, 0.08],
            dark,
        );
        let root = [0.09 + side * skull * 0.64, 0.42, head_z - 0.09];
        match species {
            Species::Giraffe => {
                g.beam(
                    root,
                    add(root, [side * 0.03, 0.25, -0.04]),
                    0.065,
                    0.04,
                    bone,
                    5,
                );
            }
            Species::Elephant => {
                let tusk = [0.09 + side * skull * 0.6, 0.2, head_z + 0.27];
                g.beam(
                    tusk,
                    add(tusk, [side * 0.14, 0.05, 0.8]),
                    0.12,
                    0.025,
                    light,
                    7,
                );
            }
            Species::Gazelle => {
                let mid = add(root, [side * 0.10, 0.24, -0.24]);
                g.beam(root, mid, 0.055, 0.04, dark, 5);
                g.beam(
                    mid,
                    add(root, [side * 0.15, 0.32, -0.56]),
                    0.04,
                    0.01,
                    dark,
                    5,
                );
            }
            Species::Buffalo => {
                let mid = add(root, [side * 0.43, -0.04, -0.03]);
                g.beam(root, mid, 0.13, 0.07, bone, 5);
                g.beam(
                    mid,
                    add(mid, [side * 0.13, 0.23, 0.04]),
                    0.07,
                    0.009,
                    light,
                    5,
                );
            }
            Species::Warthog => {
                let root = [0.09 + side * skull * 0.72, 0.12, head_z + 0.33];
                g.beam(
                    root,
                    add(root, [side * 0.1, 0.22, 0.1]),
                    0.065,
                    0.009,
                    light,
                    5,
                );
            }
            _ => {}
        }
    }
    g.beam(
        [0., spine_y, -length],
        [0.20, 0.13, -length - 0.55],
        0.045,
        0.015,
        bone,
        4,
    );
    ground_body(g, start, p, false);
}

fn rest_on_side(vertices: &mut [f32], p: &Pose, angle: f32) {
    let (sin, cos) = angle.sin_cos();
    let (sy, cy) = p.yaw.sin_cos();
    let ground = height(p.pos);
    let pivot = ground + 0.82;
    let mut low = f32::MAX;
    for v in vertices.chunks_exact_mut(3) {
        let side = (v[0] - p.pos.x) * cy - (v[2] - p.pos.z) * sy;
        let up = v[1] - pivot;
        let shift = side * (cos - 1.) + up * sin;
        v[0] += shift * cy;
        v[2] -= shift * sy;
        v[1] = pivot + up * cos - side * sin;
        low = low.min(v[1]);
    }
    for v in vertices.chunks_exact_mut(3) {
        v[1] += height(V2::new(v[0], v[2])) - low + 0.018;
    }
}
pub fn animal(g: &mut Geometry, p: &Pose, species: Species) {
    if p.dead {
        carcass(g, p, species);
        return;
    }
    if matches!(species, Species::Rival | Species::Nomad) {
        lion(g, p, species == Species::Rival, 2);
        return;
    }
    let start = g.vertices.len();
    animal_mesh(g, p, species);
    ground_body(g, start, p, false);
}

/// 花纹与身体共用一层曲面，避免贴在皮肤上的薄网格争夺深度。
fn marked_body(
    g: &mut Geometry,
    p: &Pose,
    species: Species,
    fur: u32,
    body_y: f32,
    width: f32,
    length: f32,
) {
    if species == Species::Hyena && p.detail == 0 {
        g.smooth_ellipsoid([0., body_y, 0.], [width, 0.49, length], fur, 4, 8);
        return;
    }
    let mut stations = vec![-length, length];
    if species == Species::Zebra {
        for i in 0..7 {
            let center = -0.7 + i as f32 * 0.22;
            stations.extend([-0.070, -0.040, 0.040, 0.070].map(|d| center + d));
        }
    } else {
        stations.extend((1..22).map(|i| -length + 2. * length * i as f32 / 22.));
    }
    stations.sort_by(f32::total_cmp);
    let sides = if species == Species::Zebra { 8 } else { 16 };
    let contrast = [0.45, 0.8, 1.][p.detail.min(2) as usize];
    let point = |z: f32, i: usize| {
        let radius = (1. - (z / length).powi(2)).max(0.).sqrt();
        let (s, c) = (i as f32 * std::f32::consts::TAU / sides as f32).sin_cos();
        [s * width * radius, body_y + c * 0.49 * radius, z]
    };
    let normal = |v: [f32; 3]| {
        [
            v[0] / (width * width),
            (v[1] - body_y) / (0.49 * 0.49),
            v[2] / (length * length),
        ]
    };
    let color = |v: [f32; 3]| {
        if species == Species::Zebra {
            let stripe = (0..7)
                .map(|i| {
                    let distance = (v[2] - (-0.7 + i as f32 * 0.22)).abs();
                    ((0.070 - distance) / 0.030).clamp(0., 1.)
                })
                .fold(0., f32::max);
            blend(fur, 0x3f4039, stripe * contrast)
        } else {
            let spot = (0..12)
                .filter(|i| (v[0] < 0.) == (i % 2 == 0))
                .map(|i| {
                    let y = body_y + (i as f32 * 1.9).sin() * 0.21;
                    let z = (i / 2) as f32 * 0.23 - 0.65;
                    let radius = ((v[1] - y) / 0.13).powi(2) + ((v[2] - z) / 0.13).powi(2);
                    let t = ((1. - radius) / 0.65).clamp(0., 1.);
                    t * t * (3. - 2. * t)
                })
                .fold(0., f32::max);
            blend(fur, 0x544e39, spot * contrast)
        }
    };
    for pair in stations.windows(2) {
        for i in 0..sides {
            let [a, b, c, d] = [
                point(pair[0], i),
                point(pair[0], (i + 1) % sides),
                point(pair[1], (i + 1) % sides),
                point(pair[1], i),
            ];
            g.shaded_tri(
                [a, c, b],
                [normal(a), normal(c), normal(b)],
                [color(a), color(c), color(b)],
            );
            g.shaded_tri(
                [a, d, c],
                [normal(a), normal(d), normal(c)],
                [color(a), color(d), color(c)],
            );
        }
    }
}

#[cfg(test)]
mod marked_body_tests {
    use super::*;

    #[test]
    fn markings_share_the_body_surface_and_keep_outward_winding() {
        for (species, fur, length, budget) in [
            (Species::Zebra, 0xe0d8b9, 0.92, 512),
            (Species::Hyena, 0x9d8760, 0.87, 736),
        ] {
            let mut g = Geometry::default();
            marked_body(
                &mut g,
                &Pose::still(V2::default(), 0., 1.),
                species,
                fur,
                1.26,
                0.49,
                length,
            );
            assert!(g.vertices.len() / 9 <= budget);
            let mut shared = std::collections::HashMap::new();
            for (v, c) in g.vertices.chunks_exact(3).zip(g.colors.chunks_exact(4)) {
                let radius = (v[0] / 0.49).powi(2)
                    + ((v[1] - 1.26) / 0.49).powi(2)
                    + (v[2] / length).powi(2);
                assert!((radius - 1.).abs() < 0.00001, "花纹必须位于同一层身体曲面");
                let key: [u32; 3] = std::array::from_fn(|i| v[i].to_bits());
                if let Some(previous) = shared.insert(key, c) {
                    assert_eq!(previous, c, "花纹共享边缘必须保持颜色连续");
                }
            }
            for face in g.vertices.chunks_exact(9) {
                let a: [f32; 3] = face[0..3].try_into().unwrap();
                let b: [f32; 3] = face[3..6].try_into().unwrap();
                let c: [f32; 3] = face[6..9].try_into().unwrap();
                let u = std::array::from_fn::<_, 3, _>(|i| b[i] - a[i]);
                let v = std::array::from_fn::<_, 3, _>(|i| c[i] - a[i]);
                let n = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                let center = [
                    a[0] + b[0] + c[0],
                    a[1] + b[1] + c[1] - 3. * 1.26,
                    a[2] + b[2] + c[2],
                ];
                assert!(n.iter().zip(center).map(|(n, c)| n * c).sum::<f32>() >= -0.000001);
            }
            let range = g
                .colors
                .chunks_exact(4)
                .map(|c| c[0])
                .fold((255, 0), |(lo, hi), c| (lo.min(c), hi.max(c)));
            assert!(range.1 - range.0 > 50, "动物的识别花纹必须保留");
        }
        let mut far = Pose::still(V2::default(), 0., 1.);
        far.detail = 0;
        let mut g = Geometry::default();
        marked_body(&mut g, &far, Species::Hyena, 0x9d8760, 1.26, 0.49, 0.87);
        assert_eq!(g.vertices.len() / 9, 64, "远景鬣狗保留轻量轮廓");
    }
}

fn animal_mesh(g: &mut Geometry, p: &Pose, species: Species) {
    setup(g, p);
    if species.large() {
        large_animal(g, p, species);
        return;
    }
    let (fur, body_y, body_l, head_y) = match species {
        Species::Gazelle => (0xbf8750, 1.08, 0.79, 1.82),
        Species::Zebra => (0xe0d8b9, 1.26, 0.92, 1.98),
        Species::Warthog => (0x886852, 0.64, 0.84, 0.8),
        Species::Buffalo => (0x55504a, 1.1, 1.02, 1.34),
        _ => (0x9d8760, 0.89, 0.87, 1.22),
    };
    let stride = if p.speed > 0.1 { p.speed * 0.07 } else { 0. };
    let width = if species == Species::Gazelle {
        0.32
    } else {
        0.49
    };
    if matches!(species, Species::Zebra | Species::Hyena) {
        marked_body(g, p, species, fur, body_y, width, body_l);
    } else {
        g.smooth_ellipsoid(
            [0., body_y, 0.],
            [
                width,
                if species == Species::Warthog {
                    0.4
                } else {
                    0.49
                },
                body_l,
            ],
            fur,
            4,
            8,
        );
    }
    if species == Species::Gazelle {
        g.blob([0., body_y - 0.22, 0.], [0.29, 0.22, 0.65], 0xeadaba);
        g.beam([0., 1.17, 0.5], [0., 1.76, 0.85], 0.21, 0.13, fur, 6);
    } else if species == Species::Zebra {
        g.beam([0., 1.32, 0.57], [0., 1.99, 0.88], 0.31, 0.21, fur, 6);
        g.beam([0., 1.53, 0.45], [0., 2.15, 0.74], 0.09, 0.12, 0x393b33, 5);
    } else if species == Species::Hyena {
        g.beam([0., 1.22, -0.4], [0., 1.31, 0.51], 0.13, 0.18, 0x564c37, 5);
    }
    let thrust = savanna_pride::game::bite_arc(p.attack).0;
    let elapsed = savanna_pride::game::BITE_CYCLE - p.attack;
    let gape = if species == Species::Hyena && p.attack > 0. {
        (elapsed / 0.08).clamp(0., 1.)
            * ((savanna_pride::game::BITE_CONTACT - elapsed) / 0.055).clamp(0., 1.)
    } else {
        0.
    };
    let lowered = if p.dead {
        0.18
    } else if p.stalk {
        0.22
    } else if species.predator() {
        thrust * 0.12
    } else {
        // Horns and tusks start low and lift through contact.
        thrust * (0.30 - 0.48 * ((elapsed - 0.12) / 0.10).clamp(0., 1.))
    };
    let head = [0., head_y - lowered, 0.94 + thrust * 0.34];
    if species.dangerous() {
        g.beam(
            [0., body_y + 0.10, body_l * 0.52],
            add(head, [0., -0.07, -0.12]),
            width * 0.72,
            width * 0.52,
            fur,
            7,
        );
    }
    g.blob(head, [width * 0.73, 0.3, 0.39], fur);
    g.blob(
        add(head, [0., -0.09, 0.29]),
        [width * 0.7, 0.2, 0.25],
        blend(fur, 0x362e2b, 0.25),
    );
    if species == Species::Hyena {
        g.beam(
            add(head, [0., -0.14, 0.03]),
            add(head, [0., -0.20 - gape * 0.20, 0.44 - gape * 0.08]),
            0.18,
            0.11,
            blend(fur, 0x362e2b, 0.38),
            7,
        );
    }
    for side in [-1., 1.] {
        g.blob(
            add(head, [side * width * 0.72, 0.03, 0.2]),
            [0.053, if p.dead { 0.014 } else { 0.06 }, 0.047],
            0x282827,
        );
        g.blob(
            add(head, [side * width * 0.72, 0.28, -0.12]),
            [
                0.11,
                if species == Species::Gazelle {
                    0.22
                } else {
                    0.14
                },
                0.06,
            ],
            fur,
        );
        if species == Species::Gazelle {
            g.beam(
                add(head, [side * 0.15, 0.24, 0.]),
                add(head, [side * 0.22, 0.87, -0.23]),
                0.065,
                0.014,
                0x463e31,
                5,
            );
        }
        if species == Species::Buffalo {
            let root = add(head, [side * 0.26, 0.14, -0.03]);
            let bend = add(head, [side * 0.64, 0.08, 0.03]);
            g.beam(root, bend, 0.14, 0.09, 0xd3c7a2, 6);
            g.beam(
                bend,
                add(head, [side * 0.78, 0.45, 0.03]),
                0.09,
                0.005,
                0xd3c7a2,
                6,
            );
        }
        if species == Species::Warthog {
            g.beam(
                add(head, [side * 0.22, -0.17, 0.22]),
                add(head, [side * 0.32, 0.1, 0.52]),
                0.09,
                0.005,
                0xead7a9,
                6,
            );
        }
    }
    for (x, z, offset) in [
        (-width * 0.7, 0.55, 0.),
        (width * 0.7, 0.55, 3.14),
        (-width * 0.7, -0.6, 3.14),
        (width * 0.7, -0.6, 0.),
    ] {
        let gait = (p.phase + offset).sin() * stride;
        let knee = if p.dead {
            [
                x * 1.12,
                body_y * 0.53,
                z + if z > 0. { -0.23 } else { 0.20 },
            ]
        } else {
            [x, body_y * 0.48 + gait.max(0.) * 0.3, z - gait * 0.3]
        };
        let foot = if p.dead {
            [
                x * 1.28,
                body_y * 0.30,
                z + if z > 0. { -0.48 } else { 0.05 },
            ]
        } else {
            [
                x,
                0.12 + gait.max(0.) * 0.6 + p.jump * 0.25,
                z + gait
                    + if z > 0. {
                        thrust * 0.38
                    } else {
                        -p.jump * 0.42
                    },
            ]
        };
        g.beam([x, body_y - 0.16, z], knee, 0.12, 0.07, fur, 5);
        g.beam(knee, foot, 0.07, 0.055, fur, 5);
        g.blob(foot, [0.1, 0.1, 0.16], 0x473e32);
    }
    g.beam(
        [0., body_y, -body_l],
        [0.16, body_y - 0.5, -body_l - 0.45],
        0.07,
        0.04,
        fur,
        5,
    );
}

/// Broad patches are vertex colors on the skin, with no overlay surfaces.
fn giraffe_skin(g: &mut Geometry, center: [f32; 3], scale: [f32; 3], detail: u8) {
    let rings = if detail == 0 { 6 } else { 24 };
    let slices = if detail == 0 { 8 } else { 24 };
    let point = |j: usize, i: usize| {
        let (s, c) = (-std::f32::consts::FRAC_PI_2
            + std::f32::consts::PI * j as f32 / rings as f32)
            .sin_cos();
        let (u, v) = (std::f32::consts::TAU * i as f32 / slices as f32).sin_cos();
        add(center, [c * u * scale[0], s * scale[1], c * v * scale[2]])
    };
    let normal = |v: [f32; 3]| std::array::from_fn(|i| (v[i] - center[i]) / scale[i].powi(2));
    let color = |v: [f32; 3]| {
        let row = (v[1] / 0.57).floor();
        let y = v[1] / 0.57 - row - 0.5;
        let z = (v[2] / 0.58 + row * 0.5).rem_euclid(1.) - 0.5;
        let t = ((0.38 - y.abs().max(z.abs())) / 0.18).clamp(0., 1.);
        blend(
            0xd0b376,
            0x96643e,
            t * if detail == 0 { 0.45 } else { 0.85 },
        )
    };
    for j in 0..rings {
        for i in 0..slices {
            let [a, b, c, d] = [
                point(j, i),
                point(j + 1, i),
                point(j + 1, i + 1),
                point(j, i + 1),
            ];
            for tri in [[a, d, c], [a, c, b]] {
                g.shaded_tri(tri, tri.map(normal), tri.map(color));
            }
        }
    }
}

fn large_animal(g: &mut Geometry, p: &Pose, species: Species) {
    let elephant = species == Species::Elephant;
    let fur = if elephant { 0x918b7d } else { 0xc5a168 };
    let body_y = if elephant { 2.0 } else { 2.5 };
    let width = if elephant { 1.05 } else { 0.72 };
    let sides = if p.detail == 0 { 6 } else { 10 };
    let kick = if p.dead {
        0.
    } else {
        (p.attack * 5.).sin().max(0.)
    };
    if elephant {
        g.smooth_ellipsoid([0., body_y, 0.], [width, 1.05, 1.65], fur, 8, sides);
        g.smooth_ellipsoid([0., 2.2, 1.5], [0.74, 0.83, 0.75], fur, 6, sides);
        for side in [-1., 1.] {
            g.smooth_ellipsoid(
                [side * 0.86, 2.3, 1.3],
                [0.24, 0.75, 0.59],
                blend(fur, 0x615e56, 0.2),
                6,
                sides,
            );
            g.beam(
                [side * 0.42, 1.9, 2.0],
                [side * 0.48, 1.5, 2.75],
                0.13,
                0.03,
                0xe5dcc0,
                sides,
            );
        }
        let sway = if p.dead {
            0.3
        } else {
            (p.phase * 0.7).sin() * 0.12
        };
        let trunk = [
            [0., 2.15, 2.03],
            [sway, 1.35, 2.35],
            [sway * 1.5, 0.55 + kick * 0.4, 2.55],
            [0., 0.4 + kick * 0.7, 2.9],
        ];
        for (i, pair) in trunk.windows(2).enumerate() {
            g.beam(
                pair[0],
                pair[1],
                0.24 - i as f32 * 0.04,
                0.20 - i as f32 * 0.04,
                fur,
                sides,
            );
        }
    } else {
        giraffe_skin(g, [0., body_y, 0.], [width, 0.68, 1.65], p.detail);
        // Sloping long neck, small head and blunt ossicones.
        giraffe_skin(g, [0., 3.6, 1.25], [0.33, 1.45, 0.43], p.detail);
        g.smooth_ellipsoid([0., 4.93, 1.52], [0.3, 0.32, 0.53], fur, 6, sides);
        g.smooth_ellipsoid([0., 4.8, 1.98], [0.26, 0.19, 0.32], 0xb49465, 4, sides);
        for side in [-1., 1.] {
            g.beam(
                [side * 0.17, 5.12, 1.4],
                [side * 0.19, 5.48, 1.38],
                0.075,
                0.055,
                0x77553c,
                sides,
            );
            g.smooth_ellipsoid([side * 0.38, 5.03, 1.4], [0.24, 0.10, 0.16], fur, 4, sides);
        }
    }
    for side in [-1., 1.] {
        let head_y = if elephant { 2.38 } else { 4.98 };
        let head_z = if elephant { 1.94 } else { 1.72 };
        g.smooth_ellipsoid(
            [side * if elephant { 0.58 } else { 0.27 }, head_y, head_z],
            [0.065, if p.dead { 0.018 } else { 0.065 }, 0.055],
            0x302e27,
            4,
            6,
        );
        for front in [false, true] {
            let z = if front { 1.05 } else { -1.07 };
            let phase = p.phase
                + if (side > 0.) == front {
                    0.
                } else {
                    std::f32::consts::PI
                };
            let stride = if p.dead {
                0.
            } else {
                phase.sin() * (p.speed * 0.09).min(0.5)
            };
            let lift = if p.dead {
                0.
            } else {
                phase.cos().max(0.) * (p.speed * 0.05).min(0.25)
            };
            let radius = if elephant { 0.32 } else { 0.14 };
            let x = side * width * 0.72;
            let knee = [x, body_y * 0.47, z + stride * 0.5];
            let foot = [
                x,
                0.18 + lift + if front { kick * 0.35 } else { 0. },
                z + stride,
            ];
            g.beam(
                [x, body_y - 0.15, z],
                knee,
                radius * 1.3,
                radius,
                fur,
                sides,
            );
            g.beam(knee, foot, radius, radius * 0.75, fur, sides);
            g.smooth_ellipsoid(
                foot,
                [radius, 0.17, radius * 1.25],
                blend(fur, 0x3e3930, 0.45),
                4,
                sides,
            );
        }
    }
    let tail = [
        (0., body_y, -1.52),
        (0.1, body_y * 0.6, -1.8),
        (0.15, body_y * 0.4, -1.92),
    ];
    for pair in tail.windows(2) {
        g.beam(
            [pair[0].0, pair[0].1, pair[0].2],
            [pair[1].0, pair[1].1, pair[1].2],
            0.06,
            0.045,
            fur,
            6,
        );
    }
    g.smooth_ellipsoid(
        [0.15, body_y * 0.4, -1.92],
        [0.1, 0.18, 0.1],
        0x554739,
        4,
        6,
    );
}

#[cfg(test)]
mod large_animal_tests {
    use super::*;

    #[test]
    fn large_animal_poses_remains_and_lods_are_finite_and_bounded() {
        for species in [Species::Giraffe, Species::Elephant] {
            for detail in 0..=2 {
                for frame in 0..24 {
                    let mut p = Pose::still(V2::default(), 0.3, 1.);
                    p.detail = detail;
                    p.phase = frame as f32 * 0.26;
                    p.speed = species.speed();
                    p.attack = frame as f32 / 30.;
                    let mut g = Geometry::default();
                    animal(&mut g, &p, species);
                    assert!(g.vertices.iter().all(|v| v.is_finite()));
                    assert!(g.vertices.len() / 9 < 4000);
                    let peak = g
                        .vertices
                        .chunks_exact(3)
                        .map(|v| v[1] - height(p.pos))
                        .fold(0., f32::max);
                    assert!(peak > 2.5 && peak < 6.5, "{species:?} {peak}");
                    g.clear();
                    p.dead = true;
                    animal(&mut g, &p, species);
                    assert!(g.vertices.iter().all(|v| v.is_finite()));
                    g.clear();
                    skeleton(&mut g, &p, species);
                    assert!(g.vertices.iter().all(|v| v.is_finite()));
                }
            }
        }
    }
}
