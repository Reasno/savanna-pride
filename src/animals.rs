//! Blender actors, terrain contact and projected animal shadows.
use crate::geometry::{Geometry, Transform};
use savanna_pride::{game::Species, math::V2, world::height};

#[derive(Clone, Copy, Default)]
pub enum JumpPose {
    #[default]
    None,
    Preparing(f32),
    Airborne(f32),
    Landing(f32),
}
pub struct Pose {
    pub pos: V2,
    pub yaw: f32,
    pub scale: f32,
    pub phase: f32,
    pub idle_cycle: f32,
    pub speed: f32,
    pub drinking: f32,
    pub drink_phase: f32,
    pub jump: f32,
    pub jump_pose: JumpPose,
    pub dodge_pose: Option<(f32, V2)>,
    pub attack: f32,
    pub stalk: bool,
    pub roar: bool,
    pub roar_phase: f32,
    pub head_rub: f32,
    pub dead: bool,
    pub detail: u8,
}
impl Pose {
    pub(crate) fn animal(a: &savanna_pride::game::Animal, detail: u8, clock: f32) -> Self {
        Self {
            pos: a.pos,
            yaw: a.yaw,
            scale: if a.species == Species::Rival {
                1.28
            } else if a.id == savanna_pride::wild::CACHE_REMAINS_ID {
                0.84
            } else {
                1.
            },
            phase: a.phase,
            idle_cycle: clock * 0.085 + a.id as f32 * 0.173,
            speed: a.speed,
            drinking: if a.alive() && a.alert == 0. && a.stun == 0. {
                a.drinking.weight()
            } else {
                0.
            },
            drink_phase: a.drinking.elapsed / 1.8,
            jump: a.strike_lift(),
            jump_pose: JumpPose::None,
            dodge_pose: None,
            attack: if a.charge > 0. {
                (a.charge * 0.75).min(0.52)
            } else {
                a.strike_timer()
            },
            stalk: a.windup > 0. && a.strike_timer() == 0.,
            roar: false,
            roar_phase: 0.,
            head_rub: 0.,
            dead: !a.alive(),
            detail,
        }
    }
    pub fn still(pos: V2, yaw: f32, scale: f32) -> Self {
        Self {
            pos,
            yaw,
            scale,
            phase: 0.,
            idle_cycle: 0.,
            speed: 0.,
            drinking: 0.,
            drink_phase: 0.,
            jump: 0.,
            jump_pose: JumpPose::None,
            dodge_pose: None,
            attack: 0.,
            stalk: false,
            roar: false,
            roar_phase: 0.,
            head_rub: 0.,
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
    let width = p.scale;
    let length = p.scale * 1.72;
    let reach_x = (c * width).hypot(s * length);
    let reach_z = (s * width).hypot(c * length);
    let x = (2. * (p.pos.x - reach_x)).floor() as i32;
    let z = (2. * (p.pos.z - reach_z)).floor() as i32;
    let alpha = |v: V2| {
        let local = v - p.pos;
        let u = (local.x * c - local.z * s) / width;
        let v = (local.x * s + local.z * c) / length;
        let edge = ((1. - u * u - v * v) * 1.5).clamp(0., 1.);
        (edge * edge * (3. - 2. * edge) * (98. - 22. * p.jump.min(1.5)) * opacity) as u8
    };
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
fn ground_body(g: &mut Geometry, start: usize, p: &Pose) {
    let base = height(p.pos);
    let contact = if matches!(p.jump_pose, JumpPose::Airborne(_)) {
        (1. - p.jump / 0.65).clamp(0., 1.)
    } else {
        1.
    };
    if contact == 0. {
        return;
    }
    for v in g.vertices[start..].chunks_exact_mut(3) {
        let local_y = (v[1] - base - p.jump) / p.scale;
        if local_y >= 0.95 {
            continue;
        }
        let t = ((0.95 - local_y) / 0.71).clamp(0., 1.);
        v[1] += (height(V2::new(v[0], v[2])) - base) * t * t * (3. - 2. * t) * contact;
    }
}
pub fn cub(g: &mut Geometry, p: &Pose) {
    setup(g, p);
    crate::model_render::actor_with_contact(g, p, "cub", 0, true);
}
pub fn fallen_cub(g: &mut Geometry, p: &Pose) {
    let start = g.vertices.len();
    setup(g, p);
    crate::model_render::actor(g, p, "cub", 0);
    rest_on_side(&mut g.vertices[start..], p, 1.50);
}
pub fn lion(g: &mut Geometry, p: &Pose, male: bool, coat: u32) {
    setup(g, p);
    crate::model_render::actor_with_contact(
        g,
        p,
        if male { "lion" } else { "lioness" },
        coat,
        true,
    );
}
pub fn resting_lion(g: &mut Geometry, p: &Pose, male: bool, coat: u32) {
    let start = g.vertices.len();
    let mut resting = Pose::still(p.pos, p.yaw, p.scale);
    resting.dead = true;
    resting.detail = p.detail;
    setup(g, &resting);
    crate::model_render::actor(g, &resting, if male { "lion" } else { "lioness" }, coat);
    rest_on_side(&mut g.vertices[start..], &resting, 1.35);
}
pub fn collapse(g: &mut Geometry, p: &Pose, coat: u32, amount: f32) {
    let start = g.vertices.len();
    setup(g, p);
    crate::lion::draw(g, p, true, coat);
    rest_on_side(&mut g.vertices[start..], p, amount * 1.35);
}
pub fn name(species: Species) -> &'static str {
    if species == Species::Rival {
        "lion_king"
    } else {
        species.model_name()
    }
}
pub fn animal(g: &mut Geometry, p: &Pose, species: Species) {
    if p.dead {
        carcass(g, p, species);
        return;
    }
    if species == Species::Nomad {
        lion(g, p, false, 2);
        return;
    }
    setup(g, p);
    crate::model_render::actor_with_contact(g, p, name(species), 0, true);
}
pub fn carcass(g: &mut Geometry, p: &Pose, species: Species) {
    let start = g.vertices.len();
    let mut resting = Pose::still(p.pos, p.yaw, p.scale);
    resting.dead = true;
    resting.detail = p.detail;
    setup(g, &resting);
    crate::model_render::actor(g, &resting, name(species), 2);
    rest_on_side(&mut g.vertices[start..], &resting, 1.50);
}
pub fn skeleton(g: &mut Geometry, p: &Pose, species: Species) {
    let start = g.vertices.len();
    setup(g, p);
    crate::model_render::prop(g, &format!("bones_{}", species.model_name()), [1.; 3]);
    ground_body(g, start, p);
}
fn rest_on_side(vertices: &mut [f32], p: &Pose, angle: f32) {
    let (sy, cy) = p.yaw.sin_cos();
    let (s, c) = angle.sin_cos();
    let base = height(p.pos);
    let mut low = f32::INFINITY;
    for v in vertices.chunks_exact_mut(3) {
        let dx = v[0] - p.pos.x;
        let dz = v[2] - p.pos.z;
        let x = dx * cy - dz * sy;
        let z = dx * sy + dz * cy;
        let y = v[1] - base - 0.8 * p.scale;
        let nx = x * c - y * s;
        v[0] = p.pos.x + nx * cy + z * sy;
        v[2] = p.pos.z + z * cy - nx * sy;
        v[1] = x * s + y * c + 0.8 * p.scale;
        low = low.min(v[1]);
    }
    for v in vertices.chunks_exact_mut(3) {
        v[1] += height(V2::new(v[0], v[2])) - low + 0.025;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallen_cub_lies_on_its_side_even_with_actor_streaming() {
        let mut g = Geometry::default();
        g.actors = Some(Default::default());
        let p = Pose::still(V2::new(65., -30.), 0., 0.35);
        fallen_cub(&mut g, &p);
        assert!(!g.vertices.is_empty());
        let max = g
            .vertices
            .chunks_exact(3)
            .map(|v| v[1] - height(V2::new(v[0], v[2])))
            .fold(0f32, f32::max);
        assert!(max < 0.5, "fallen cub height {max}");
    }
    #[test]
    fn all_actors_and_remains_render_finite_geometry_with_uvs() {
        for species in [
            Species::Gazelle,
            Species::Zebra,
            Species::Warthog,
            Species::Buffalo,
            Species::Giraffe,
            Species::Elephant,
            Species::Hyena,
            Species::Rival,
            Species::Nomad,
        ] {
            for detail in 0..=2 {
                let mut p = Pose::still(V2::new(2., -33.), 0.3, 1.);
                p.detail = detail;
                p.speed = species.speed();
                for frame in 0..24 {
                    p.phase = frame as f32 * 0.26;
                    for kind in 0..3 {
                        let mut g = Geometry::default();
                        match kind {
                            0 => animal(&mut g, &p, species),
                            1 => carcass(&mut g, &p, species),
                            _ => skeleton(&mut g, &p, species),
                        }
                        assert!(g.vertices.iter().all(|x| x.is_finite()));
                        assert!(!g.vertices.is_empty());
                        assert_eq!(g.vertices.len() / 3 * 4, g.colors.len());
                        assert_eq!(g.vertices.len() / 3 * 2, g.texcoords.len());
                        let budget = match species {
                            Species::Rival => 12500,
                            Species::Nomad => 9000,
                            _ => 4500,
                        };
                        assert!(g.vertices.len() / 9 <= budget);
                    }
                }
            }
        }
    }
}
