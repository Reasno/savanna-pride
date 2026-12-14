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
    let model = models::get(name);
    let mut matrices = [IDENTITY; MAX_BONES];
    let phase = p.phase / TAU;
    let movement = if name == "giraffe" {
        // Even a slow long-legged walk uses the planted-foot trajectory.
        // Fade only while coming to rest instead of shortening every stride.
        let t = ((p.speed - 0.05) / 0.25).clamp(0., 1.);
        t * t * (3. - 2. * t)
    } else {
        ((p.speed - 0.2) / 0.6).clamp(0., 1.)
    };
    model.sample("idle", p.phase * 0.17, &mut matrices);
    if movement > 0. && !p.dead {
        let mut moving = [IDENTITY; MAX_BONES];
        model.sample(if p.stalk { "stalk" } else { "walk" }, phase, &mut moving);
        let run = savanna_pride::gait::at(name, p.speed, p.scale, p.stalk).run_weight;
        if run > 0. {
            let mut running = [IDENTITY; MAX_BONES];
            model.sample("run", phase, &mut running);
            mix_palette(&mut moving, &running, run);
        }
        mix_palette(&mut matrices, &moving, movement);
    }
    match p.jump_pose {
        JumpPose::Airborne(t) => model.sample("air", t, &mut matrices),
        JumpPose::Landing(t) => model.sample("land", t, &mut matrices),
        JumpPose::None => {}
    }
    if p.drinking > 0. && !p.dead {
        let mut drinking = [IDENTITY; MAX_BONES];
        model.sample("drink", p.drink_phase, &mut drinking);
        mix_palette(&mut matrices, &drinking, p.drinking);
    }
    if p.attack > 0. {
        let mut strike = [IDENTITY; MAX_BONES];
        let elapsed = BITE_CYCLE - p.attack;
        model.sample("bite", elapsed / BITE_CYCLE, &mut strike);
        mix_palette(&mut matrices, &strike, (elapsed / 0.065).clamp(0., 1.));
    } else if p.roar {
        model.sample("roar", 0.5, &mut matrices);
    } else if p.stalk && movement == 0. {
        model.sample("stalk", 0., &mut matrices);
    }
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
    let tint = if name.starts_with("lion") {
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
        let shade = if water {
            1.
        } else {
            0.69 + 0.31 * (-0.42 * normal[0] + 0.82 * normal[1] + 0.37 * normal[2]).max(0.)
        };
        let mut color = vertex.color;
        for i in 0..3 {
            color[i] = (color[i] as f32 * shade * tint[i]).clamp(0., 255.) as u8;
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
