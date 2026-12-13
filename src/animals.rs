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
    if p.dead {
        g.transform.pos[1] -= 0.65;
    }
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

pub fn carcass(g: &mut Geometry, p: &Pose) {
    let start = g.vertices.len();
    animal_mesh(g, p, Species::Zebra);
    rest_on_side(&mut g.vertices[start..], p, std::f32::consts::FRAC_PI_2);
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
    if matches!(species, Species::Rival | Species::Nomad) {
        lion(g, p, species == Species::Rival, 2);
        return;
    }
    let start = g.vertices.len();
    animal_mesh(g, p, species);
    ground_body(g, start, p, false);
}
fn animal_mesh(g: &mut Geometry, p: &Pose, species: Species) {
    setup(g, p);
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
    g.ellipsoid(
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
    if species == Species::Gazelle {
        g.blob([0., body_y - 0.22, 0.], [0.29, 0.22, 0.65], 0xeadaba);
        g.beam([0., 1.17, 0.5], [0., 1.76, 0.85], 0.21, 0.13, fur, 6);
    } else if species == Species::Zebra {
        g.beam([0., 1.32, 0.57], [0., 1.99, 0.88], 0.31, 0.21, fur, 6);
        for i in 0..7 {
            let z = -0.7 + i as f32 * 0.22;
            g.ellipsoid(
                [0., body_y + 0.005, z],
                [width + 0.012, 0.495, 0.055],
                0x3f4039,
                4,
                8,
            );
        }
        g.beam([0., 1.53, 0.45], [0., 2.15, 0.74], 0.09, 0.12, 0x393b33, 5);
    } else if species == Species::Hyena {
        if p.detail >= 1 {
            for i in 0..12 {
                let side = if i % 2 == 0 { -1. } else { 1. };
                g.blob(
                    [
                        side * 0.455,
                        body_y + (i as f32 * 1.9).sin() * 0.21,
                        (i / 2) as f32 * 0.23 - 0.65,
                    ],
                    [0.028, 0.07, 0.07],
                    0x544e39,
                );
            }
        }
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
    let lowered = if p.stalk {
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
            [0.053, 0.06, 0.047],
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
        let knee = [x, body_y * 0.48 + gait.max(0.) * 0.3, z - gait * 0.3];
        let foot = [
            x,
            0.12 + gait.max(0.) * 0.6 + p.jump * 0.25,
            z + gait
                + if z > 0. {
                    thrust * 0.38
                } else {
                    -p.jump * 0.42
                },
        ];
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
