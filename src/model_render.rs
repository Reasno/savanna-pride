//! Blender asset poses and streaming of deformed positions and lighting.
use crate::{
    animals::{JumpPose, Pose},
    geometry::{Geometry, MeshPass, P},
};
use raylib_sys as r;
use savanna_pride::{
    game::BITE_CYCLE,
    models::{self, IDENTITY, MAX_BONES, Matrix},
};
use std::{cell::RefCell, collections::HashMap, f32::consts::TAU, mem, ptr};

#[repr(C)]
struct LitVertex {
    position: P,
    color: [u8; 4],
}

#[derive(Default)]
pub(crate) struct ActorBatch {
    vertices: Vec<LitVertex>,
    draws: Vec<(&'static models::Mesh, usize)>,
}
impl ActorBatch {
    pub(crate) fn clear(&mut self) {
        self.vertices.clear();
        self.draws.clear();
    }
}

struct Topology {
    uv: u32,
    indices: u32,
}
impl Drop for Topology {
    fn drop(&mut self) {
        unsafe {
            r::rlUnloadVertexBuffer(self.uv);
            r::rlUnloadVertexBuffer(self.indices);
        }
    }
}

/// Each model level owns immutable indices and UVs. A single interleaved
/// upload supplies this frame's skinned vertices for all visible actors.
pub(crate) struct ActorStream {
    vao: u32,
    topology: HashMap<*const models::Mesh, Topology>,
    buffers: [u32; 4],
    slots: usize,
    slot: usize,
    capacity: usize,
}
impl ActorStream {
    pub(crate) fn new() -> Option<Self> {
        if std::env::var("SAVANNA_ACTOR_STREAM").is_ok_and(|v| v == "0") {
            return None;
        }
        let vao = unsafe { r::rlLoadVertexArray() };
        (vao != 0).then(|| Self {
            vao,
            topology: HashMap::new(),
            buffers: [0; 4],
            slots: crate::geometry::mesh_slots(),
            slot: 0,
            capacity: 0,
        })
    }

    pub(crate) fn draw(&mut self, batch: &ActorBatch, material: r::Material) {
        if batch.draws.is_empty() {
            return;
        }
        let bytes = mem::size_of_val(batch.vertices.as_slice());
        let mut pass = MeshPass::new(material.shader);
        pass.bind_material(material);
        unsafe {
            if bytes > self.capacity {
                self.capacity = bytes.next_power_of_two();
                for buffer in &mut self.buffers[..self.slots] {
                    if *buffer != 0 {
                        r::rlUnloadVertexBuffer(*buffer);
                    }
                    *buffer = r::rlLoadVertexBuffer(ptr::null(), self.capacity as i32, true);
                }
            }
            let buffer = self.buffers[self.slot];
            self.slot = (self.slot + 1) % self.slots;
            r::rlUpdateVertexBuffer(buffer, batch.vertices.as_ptr().cast(), bytes as i32, 0);
            r::rlEnableVertexArray(self.vao);
            const STRIDE: i32 = mem::size_of::<LitVertex>() as i32;
            let position = r::RL_DEFAULT_SHADER_ATTRIB_LOCATION_POSITION;
            let color = r::RL_DEFAULT_SHADER_ATTRIB_LOCATION_COLOR;
            let uv = r::RL_DEFAULT_SHADER_ATTRIB_LOCATION_TEXCOORD;
            for attribute in [position, color, uv] {
                r::rlEnableVertexAttribute(attribute);
            }
            for &(mesh, start) in &batch.draws {
                let topology = self.topology.entry(mesh).or_insert_with(|| {
                    let uv: Vec<_> = mesh.vertices.iter().map(|v| v.uv).collect();
                    let indices: Vec<_> = mesh.indices.iter().map(|&i| i as u16).collect();
                    Topology {
                        uv: r::rlLoadVertexBuffer(
                            uv.as_ptr().cast(),
                            mem::size_of_val(uv.as_slice()) as i32,
                            false,
                        ),
                        indices: r::rlLoadVertexBufferElement(
                            indices.as_ptr().cast(),
                            mem::size_of_val(indices.as_slice()) as i32,
                            false,
                        ),
                    }
                });
                let offset = start as i32 * STRIDE;
                r::rlEnableVertexBuffer(buffer);
                r::rlSetVertexAttribute(position, 3, r::RL_FLOAT as i32, false, STRIDE, offset);
                r::rlSetVertexAttribute(
                    color,
                    4,
                    r::RL_UNSIGNED_BYTE as i32,
                    true,
                    STRIDE,
                    offset + 12,
                );
                r::rlEnableVertexBuffer(topology.uv);
                r::rlSetVertexAttribute(uv, 2, r::RL_FLOAT as i32, false, 0, 0);
                r::rlEnableVertexBufferElement(topology.indices);
                r::rlDrawVertexArrayElements(0, mesh.indices.len() as i32, ptr::null());
            }
        }
    }
}
impl Drop for ActorStream {
    fn drop(&mut self) {
        unsafe {
            r::rlUnloadVertexArray(self.vao);
            for &buffer in &self.buffers[..self.slots] {
                if buffer != 0 {
                    r::rlUnloadVertexBuffer(buffer);
                }
            }
        }
    }
}

type ShadedVertex = (P, [u8; 4], [f32; 2]);
thread_local! {
    static SCRATCH: RefCell<Vec<ShadedVertex>> = const { RefCell::new(Vec::new()) };
}
fn mix_palette(a: &mut [Matrix; MAX_BONES], b: &[Matrix; MAX_BONES], weight: f32) {
    for (a, b) in a.iter_mut().zip(b) {
        for (a, b) in a.iter_mut().zip(b) {
            *a += (*b - *a) * weight;
        }
    }
}
pub fn actor(g: &mut Geometry, p: &Pose, name: &str, coat: u32) {
    actor_with_contact(g, p, name, coat, false);
}
pub fn actor_with_contact(g: &mut Geometry, p: &Pose, name: &str, coat: u32, terrain: bool) {
    let matrices = palette(p, name);
    let contact = if terrain {
        let strength = if matches!(p.jump_pose, JumpPose::Airborne(_)) {
            if !savanna_pride::world::camp_support_clear(
                p.pos,
                p.yaw,
                savanna_pride::world::Body::LION.scaled(p.scale),
            ) {
                0.
            } else {
                (1. - p.jump / 0.65).clamp(0., 1.)
            }
        } else {
            1.
        };
        (strength > 0.).then_some((savanna_pride::world::height(p.pos), strength))
    } else {
        None
    };
    // Collapse and carcass callers reshape the resulting CPU geometry.
    append(
        g,
        name,
        p.detail,
        Some(&matrices),
        [1.; 3],
        coat,
        contact,
        terrain,
    );
}

fn palette(p: &Pose, name: &str) -> [Matrix; MAX_BONES] {
    let model = models::get(name);
    let mut matrices = [IDENTITY; MAX_BONES];
    let phase = p.phase / TAU;
    let movement = if p.dead {
        0.
    } else {
        // Preserve the walking trajectory at grazing speed. Fade only near rest.
        let t = ((p.speed - 0.05) / 0.25).clamp(0., 1.);
        t * t * (3. - 2. * t)
    };
    if movement < 1. {
        // The distance-driven stride wraps independently of the idle loop.
        if p.stalk {
            model.sample("stalk", 0., &mut matrices);
        } else {
            model.sample("idle", p.idle_cycle, &mut matrices);
        }
    }
    if movement > 0. {
        let mut moving = [IDENTITY; MAX_BONES];
        model.sample(if p.stalk { "stalk" } else { "walk" }, phase, &mut moving);
        let gait = if name == "lion_king" { "lion" } else { name };
        let run = savanna_pride::gait::at(gait, p.speed, p.scale, p.stalk).run_weight;
        if run > 0. {
            let mut running = [IDENTITY; MAX_BONES];
            model.sample("run", phase, &mut running);
            mix_palette(&mut moving, &running, run);
        }
        if movement == 1. {
            matrices = moving;
        } else {
            mix_palette(&mut matrices, &moving, movement);
        }
    }
    match p.jump_pose {
        JumpPose::Preparing(t) => model.sample("prepare", t, &mut matrices),
        JumpPose::Airborne(t) => model.sample("air", t, &mut matrices),
        JumpPose::Landing(t) => model.sample("land", t, &mut matrices),
        JumpPose::None => {}
    }
    if let Some((t, direction)) = p.dodge_pose {
        let lateral = direction.x.abs() >= direction.z.abs();
        let clip = if lateral {
            if direction.x < 0. {
                "dodge_left"
            } else {
                "dodge_right"
            }
        } else if direction.z < 0. {
            "dodge_back"
        } else {
            "dodge_forward"
        };
        model.sample(clip, t, &mut matrices);
    }
    let moving_action = !matches!(p.jump_pose, JumpPose::None) || p.dodge_pose.is_some();
    let committed_action = matches!(p.jump_pose, JumpPose::Preparing(_) | JumpPose::Airborne(_))
        || p.dodge_pose.is_some();
    if p.drinking > 0. && !p.dead && !moving_action {
        let mut drinking = [IDENTITY; MAX_BONES];
        model.sample("drink", p.drink_phase, &mut drinking);
        mix_palette(&mut matrices, &drinking, p.drinking);
    }
    if p.attack > 0. && !committed_action {
        let mut strike = [IDENTITY; MAX_BONES];
        let elapsed = BITE_CYCLE - p.attack;
        model.sample("bite", elapsed / BITE_CYCLE, &mut strike);
        mix_palette(&mut matrices, &strike, (elapsed / 0.065).clamp(0., 1.));
    } else if p.roar && !moving_action {
        model.sample("roar", p.roar_phase, &mut matrices);
    }
    if p.head_rub != 0. {
        // Mane controllers share the neck's affectionate turn.
        for (bone, matrix) in matrices.iter_mut().enumerate().take(model.bones) {
            let mane =
                matches!(name, "lion" | "lion_king") && models::LION_MANE_BONES.contains(&bone);
            if !(3..6).contains(&bone) && !mane {
                continue;
            }
            let angle = p.head_rub * if bone == 3 || mane { 0.5 } else { 1. };
            let (s, c) = angle.sin_cos();
            let old = *matrix;
            for column in 0..4 {
                let x = old[column];
                let z = old[8 + column] - if column == 3 { 0.65 } else { 0. };
                matrix[column] = c * x + s * z;
                matrix[8 + column] = -s * x + c * z + if column == 3 { 0.65 } else { 0. };
            }
        }
    }
    matrices
}

/// The exported quadruped rig places the skull at bone 4. Cache the crown
/// of its bind mesh, then use the same blended action as the visible actor.
pub(crate) fn head_anchor(p: &Pose, name: &str) -> P {
    static CROWNS: std::sync::OnceLock<HashMap<String, P>> = std::sync::OnceLock::new();
    let crowns = CROWNS.get_or_init(|| {
        models::library()
            .models
            .iter()
            .filter(|(_, model)| model.bones > 4)
            .map(|(name, model)| {
                let mut lo = [f32::INFINITY; 3];
                let mut hi = [f32::NEG_INFINITY; 3];
                for vertex in &model.mesh(2).vertices {
                    let skull_weight: u16 = vertex
                        .bones
                        .iter()
                        .zip(vertex.weights)
                        .filter(|(bone, _)| **bone == 4)
                        .map(|(_, weight)| weight as u16)
                        .sum();
                    if skull_weight < 128 {
                        continue;
                    }
                    for i in 0..3 {
                        lo[i] = lo[i].min(vertex.position[i]);
                        hi[i] = hi[i].max(vertex.position[i]);
                    }
                }
                assert!(lo.iter().chain(&hi).all(|v| v.is_finite()));
                (
                    name.clone(),
                    [(lo[0] + hi[0]) * 0.5, hi[1], (lo[2] + hi[2]) * 0.5],
                )
            })
            .collect()
    });
    let crown = models::transform(&palette(p, name)[4], crowns[name], false);
    let transform = crate::geometry::Transform::new(
        [
            p.pos.x,
            savanna_pride::world::height(p.pos) + p.jump,
            p.pos.z,
        ],
        p.yaw,
        p.scale,
    );
    let mut world = transform.point(crown);
    world[1] += 0.25 * p.scale;
    world
}
pub fn prop(g: &mut Geometry, name: &str, scale: P) {
    append(g, name, 2, None, scale, 0, None, false);
}
fn append(
    g: &mut Geometry,
    name: &str,
    detail: u8,
    matrices: Option<&[Matrix; MAX_BONES]>,
    scale: P,
    coat: u32,
    contact: Option<(f32, f32)>,
    live_actor: bool,
) {
    let model = models::get(name);
    let mesh = model.mesh(detail);
    let transform = g.transform;
    let tint = if name == "lioness" {
        match coat {
            1 => [1.015, 1.10, 1.14],
            2 => [0.76, 0.74, 0.72],
            _ => [1.; 3],
        }
    } else {
        [1.; 3]
    };
    let water = name.starts_with("water_");
    let shade_vertex = |vertex: &models::Vertex| {
        let (mut position, mut normal) = if let Some(matrices) = matrices {
            models::deform(vertex, matrices)
        } else {
            (vertex.position, vertex.normal)
        };
        for i in 0..3 {
            position[i] *= scale[i];
            normal[i] /= scale[i].abs().max(0.001);
        }
        let normal = transform.normal(normal);
        // Warm sunlight and cool open-sky fill are baked per vertex, including
        // on animated skin. Both rendering paths use exactly this lighting.
        let key = (-0.62 * normal[0] + 0.67 * normal[1] + 0.40 * normal[2]).clamp(-0.25, 1.);
        let sun = (key + 0.25) * 0.8;
        let shade = if water {
            [1.; 3]
        } else {
            [0.68 + 0.46 * sun, 0.75 + 0.33 * sun, 0.88 + 0.12 * sun]
        };
        let mut color = vertex.color;
        for i in 0..3 {
            color[i] = (color[i] as f32 * shade[i] * tint[i]).clamp(0., 255.) as u8;
        }
        let mut world = transform.point(position);
        if let Some((base, strength)) = contact {
            if position[1] < 0.95 {
                let t = ((0.95 - position[1]) / 0.71).clamp(0., 1.);
                world[1] += (savanna_pride::world::height(savanna_pride::math::V2::new(
                    world[0], world[2],
                )) - base)
                    * t
                    * t
                    * (3. - 2. * t)
                    * strength;
            }
        }
        LitVertex {
            position: world,
            color,
        }
    };
    if live_actor
        && mesh.vertices.len() <= (1 << 16)
        && let Some(batch) = &mut g.actors
    {
        batch.draws.push((mesh, batch.vertices.len()));
        batch
            .vertices
            .extend(mesh.vertices.iter().map(shade_vertex));
        return;
    }
    g.pad_uv();
    SCRATCH.with_borrow_mut(|scratch| {
        scratch.clear();
        scratch.extend(mesh.vertices.iter().map(|vertex| {
            let lit = shade_vertex(vertex);
            (lit.position, lit.color, vertex.uv)
        }));
        let indexed = g.elements(scratch.len(), mesh.indices.iter().copied());
        let count = if indexed {
            scratch.len()
        } else {
            mesh.indices.len()
        };
        g.vertices.reserve(count * 3);
        g.colors.reserve(count * 4);
        g.texcoords.reserve(count * 2);
        for i in 0..count {
            let (p, c, uv) = scratch[if indexed { i } else { mesh.indices[i] as usize }];
            g.vertices.extend_from_slice(&p);
            g.colors.extend_from_slice(&c);
            g.texcoords.extend_from_slice(&uv);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use savanna_pride::math::V2;

    #[test]
    fn slow_walk_stays_continuous_across_the_stride_boundary() {
        for name in ["zebra", "giraffe", "elephant", "lioness", "lion"] {
            let mut pose = Pose::still(V2::default(), 0., 1.);
            pose.speed = 0.24;
            pose.phase = TAU - 0.001;
            let before = palette(&pose, name);
            pose.phase = 0.001;
            let after = palette(&pose, name);
            let max_change = before
                .iter()
                .flatten()
                .zip(after.iter().flatten())
                .map(|(a, b)| (a - b).abs())
                .fold(0., f32::max);
            assert!(max_change < 0.01, "{name}: pose jump of {max_change}");
        }
    }
    #[test]
    fn committed_jump_and_dodge_are_not_replaced_by_other_action_layers() {
        for jump in [
            JumpPose::Preparing(0.5),
            JumpPose::Airborne(0.5),
            JumpPose::None,
        ] {
            let mut pose = Pose::still(V2::default(), 0., 1.);
            pose.jump_pose = jump;
            if matches!(jump, JumpPose::None) {
                pose.dodge_pose = Some((0.4, V2::new(0., -1.)));
            }
            let expected = palette(&pose, "lion");
            pose.roar = true;
            pose.roar_phase = 0.5;
            pose.stalk = true;
            pose.attack = 0.2;
            pose.drinking = 1.;
            assert_eq!(palette(&pose, "lion"), expected);
        }
    }

    #[test]
    fn hero_face_ignores_saved_coat_and_king_uses_separate_uvs() {
        let pose = Pose::still(V2::default(), 0., 1.);
        let mut hero = Geometry::default();
        actor(&mut hero, &pose, "lion", 0);
        for saved_coat in [1, 2] {
            let mut restored = Geometry::default();
            actor(&mut restored, &pose, "lion", saved_coat);
            assert_eq!(hero.vertices, restored.vertices);
            assert_eq!(hero.colors, restored.colors);
            assert_eq!(hero.texcoords, restored.texcoords);
        }
        let mut king = Geometry::default();
        actor(
            &mut king,
            &pose,
            crate::animals::name(savanna_pride::game::Species::Rival),
            0,
        );
        assert_ne!(hero.texcoords, king.texcoords);
        assert!(!king.vertices.is_empty());
    }

    #[test]
    fn roar_and_head_rub_animate_the_exported_head() {
        for name in ["lion", "lion_king", "lioness"] {
            let mut pose = Pose::still(V2::new(0., 8.), 0., 1.);
            let idle = head_anchor(&pose, name);
            pose.head_rub = 0.2;
            let rub = head_anchor(&pose, name);
            assert!((rub[0] - idle[0]).abs() > 0.05);
            pose.head_rub = 0.;
            pose.roar = true;
            pose.roar_phase = 0.;
            let start = head_anchor(&pose, name);
            pose.roar_phase = 0.5;
            let middle = head_anchor(&pose, name);
            pose.roar_phase = 1.;
            let finish = head_anchor(&pose, name);
            assert!((middle[1] - start[1]).abs() > 0.05);
            assert!((finish[1] - start[1]).abs() < 0.01);
            assert!(
                rub.iter()
                    .chain(&middle)
                    .chain(&finish)
                    .all(|v| v.is_finite())
            );
        }
    }

    #[test]
    fn head_markers_follow_species_animation_and_actor_rotation() {
        for name in [
            "lion", "lioness", "cub", "gazelle", "zebra", "hyena", "buffalo", "warthog",
            "elephant", "giraffe",
        ] {
            let mut pose = Pose::still(V2::new(0., 8.), 0., 1.);
            let idle = head_anchor(&pose, name);
            assert!(idle.iter().all(|v| v.is_finite()));
            pose.yaw = std::f32::consts::FRAC_PI_2;
            let turned = head_anchor(&pose, name);
            assert!((turned[0] - pose.pos.x - (idle[2] - pose.pos.z)).abs() < 0.001);
            assert!((turned[2] - pose.pos.z + (idle[0] - pose.pos.x)).abs() < 0.001);
            pose.yaw = 0.;
            if !models::get(name).clips.contains_key("drink") {
                continue;
            }
            pose.drinking = 1.;
            pose.drink_phase = 0.5;
            let drinking = head_anchor(&pose, name);
            assert!(
                drinking[1] < idle[1] - 0.1,
                "{name} marker must lower with the head"
            );
        }
    }
}
