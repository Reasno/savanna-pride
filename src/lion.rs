//! Sculpted big-cat anatomy. Local +Z is forward; all poses share this mesh.
use crate::{
    animals::{JumpPose, Pose},
    geometry::{Geometry, P, add, blend},
};
use std::f32::consts::{PI, TAU};

fn mix(a: P, b: P, t: f32) -> P {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}
fn sub(a: P, b: P) -> P {
    std::array::from_fn(|i| a[i] - b[i])
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn normal(a: P) -> P {
    let length = a.iter().map(|x| x * x).sum::<f32>().sqrt().max(0.00001);
    a.map(|x| x / length)
}
fn outward_triangle(g: &mut Geometry, a: P, b: P, c: P, inside: P, color: u32) {
    let n = cross(sub(b, a), sub(c, a));
    let toward_face = sub(mix(mix(a, b, 0.5), c, 1. / 3.), inside);
    if n.iter().zip(toward_face).map(|(a, b)| a * b).sum::<f32>() < 0. {
        g.tri(a, c, b, color);
    } else {
        g.tri(a, b, c, color);
    }
}

/// A closed loft, with connected rings and shared surface normals.
fn loft(
    g: &mut Geometry,
    rings: usize,
    sides: usize,
    point: impl Fn(usize, f32) -> P,
    color: impl Fn(usize, f32) -> u32,
    smooth: bool,
) {
    loft_surface(
        g,
        rings,
        sides,
        point,
        color,
        if smooth {
            LoftShading::Smooth
        } else {
            LoftShading::Facets
        },
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LoftShading {
    Facets,
    Smooth,
    Blended,
}

fn loft_surface(
    g: &mut Geometry,
    rings: usize,
    sides: usize,
    point: impl Fn(usize, f32) -> P,
    color: impl Fn(usize, f32) -> u32,
    shading: LoftShading,
) {
    // The ring vertices and normals are shared by adjacent triangles.
    // Keep this bounded scratch storage on the stack for per-frame poses.
    let mut vertices = [[0.; 3]; 224];
    let mut normals = [[0.; 3]; 224];
    let mut colors = [0; 224];
    assert!(rings * sides <= vertices.len());
    for j in 0..rings {
        for i in 0..sides {
            let index = j * sides + i;
            vertices[index] = point(j, TAU * i as f32 / sides as f32);
            if shading == LoftShading::Blended {
                colors[index] = color(j, TAU * i as f32 / sides as f32);
                continue;
            }
            if shading == LoftShading::Facets {
                continue;
            }
            let a = TAU * i as f32 / sides as f32;
            normals[index] = cross(
                sub(
                    point((j + 1).min(rings - 1), a),
                    point(j.saturating_sub(1), a),
                ),
                sub(point(j, a + 0.02), point(j, a - 0.02)),
            );
        }
    }
    if shading == LoftShading::Blended {
        for j in 0..rings {
            for i in 0..sides {
                normals[j * sides + i] = cross(
                    sub(
                        vertices[(j + 1).min(rings - 1) * sides + i],
                        vertices[j.saturating_sub(1) * sides + i],
                    ),
                    sub(
                        vertices[j * sides + (i + 1) % sides],
                        vertices[j * sides + (i + sides - 1) % sides],
                    ),
                );
            }
        }
    }
    let vertex = |j: usize, i: usize| vertices[j * sides + i % sides];
    let norm = |j: usize, i: usize| normals[j * sides + i % sides];
    let tint = |j: usize, i: usize| colors[j * sides + i % sides];
    for j in 0..rings - 1 {
        for i in 0..sides {
            let a = vertex(j, i);
            let b = vertex(j, i + 1);
            let c = vertex(j + 1, i + 1);
            let d = vertex(j + 1, i);
            if shading == LoftShading::Blended {
                let (ca, cb, cc, cd) = (
                    tint(j, i),
                    tint(j, i + 1),
                    tint(j + 1, i + 1),
                    tint(j + 1, i),
                );
                let (na, nb, nc, nd) = (
                    norm(j, i),
                    norm(j, i + 1),
                    norm(j + 1, i + 1),
                    norm(j + 1, i),
                );
                g.shaded_tri([a, c, b], [na, nc, nb], [ca, cc, cb]);
                g.shaded_tri([a, d, c], [na, nd, nc], [ca, cd, cc]);
            } else if shading == LoftShading::Smooth {
                // 色彩与法线都在共享顶点取样，避免相邻面的色带随动作跳变。
                let ca = color(j, i as f32 * TAU / sides as f32);
                let cb = color(j, ((i + 1) % sides) as f32 * TAU / sides as f32);
                let cc = color(j + 1, ((i + 1) % sides) as f32 * TAU / sides as f32);
                let cd = color(j + 1, i as f32 * TAU / sides as f32);
                let na = norm(j, i);
                let nb = norm(j, i + 1);
                let nc = norm(j + 1, i + 1);
                let nd = norm(j + 1, i);
                g.shaded_tri([a, c, b], [na, nc, nb], [ca, cc, cb]);
                g.shaded_tri([a, d, c], [na, nd, nc], [ca, cd, cc]);
            } else {
                g.quad(a, d, c, b, color(j, (i as f32 + 0.5) * TAU / sides as f32));
            }
        }
    }
    for (j, reverse) in [(0, true), (rings - 1, false)] {
        let center = (0..sides)
            .map(|i| vertex(j, i))
            .fold([0.; 3], add)
            .map(|x| x / sides as f32);
        for i in 0..sides {
            let (a, b) = (vertex(j, i), vertex(j, i + 1));
            if reverse {
                g.tri(center, a, b, color(j, 0.));
            } else {
                g.tri(center, b, a, color(j, 0.));
            }
        }
    }
}

/// A narrow, solid fur lock with a raised central ridge and a swept tip.
fn lock(g: &mut Geometry, root: P, tip: P, width: P, raised: P, color: u32) {
    let left = add(root, width);
    let right = sub(root, width);
    let shoulder = mix(root, tip, 0.48);
    let a = add(shoulder, width.map(|x| x * 0.72));
    let b = sub(shoulder, width.map(|x| x * 0.72));
    let ridge = add(shoulder, raised);
    let inside = mix(shoulder, ridge, 0.25);
    outward_triangle(g, left, a, ridge, inside, color);
    outward_triangle(g, a, tip, ridge, inside, color);
    outward_triangle(g, tip, b, ridge, inside, blend(color, 0x3c261e, 0.08));
    outward_triangle(g, b, right, ridge, inside, blend(color, 0xf0bd7b, 0.07));
    outward_triangle(g, right, left, ridge, inside, color);
    // A closed underside retains the silhouette from behind and during roar.
    outward_triangle(g, left, right, tip, inside, blend(color, 0x35251d, 0.18));
    outward_triangle(g, left, tip, a, inside, color);
    outward_triangle(g, tip, right, b, inside, color);
}

struct Head {
    pivot: P,
    pitch: f32,
    sway: f32,
}
impl Head {
    fn point(&self, v: P) -> P {
        let (s, c) = self.pitch.sin_cos();
        add(
            self.pivot,
            [v[0] + self.sway, v[1] * c + v[2] * s, v[2] * c - v[1] * s],
        )
    }
}

// z, center height, half width, upper radius, lower radius.
const TRUNK: [[f32; 5]; 8] = [
    [-1.28, 1.18, 0.10, 0.17, 0.18],
    [-1.08, 1.20, 0.37, 0.41, 0.43],
    [-0.72, 1.22, 0.44, 0.43, 0.44],
    [-0.30, 1.23, 0.40, 0.43, 0.39],
    [0.15, 1.22, 0.48, 0.48, 0.52],
    [0.54, 1.27, 0.50, 0.48, 0.61],
    [0.83, 1.46, 0.36, 0.46, 0.46],
    [1.00, 1.73, 0.28, 0.31, 0.30],
];
const SKULL: [[f32; 5]; 6] = [
    [-0.22, 0.00, 0.23, 0.29, 0.25],
    [0.00, 0.035, 0.32, 0.35, 0.32],
    [0.24, 0.015, 0.34, 0.32, 0.30],
    [0.43, -0.025, 0.265, 0.24, 0.23],
    [0.62, -0.13, 0.18, 0.145, 0.145],
    [0.76, -0.175, 0.16, 0.085, 0.09],
];

fn section_point([z, y, width, top, bottom]: [f32; 5], a: f32) -> P {
    let (sin, cos) = a.sin_cos();
    [
        sin * width,
        y + cos * if cos > 0. { top } else { bottom },
        z,
    ]
}

// Body: vertical flex, spine pitch, head pitch, tail lift.
// Paws: lift and forward reach relative to the standing contact points.
#[derive(Clone, Copy, Default)]
struct JumpForm {
    body: [f32; 4],
    fore: [f32; 2],
    hind: [f32; 2],
}
impl JumpForm {
    const fn new(body: [f32; 4], fore: [f32; 2], hind: [f32; 2]) -> Self {
        Self { body, fore, hind }
    }

    fn blend(self, other: Self, amount: f32) -> Self {
        fn lerp<const N: usize>(a: [f32; N], b: [f32; N], t: f32) -> [f32; N] {
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
        }
        Self {
            body: lerp(self.body, other.body, amount),
            fore: lerp(self.fore, other.fore, amount),
            hind: lerp(self.hind, other.hind, amount),
        }
    }

    fn sample(keys: &[(f32, Self)], progress: f32) -> Self {
        for key in keys.windows(2) {
            let [(start, a), (end, b)] = [key[0], key[1]];
            if progress <= end {
                return a.blend(b, smooth((progress - start) / (end - start)));
            }
        }
        keys[keys.len() - 1].1
    }
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// One stride drives the shoulders, planted paws, spine and trailing tail.
// All deformation is evaluated from the pose, including after loading a save.
struct Stride {
    phase: f32,
    run: f32,
    weight: f32,
}
impl Stride {
    fn cycle(&self, side: f32, front: bool) -> f32 {
        (self.phase
            + if side < 0. { PI } else { 0. }
            + if front {
                0.
            } else {
                PI * (1. - self.run * 0.68)
            })
        .rem_euclid(TAU)
            / TAU
    }

    fn paw(&self, side: f32, front: bool) -> (f32, f32, f32) {
        let cycle = self.cycle(side, front);
        let stance = 0.62;
        let (reach, lift) = if cycle < stance {
            (1. - cycle / stance * 2., 0.)
        } else {
            let t = (cycle - stance) / (1. - stance);
            (
                -1. + smooth(t) * 2.,
                (t * PI).sin().powi(2) * (0.18 + self.run * 0.16),
            )
        };
        // Load builds after contact, compressing joints while the paw stays planted.
        let load = if cycle < 0.16 {
            (cycle / 0.16 * PI).sin().powi(2)
        } else {
            0.
        };
        (reach * self.weight, lift * self.weight, load * self.weight)
    }

    fn shoulder(&self, side: f32) -> (f32, f32) {
        let (reach, lift, load) = self.paw(side, true);
        (
            reach * 0.09,
            lift * 0.20 - load * (0.025 + self.run * 0.018),
        )
    }

    fn spine(&self, z: f32) -> f32 {
        let front = ((z + 1.28) / 2.28).clamp(0., 1.);
        (self.phase * 2. - front * 1.1).sin() * (0.012 + self.run * 0.035) * self.weight
    }

    fn sway(&self, z: f32) -> f32 {
        (self.phase - (z + 1.28) * 0.65).sin() * (0.012 + self.run * 0.018) * self.weight
    }
}

const CONTACT: JumpForm = JumpForm::new([-0.045, -0.09, -0.04, 0.1], [0., 0.25], [0.025, 0.05]);
const AIR_KEYS: [(f32, JumpForm); 5] = [
    (
        0.,
        JumpForm::new([-0.14, 0.025, 0.02, 0.12], [0., -0.17], [0., 0.06]),
    ),
    (
        0.18,
        JumpForm::new([0.015, 0.17, 0.04, 0.30], [0.33, -0.26], [0.03, -0.39]),
    ),
    (
        0.43,
        JumpForm::new([0.07, 0.06, 0.015, 0.47], [0.42, -0.32], [0.38, 0.33]),
    ),
    (
        0.73,
        JumpForm::new([0.025, -0.11, -0.055, 0.27], [0.19, 0.56], [0.31, 0.24]),
    ),
    (1., CONTACT),
];
const LAND_KEYS: [(f32, JumpForm); 3] = [
    (0., CONTACT),
    (
        0.28,
        JumpForm::new([-0.2, -0.075, -0.105, -0.11], [0., 0.18], [0., 0.09]),
    ),
    (1., JumpForm::new([0.; 4], [0.; 2], [0.; 2])),
];

pub fn draw(g: &mut Geometry, p: &Pose, male: bool, coat: u32) {
    let fur = match coat {
        1 => 0xdabe83,
        2 => 0xad804c,
        _ => 0xd7aa6b,
    };
    let mane = match coat {
        1 => 0x956034,
        2 => 0x48352a,
        _ => 0x80502c,
    };
    let cream = 0xe4cd9f;
    let moving = p.speed > 0.2;
    let run = ((p.speed - 4.5) / 3.3).clamp(0., 1.);
    use savanna_pride::game::{BITE_CONTACT, BITE_CYCLE};
    let elapsed = (BITE_CYCLE - p.attack).max(0.);
    let (form, blend_in) = match p.jump_pose {
        JumpPose::None => (JumpForm::default(), 0.),
        JumpPose::Airborne(t) => (JumpForm::sample(&AIR_KEYS, t), smooth(t / 0.075)),
        JumpPose::Landing(t) => (
            JumpForm::sample(&LAND_KEYS, t),
            1. - smooth((t - 0.23) / 0.77),
        ),
    };
    // A bite that follows a dodge in mid-air takes over without snapping.
    let jump_blend = blend_in
        * if p.attack > 0. {
            1. - smooth(elapsed / 0.10)
        } else {
            1.
        };
    let walk = 1. - jump_blend;
    let [spring, pitch, head_tilt, tail_lift] = form.body.map(|v| v * jump_blend);
    let crouch = if p.stalk { 0.27 * walk } else { 0. };
    let ramp = |from: f32, to: f32| {
        let t = ((elapsed - from) / (to - from)).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    let drive = ramp(0., BITE_CONTACT);
    let strike = drive * (1. - ramp(0.24, 0.46));
    let gape = (0.18 + 0.82 * ramp(0., 0.10)) * (1. - ramp(0.13, BITE_CONTACT));
    let tug = ramp(BITE_CONTACT, 0.26) * (1. - ramp(0.27, 0.43));
    let push = ramp(0.02, 0.08) * (1. - ramp(0.10, BITE_CONTACT));
    let tuck = ramp(0.23, 0.31) * (1. - ramp(0.31, 0.46));
    let breath = if moving {
        (p.phase * 4.4).cos() * (0.018 + run * 0.042)
    } else {
        (p.phase * 1.7).sin() * 0.012
    };
    let stride = Stride {
        phase: p.phase * 2.2,
        run,
        weight: smooth((p.speed - 0.2) / 0.6) * walk * (1. - strike),
    };
    let body_y = -crouch + breath * walk - strike * 0.055 + spring;
    let spine = |z: f32| body_y + pitch * z + stride.spine(z);
    let sides = if p.detail >= 2 { 12 } else { 10 };
    let head = Head {
        pivot: [
            stride.sway(1.),
            1.91 + spine(1.) - strike * 0.23,
            1.00 + strike * 0.52 - tug * 0.30,
        ],
        pitch: (if p.roar {
            0.24
        } else {
            -crouch * 0.22 - run * 0.045 * walk - strike * 0.28 + tug * 0.12
        }) + head_tilt
            + pitch * 0.65,
        sway: tug * 0.16
            + if moving {
                stride.phase.sin() * 0.015 * walk
            } else {
                0.
            },
    };
    let shoulders = [stride.shoulder(-1.), stride.shoulder(1.)];
    let trunk_motion = TRUNK.map(|[z, _, _, _, _]| {
        [
            spine(z),
            stride.sway(z),
            smooth((z + 0.1) / 0.5) * (1. - smooth((z - 0.65) / 0.35)),
        ]
    });
    let torso = |j: usize, a| {
        let [x, y, z] = section_point(TRUNK[j], a);
        let (shoulder_z, shoulder_y) = shoulders[usize::from(x >= 0.)];
        let [spine_y, sway, shoulder] = trunk_motion[j];
        [
            x + sway,
            y + spine_y + shoulder_y * shoulder * a.cos().max(0.),
            z + strike * 0.28 * ((z + 1.28) / 2.28) + shoulder_z * shoulder,
        ]
    };
    let torso_tint = |a: f32| blend(fur, cream, ((-a.cos() - 0.45) * 0.34).max(0.));
    if male {
        draw_maned_body(g, p, &head, &stride, torso, torso_tint, mane, fur);
    } else {
        loft(g, TRUNK.len(), sides, torso, |_, a| torso_tint(a), true);
    }

    // Feet follow a planted stance and a lifted return arc. Forelegs have an
    // elbow behind the wrist; hind legs have a forward knee and rear hock.
    for side in [-1., 1.] {
        for front in [false, true] {
            let reach = (p.speed / 0.3).min(1.) * (0.49 + run * 0.03);
            let (swing, lift, load) = stride.paw(side, front);
            let compression = load * (0.035 + run * 0.035);
            let (shoulder_z, shoulder_y) = shoulders[usize::from(side > 0.)];
            let x = side * if front { 0.36 } else { 0.33 };
            let z = if front { 0.65 } else { -0.93 };
            let [jump_y, jump_z] =
                (if front { form.fore } else { form.hind }).map(|v| v * jump_blend);
            // One paw leads slightly while extended, keeping the landing from looking
            // like a rigid two-legged pose.
            let lead = side * smooth((jump_z - 0.12) / 0.44) * 0.065;
            let flight = p.jump.min(0.6) * 0.5 * walk;
            let brace = if front { strike } else { 0. };
            let paw_x = x + side * brace * 0.14;
            let paw = [
                paw_x,
                0.12 + lift * (1. - strike) + flight + brace * 0.18 + tuck * 0.12 + jump_y,
                z + swing * reach * (1. - strike) + brace * 0.55 - strike * 0.06
                    + jump_z
                    + lead
                    + if front {
                        push * 0.38 - tuck * 0.18
                    } else {
                        -push * 0.42 + tuck * 0.18
                    },
            ];
            let joints = if front {
                [
                    [
                        x * 0.70 + stride.sway(z),
                        1.48 + spine(z) + shoulder_y,
                        z - 0.06 + shoulder_z,
                        0.11,
                        0.19,
                    ],
                    [
                        x,
                        1.13 + spine(z) - compression,
                        z - 0.02 + swing * 0.12 + shoulder_z * 0.5,
                        0.23,
                        0.25,
                    ],
                    [
                        (x + paw_x) * 0.5,
                        0.72 + spine(z) * 0.55 + lift * 0.4 + brace * 0.10 + jump_y * 0.42
                            - compression * 0.6,
                        z - 0.13 + swing * 0.23 + brace * 0.24 + jump_z * 0.43 - jump_y * 0.12,
                        0.15,
                        0.17,
                    ],
                    [paw_x, paw[1] + 0.15, paw[2] - 0.07, 0.10, 0.12],
                    [paw_x, paw[1], paw[2], 0.13, 0.15],
                ]
            } else {
                [
                    [
                        x * 0.60 + stride.sway(z),
                        1.45 + spine(z),
                        z + 0.06,
                        0.11,
                        0.18,
                    ],
                    [
                        x * 1.08,
                        1.02 + spine(z) * 0.8 - compression,
                        z + 0.16 + swing * 0.13,
                        0.24,
                        0.26,
                    ],
                    [
                        x,
                        0.66 + spine(z) * 0.55 + lift * 0.4 + jump_y * 0.35 - compression * 0.6,
                        z + 0.11 + swing * 0.22 + jump_z * 0.46 + jump_y * 0.22,
                        0.14,
                        0.16,
                    ],
                    [
                        x,
                        0.35 + lift * 0.6 + flight + jump_y * 0.78,
                        z - 0.07 + swing * 0.37 + jump_z * 0.64 - jump_y * 0.14,
                        0.09,
                        0.105,
                    ],
                    [x, paw[1], paw[2], 0.105, 0.12],
                ]
            };
            loft(
                g,
                joints.len(),
                [8, 10, 12][p.detail.min(2) as usize],
                |j, a| {
                    let [x, y, z, rx, rz] = joints[j];
                    // Ring winding follows the downward limb axis.
                    [x + a.sin() * rx, y, z + a.cos() * rz]
                },
                |_, _| fur,
                true,
            );
            let foot = [
                [paw[2] - 0.14, paw[1] + 0.005, 0.11, 0.10],
                [paw[2] + 0.04, paw[1] - 0.01, 0.175, 0.105],
                [paw[2] + 0.25, paw[1] - 0.035, 0.155, 0.075],
                [paw[2] + 0.29, paw[1] - 0.04, 0.11, 0.055],
            ];
            loft(
                g,
                foot.len(),
                8,
                |j, a| {
                    let [z, y, width, depth] = foot[j];
                    [paw_x + a.sin() * width, y + a.cos() * depth, z]
                },
                |_, _| blend(fur, cream, 0.05),
                true,
            );
            if p.detail >= 2 {
                for dx in [-0.055, 0.055] {
                    let z = paw[2] + 0.263;
                    g.tri(
                        [paw_x + dx - 0.009, paw[1] - 0.092, z],
                        [paw_x + dx + 0.009, paw[1] - 0.092, z],
                        [paw_x + dx, paw[1] + 0.018, z - 0.018],
                        blend(fur, 0x493321, 0.45),
                    );
                }
            }
        }
    }

    draw_head(g, p, &head, fur, cream, male, gape);

    // A continuous drooping S-curve starts at the rump, with a lifted dark tuft.
    let wag = if moving {
        stride.phase.sin() * 0.15 * stride.weight
    } else {
        (p.phase * 0.8).sin() * 0.15 * walk
    };
    let run = run * walk;
    let mut tail = [
        [0., 1.39 + spine(-1.12), -1.12, 0.073],
        [0.035, 1.17 + spine(-1.42) + tail_lift * 0.15, -1.42, 0.064],
        [
            0.08 + wag * 0.2,
            0.82 + spine(-1.68) * 0.5 + tail_lift * 0.42,
            -1.68,
            0.055,
        ],
        [
            0.18 + wag * 0.6,
            0.49 + run * 0.25 + tail_lift * 0.67,
            -1.93,
            0.045,
        ],
        [
            0.33 + wag,
            0.42 + run * 0.37 + tail_lift * 0.83,
            -2.19,
            0.039,
        ],
        [
            0.44 + wag,
            0.54 + run * 0.43 + tail_lift * 0.98,
            -2.39,
            0.033,
        ],
        [0.48 + wag, 0.73 + run * 0.45 + tail_lift, -2.46, 0.026],
    ];
    for (i, section) in tail.iter_mut().enumerate() {
        let t = i as f32 / 6.;
        section[0] += stride.sway(-1.12)
            + ((stride.phase - 0.6 - t * 1.4).sin() - (stride.phase - 0.6).sin())
                * t
                * (0.045 + stride.run * 0.065)
                * stride.weight;
        section[1] += stride.spine(-1.12) * t * 0.45;
    }
    let curve = |t: f32| -> [f32; 4] {
        let t = t.clamp(0., (tail.len() - 1) as f32);
        let j = (t.floor() as usize).min(tail.len() - 2);
        let t = t - j as f32;
        std::array::from_fn(|k| {
            let a = tail[j.saturating_sub(1)][k];
            let b = tail[j][k];
            let c = tail[j + 1][k];
            let d = tail[(j + 2).min(tail.len() - 1)][k];
            0.5 * (2. * b
                + (-a + c) * t
                + (2. * a - 5. * b + 4. * c - d) * t * t
                + (-a + 3. * b - 3. * c + d) * t * t * t)
        })
    };
    let tube_point = |j: usize, a: f32| {
        let t = j as f32 * 0.5;
        let pt = curve(t);
        let before = curve(t - 0.05);
        let after = curve(t + 0.05);
        let axis = normal(std::array::from_fn(|k| after[k] - before[k]));
        let right = normal(cross([1., 0., 0.], axis));
        let up = cross(axis, right);
        std::array::from_fn(|k| pt[k] + (right[k] * a.sin() + up[k] * a.cos()) * pt[3])
    };
    loft(g, tail.len() * 2 - 1, 6, tube_point, |_, _| fur, true);
    let last = tail[tail.len() - 1];
    let tuft = [
        [last[2] + 0.09, last[1] - 0.13, 0.04, 0.06],
        [last[2] - 0.01, last[1] + 0.025, 0.10, 0.15],
        [last[2] - 0.12, last[1] + 0.12, 0.045, 0.09],
        [last[2] - 0.17, last[1] + 0.18, 0.008, 0.015],
    ];
    loft(
        g,
        tuft.len(),
        7,
        |j, a| {
            let [z, y, rx, ry] = tuft[tuft.len() - 1 - j];
            [last[0] + a.sin() * rx, y + a.cos() * ry, z]
        },
        |_, _| blend(mane, 0x33261d, 0.35),
        false,
    );
}

fn draw_maned_body(
    g: &mut Geometry,
    p: &Pose,
    head: &Head,
    stride: &Stride,
    torso: impl Fn(usize, f32) -> P,
    torso_tint: impl Fn(f32) -> u32,
    mane: u32,
    fur: u32,
) {
    // A continuous skin from rump to muzzle keeps the shoulders and neck
    // inside the mane throughout the stride, pounce and roar.
    const REAR: usize = 4;
    const FACE_START: usize = 3;
    let sections = [
        [-0.89, -0.37, 0.40, 0.41, 0.44],
        [-0.63, -0.25, 0.57, 0.54, 0.73],
        [-0.37, -0.12, 0.65, 0.65, 0.91],
        [-0.11, 0.00, 0.64, 0.69, 1.11],
        [0.10, 0.01, 0.55, 0.58, 0.94],
        [0.27, 0.025, 0.44, 0.49, 0.65],
    ];
    let face = REAR + sections.len();
    let shoulders = [stride.shoulder(-1.), stride.shoulder(1.)];
    let strand = |j: usize, a: f32| {
        // 宽毛绺沿颈部连续延伸；每圈错开的尖峰会形成一像素宽的锯齿。
        (0.5 + 0.5 * (a * 5. + j as f32 * 0.16 + (a * 3.).sin() * 0.25).cos()).powi(2)
    };
    let surface = |j: usize, a: f32| {
        let [z, y, rx, top, bottom] = sections[j];
        let flare = strand(j, a) * if j == 0 { 0.5 } else { 1. };
        let (sin, cos) = a.sin_cos();
        let crown = if j >= 2 {
            cos.max(0.).powi(4) * 0.055
        } else {
            0.
        };
        [
            sin * (rx + 0.060 * flare),
            y + cos * (if cos > 0. { top } else { bottom } + 0.060 * flare) + crown,
            z - 0.050 * flare,
        ]
    };
    let color = |j: usize, a: f32| {
        if j < REAR {
            return torso_tint(a);
        }
        if j >= face {
            return fur;
        }
        let j = j - REAR;
        let sunlit = blend(
            mane,
            fur,
            0.09 + a.cos().max(0.) * 0.16 + strand(j, a) * 0.045,
        );
        let deep = blend(sunlit, 0x37241c, (-a.cos()).max(0.) * 0.25);
        if j == 0 {
            blend(torso_tint(a), deep, 0.62)
        } else {
            deep
        }
    };
    loft_surface(
        g,
        face + SKULL.len() - FACE_START,
        [10, 13, 16][p.detail.min(2) as usize],
        |j, a| {
            if j < REAR {
                torso(j, a)
            } else if j < face {
                let mut point = head.point(surface(j - REAR, a));
                let shoulder = 1. - smooth((j - REAR) as f32 / 3.);
                let (shift, lift) = shoulders[usize::from(a.sin() >= 0.)];
                point[0] += (stride.sway(point[2]) - stride.sway(1.)) * shoulder;
                point[1] += lift * shoulder * a.cos().max(0.);
                point[2] += shift * shoulder * 0.5;
                point
            } else {
                head.point(section_point(SKULL[j - face + FACE_START], a))
            }
        },
        color,
        LoftShading::Blended,
    );
}

fn draw_head(g: &mut Geometry, p: &Pose, head: &Head, fur: u32, cream: u32, male: bool, gape: f32) {
    if !male {
        loft(
            g,
            SKULL.len(),
            12,
            |j, a| head.point(section_point(SKULL[j], a)),
            |j, a| blend(fur, cream, if j >= 3 && a.cos() < -0.3 { 0.15 } else { 0. }),
            true,
        );
    }

    for side in [-1., 1.] {
        // Small round ears grow out of the head, partially nested in the mane.
        let ear = if male {
            [side * 0.36, 0.30, 0.28]
        } else {
            [side * 0.30, 0.30, 0.12]
        };
        let outline = [
            [-0.09, -0.02],
            [-0.105, 0.095],
            [-0.055, 0.185],
            [0.025, 0.20],
            [0.10, 0.145],
            [0.115, 0.035],
            [0.06, -0.06],
        ];
        let center = head.point(add(ear, [0., 0.07, 0.025]));
        let back = head.point(add(ear, [0., 0.07, -0.055]));
        for i in 0..outline.len() {
            let v = |i: usize, depth| {
                head.point(add(
                    ear,
                    [
                        outline[i % outline.len()][0] * side,
                        outline[i % outline.len()][1],
                        depth,
                    ],
                ))
            };
            let (a, b) = (v(i, 0.), v(i + 1, 0.));
            if side < 0. {
                g.tri(center, a, b, blend(fur, 0x67432b, 0.15));
                g.tri(back, b, a, 0x6a4b31);
            } else {
                g.tri(center, b, a, blend(fur, 0x67432b, 0.15));
                g.tri(back, a, b, 0x6a4b31);
            }
            if p.detail >= 1 {
                let a = mix(center, a, 0.65);
                let b = mix(center, b, 0.65);
                let a = add(a, [0., 0., 0.008]);
                let b = add(b, [0., 0., 0.008]);
                if side < 0. {
                    g.tri(add(center, [0., 0., 0.009]), a, b, 0x634834);
                } else {
                    g.tri(add(center, [0., 0., 0.009]), b, a, 0x634834);
                }
            }
        }

        // Cheek planes descend below the outer eye toward the whisker pad.
        let cheek = [
            [side * 0.29, 0.08, 0.33],
            [side * 0.36, -0.055, 0.29],
            [side * 0.30, -0.255, 0.40],
            [side * 0.18, -0.23, 0.59],
            [side * 0.195, -0.035, 0.52],
        ]
        .map(|v| head.point(v));
        for i in 1..cheek.len() - 1 {
            if side > 0. {
                g.tri(cheek[0], cheek[i + 1], cheek[i], fur);
            } else {
                g.tri(cheek[0], cheek[i], cheek[i + 1], fur);
            }
        }

        if p.detail >= 1 {
            // The eye is an almond inset in an oblique face plane. The lids,
            // iris and pupil are flat patches, never protruding spherical beads.
            let eye = |u: f32, v: f32, depth: f32| {
                head.point([
                    side * (0.219 + u),
                    0.087 + if p.dead { v * 0.12 } else { v },
                    0.465 - u * 0.84 + depth,
                ])
            };
            let almond = [
                [-0.096, -0.004],
                [-0.040, 0.042],
                [0.029, 0.049],
                [0.093, 0.027],
                [0.040, -0.037],
                [-0.032, -0.037],
            ];
            let patch = |g: &mut Geometry, shape: &[[f32; 2]], scale: f32, depth: f32, c| {
                for i in 0..shape.len() {
                    let a = shape[i];
                    let b = shape[(i + 1) % shape.len()];
                    let (a, b) = (
                        eye(a[0] * scale, a[1] * scale, depth),
                        eye(b[0] * scale, b[1] * scale, depth),
                    );
                    if side > 0. {
                        g.tri(eye(0., 0., depth + 0.002), b, a, c);
                    } else {
                        g.tri(eye(0., 0., depth + 0.002), a, b, c);
                    }
                }
            };
            patch(g, &almond, 0.94, 0.007, 0x392a20);
            if !p.dead {
                patch(g, &almond, 0.72, 0.014, 0xd7a444);
                let pupil = [
                    [-0.013, -0.022],
                    [-0.026, 0.003],
                    [-0.013, 0.028],
                    [0.013, 0.028],
                    [0.026, 0.003],
                    [0.013, -0.022],
                ];
                patch(g, &pupil, 1., 0.022, 0x201d16);
                if p.detail >= 2 {
                    g.tri(
                        eye(-0.014, 0.021, 0.026),
                        eye(0.003, 0.021, 0.026),
                        eye(-0.014, 0.008, 0.026),
                        0xffe8b2,
                    );
                }
            }
            // Brow ridge shadows the upper lid; the nose bridge stays broad.
            let brow = [
                eye(-0.11, 0.035, 0.005),
                eye(0.095, 0.054, 0.005),
                eye(0.058, 0.111, -0.035),
                eye(-0.10, 0.090, -0.006),
            ];
            if side > 0. {
                g.quad(brow[0], brow[1], brow[2], brow[3], blend(fur, cream, 0.16));
            } else {
                g.quad(brow[0], brow[3], brow[2], brow[1], blend(fur, cream, 0.16));
            }
            let lower = [
                eye(-0.072, -0.040, 0.007),
                eye(0.066, -0.020, 0.007),
                eye(0.045, -0.066, -0.002),
                eye(-0.045, -0.073, 0.005),
            ];
            if side > 0. {
                g.quad(
                    lower[0],
                    lower[3],
                    lower[2],
                    lower[1],
                    blend(fur, cream, 0.50),
                );
            } else {
                g.quad(
                    lower[0],
                    lower[1],
                    lower[2],
                    lower[3],
                    blend(fur, cream, 0.50),
                );
            }
        }

        let muzzle = [
            [0.48, -0.217, 0.13, 0.12],
            [0.65, -0.248, 0.145, 0.12],
            [0.78, -0.247, 0.105, 0.089],
            [0.82, -0.245, 0.009, 0.013],
        ];
        loft(
            g,
            muzzle.len(),
            8,
            |j, a| {
                let [z, y, rx, ry] = muzzle[j];
                head.point([side * 0.115 + a.sin() * rx, y + a.cos() * ry, z])
            },
            |_, _| cream,
            true,
        );
        if p.detail >= 2 {
            for (dx, y, z) in [
                (0.055, -0.23, 0.797),
                (0.083, -0.265, 0.784),
                (0.127, -0.255, 0.756),
            ] {
                let dot = head.point([side * (0.115 + dx), y, z + 0.009]);
                g.tri(
                    add(dot, [-0.008, 0., 0.]),
                    add(dot, [0.008, 0., 0.]),
                    add(dot, [0., 0.014, 0.]),
                    0x796044,
                );
            }
        }
    }
    let nasal_bridge = [
        [-0.115, -0.034, 0.64],
        [-0.125, -0.135, 0.797],
        [0.125, -0.135, 0.797],
        [0.115, -0.034, 0.64],
    ]
    .map(|v| head.point(v));
    let inside_head = head.point([0., -0.24, 0.5]);
    outward_triangle(
        g,
        nasal_bridge[0],
        nasal_bridge[1],
        nasal_bridge[2],
        inside_head,
        blend(fur, cream, 0.10),
    );
    outward_triangle(
        g,
        nasal_bridge[0],
        nasal_bridge[2],
        nasal_bridge[3],
        inside_head,
        blend(fur, cream, 0.10),
    );
    // Inverted triangle leather nose, with a raised bridge and two nostrils.
    let nose = [
        [-0.125, -0.135, 0.795],
        [0.125, -0.135, 0.795],
        [0.10, -0.207, 0.832],
        [0., -0.253, 0.846],
        [-0.10, -0.207, 0.832],
    ]
    .map(|v| head.point(v));
    for i in 0..nose.len() {
        g.tri(
            head.point([0., -0.166, 0.835]),
            nose[(i + 1) % nose.len()],
            nose[i],
            if i == 0 { 0x594134 } else { 0x30271e },
        );
    }
    // Mouth seam and lower jaw rotate about the same hinge when roaring.
    let open = if p.roar { 0.25 } else { 0.018 + gape * 0.34 };
    let jaw = [
        [0.38, -0.30, 0.17, 0.085],
        [0.62, -0.325 - open * 0.65, 0.22, 0.09],
        [0.77, -0.325 - open, 0.17, 0.07],
        [0.80, -0.33 - open, 0.09, 0.045],
    ];
    if open > 0.04 {
        g.quad(
            head.point([-0.17, -0.30, 0.77]),
            head.point([-0.15, -0.325 - open, 0.77]),
            head.point([0.15, -0.325 - open, 0.77]),
            head.point([0.17, -0.30, 0.77]),
            0x392622,
        );
    }
    loft(
        g,
        jaw.len(),
        8,
        |j, a| {
            let [z, y, rx, ry] = jaw[j];
            head.point([a.sin() * rx, y + a.cos() * ry, z])
        },
        |_, _| cream,
        true,
    );
    let inside_muzzle = head.point([0., -0.25, 0.50]);
    for side in [-1., 1.] {
        outward_triangle(
            g,
            head.point([0., -0.242, 0.85]),
            head.point([side * 0.012, -0.326, 0.823]),
            head.point([-side * 0.003, -0.324, 0.830]),
            inside_muzzle,
            0x483325,
        );
        let a = head.point([0., -0.319, 0.828]);
        let b = head.point([side * 0.18, -0.317, 0.794]);
        let c = head.point([side * 0.205, -0.285, 0.738]);
        outward_triangle(g, a, add(b, [0., -0.010, 0.]), b, inside_muzzle, 0x59402b);
        outward_triangle(g, b, add(c, [0., -0.008, 0.]), c, inside_muzzle, 0x59402b);
        if open > 0.08 {
            outward_triangle(
                g,
                head.point([side * 0.12, -0.30, 0.79]),
                head.point([side * 0.165, -0.30, 0.77]),
                head.point([side * 0.135, -0.435, 0.79]),
                inside_muzzle,
                0xf7e5bf,
            );
        }
    }
    if male && p.detail >= 1 {
        for side in [-1., 0., 1.] {
            let root = [side * 0.07, -0.37 - open, 0.70];
            let origin = head.point(root);
            lock(
                g,
                origin,
                head.point([side * 0.085, -0.445 - open, 0.67]),
                [0.056, 0., 0.],
                [0., 0., 0.024],
                blend(cream, fur, 0.12),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use savanna_pride::math::V2;

    #[test]
    fn smooth_skin_shares_colors_across_faces_and_the_circular_seam() {
        let mut g = Geometry::default();
        loft(
            &mut g,
            3,
            12,
            |j, a| [a.sin() * 0.5, a.cos() * 0.4, j as f32],
            |j, a| blend(0xd7aa6b, 0xe4cd9f, (a.cos() + 1.) * 0.3 + j as f32 * 0.1),
            true,
        );
        let mut shared = std::collections::HashMap::new();
        for (v, c) in g.vertices.chunks_exact(3).zip(g.colors.chunks_exact(4)) {
            if v[2] != 1. {
                continue;
            }
            let key: [u32; 3] = std::array::from_fn(|i| v[i].to_bits());
            if let Some(previous) = shared.insert(key, c) {
                assert_eq!(previous, c, "共享皮肤顶点不能形成逐面的明暗裂缝");
            }
        }
        assert_eq!(shared.len(), 12);
    }

    #[test]
    fn lion_mesh_stays_finite_and_inside_anatomical_bounds_through_actions() {
        for detail in 0..=2 {
            for male in [false, true] {
                for i in 0..64 {
                    let mut p = Pose::still(V2::default(), 0., 1.);
                    p.detail = detail;
                    p.speed = [0., 3., 7.8][i % 3];
                    p.phase = i as f32 * TAU / 16.;
                    p.attack = if i % 4 == 0 {
                        0.46 * i as f32 / 64.
                    } else {
                        0.
                    };
                    p.stalk = i % 7 == 0;
                    p.roar = i % 11 == 0;
                    p.jump = if i % 5 == 0 { 0.6 } else { 0. };
                    let mut g = Geometry::default();
                    draw(&mut g, &p, male, (i % 3) as u32);
                    assert_eq!(g.vertices.len() / 3 * 4, g.colors.len());
                    assert_eq!(g.vertices.len() % 9, 0);
                    for point in g.vertices.chunks_exact(3) {
                        assert!(point.iter().all(|v| v.is_finite()));
                        assert!(point[0].abs() < 1.2, "width: {point:?}");
                        assert!((-0.01..3.1).contains(&point[1]), "height: {point:?}");
                        assert!((-2.85..2.4).contains(&point[2]), "length: {point:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn locomotion_preserves_topology_ground_clearance_and_contact_continuity() {
        for male in [false, true] {
            for detail in 0..=2 {
                let mut pose = Pose::still(V2::default(), 0., 1.);
                pose.detail = detail;
                let mesh = |p: &Pose| {
                    let mut g = Geometry::default();
                    draw(&mut g, p, male, 0);
                    g
                };
                let rest = mesh(&pose);
                for speed in [0.2, 0.3, 3., 7.8] {
                    pose.speed = speed;
                    for i in 0..128 {
                        pose.phase = i as f32 * TAU / (128. * 2.2);
                        let before = mesh(&pose);
                        assert_eq!(before.vertices.len(), rest.vertices.len());
                        assert!(before.vertices.chunks_exact(3).all(|v| v[1] >= -0.001));
                        pose.phase += 0.0001;
                        let after = mesh(&pose);
                        let displacement = before
                            .vertices
                            .iter()
                            .zip(&after.vertices)
                            .map(|(a, b)| (a - b).abs())
                            .fold(0., f32::max);
                        assert!(displacement < 0.002, "contact snap: {displacement}");
                    }
                    if speed > 0.2 {
                        pose.phase = 0.;
                        let start = mesh(&pose);
                        pose.phase = TAU / 2.2;
                        let end = mesh(&pose);
                        assert!(
                            start
                                .vertices
                                .iter()
                                .zip(&end.vertices)
                                .all(|(a, b)| (a - b).abs() < 0.0001),
                            "stride must loop without a pose discontinuity"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn lion_geometry_budget_and_rest_pose_ground_contact() {
        let mut counts = Vec::new();
        for detail in 0..=2 {
            let mut p = Pose::still(V2::default(), 0., 1.);
            p.detail = detail;
            let mut g = Geometry::default();
            draw(&mut g, &p, true, 0);
            counts.push(g.vertices.len() / 9);
            // All four feet touch the same ground plane without sinking.
            for x in [-0.33_f32, 0.36] {
                for z in [-0.93_f32, 0.65] {
                    let min = g
                        .vertices
                        .chunks_exact(3)
                        .filter(|v| (v[0] - x).abs() < 0.20 && (v[2] - z - 0.10).abs() < 0.27)
                        .map(|v| v[1])
                        .fold(f32::INFINITY, f32::min);
                    assert!((0.0..0.05).contains(&min), "foot {x},{z}: {min}");
                }
            }
        }
        eprintln!("Lion triangle budgets (far, medium, full): {counts:?}");
        assert!(counts[2] <= 2400);
        assert!(counts[0] <= 1700);
        assert!(counts[0] < counts[1] && counts[1] < counts[2]);
    }

    #[test]
    fn the_jump_tucks_all_four_feet_then_reaches_and_lands() {
        let mut pose = Pose::still(V2::default(), 0., 1.);
        let mesh = |pose: &Pose| {
            let mut g = Geometry::default();
            draw(&mut g, pose, true, 0);
            g
        };
        let rest = mesh(&pose);
        let low = |g: &Geometry| {
            g.vertices
                .chunks_exact(3)
                .map(|v| v[1])
                .fold(f32::INFINITY, f32::min)
        };
        pose.jump_pose = JumpPose::Airborne(0.43);
        let tucked = mesh(&pose);
        assert_eq!(tucked.vertices.len(), rest.vertices.len());
        assert!(
            low(&tucked) > 0.32,
            "all feet tuck above the standing plane"
        );

        pose.jump_pose = JumpPose::Airborne(0.73);
        let reaching = mesh(&pose);
        assert!(
            reaching
                .vertices
                .chunks_exact(3)
                .any(|v| v[1] < 0.38 && v[2] > 1.42)
        );

        for side in [-1., 1.] {
            pose.jump_pose = JumpPose::Landing(0.28);
            let landed = mesh(&pose);
            for z in [-0.92, 0.85] {
                let height = landed
                    .vertices
                    .chunks_exact(3)
                    .filter(|v| v[0] * side > 0.19 && (v[2] - z).abs() < 0.22)
                    .map(|v| v[1])
                    .fold(f32::INFINITY, f32::min);
                assert!(
                    (-0.001..0.055).contains(&height),
                    "paw contact at {z}: {height}"
                );
            }
        }
        pose.jump_pose = JumpPose::Landing(1.);
        assert_eq!(mesh(&pose).vertices, rest.vertices);
    }
}
