//! Deterministic art captures using the same geometry as the live game.
use crate::{
    animals::{JumpPose, Pose},
    geometry::*,
    lion,
};
use raylib_sys as r;
use savanna_pride::{
    game::{DODGE_GRAVITY, DODGE_LAUNCH_SPEED, DODGE_SPEED, JUMP_LAND_TIME, Species},
    math::V2,
};
use std::f32::consts::TAU;

pub struct Studio {
    mesh: r::Mesh,
    camera: r::Camera3D,
    material: r::Material,
}
impl Drop for Studio {
    fn drop(&mut self) {
        unsafe {
            r::UnloadMesh(self.mesh);
            (*self.material.maps).texture.id = 0;
            r::UnloadMaterial(self.material);
        }
    }
}
impl Studio {
    pub fn draw(&self) {
        unsafe {
            r::ClearBackground(rgb(0xc1c3b4));
            r::BeginMode3D(self.camera);
            r::DrawMesh(self.mesh, self.material, r::MatrixIdentity());
            r::EndMode3D();
        }
    }
}
pub fn prepare(name: &str, texture: r::Texture2D) -> Studio {
    let live_species =
        name.strip_prefix("model-animal-")
            .map(|name| match name.split('-').next().unwrap_or("") {
                "gazelle" => Species::Gazelle,
                "zebra" => Species::Zebra,
                "warthog" => Species::Warthog,
                "buffalo" => Species::Buffalo,
                "giraffe" => Species::Giraffe,
                "elephant" => Species::Elephant,
                _ => Species::Hyena,
            });
    let remains = name
        .strip_prefix("model-corpse-")
        .map(|s| (s, false))
        .or_else(|| name.strip_prefix("model-bones-").map(|s| (s, true)));
    let remains = remains.map(|(species, bones)| {
        (
            match species {
                "gazelle" => Species::Gazelle,
                "zebra" => Species::Zebra,
                "warthog" => Species::Warthog,
                "buffalo" => Species::Buffalo,
                "giraffe" => Species::Giraffe,
                "elephant" => Species::Elephant,
                "hyena" => Species::Hyena,
                "nomad" => Species::Nomad,
                _ => Species::Rival,
            },
            bones,
        )
    });
    let mut p = Pose::still(V2::default(), 0., 1.);
    let male = name != "model-lioness" && name != "model-cub";
    let coat = if name == "model-rival" { 2 } else { 0 };
    if name.contains("walk") || name.contains("run") {
        p.speed = if name.contains("run") { 7.8 } else { 3.0 };
        let frame = name
            .rsplit('-')
            .next()
            .and_then(|n| n.parse::<f32>().ok())
            .unwrap_or(0.);
        let samples = if name.starts_with("model-stride-") || live_species.is_some() {
            24.
        } else {
            8.
        };
        p.phase = frame * TAU / samples;
    }
    if live_species.is_some() && name.contains("-drink-") {
        p.drinking = 1.;
        p.drink_phase = name
            .rsplit('-')
            .next()
            .and_then(|n| n.parse::<f32>().ok())
            .unwrap_or(0.)
            / 32.;
    }
    if name == "model-pounce" {
        p.attack = savanna_pride::game::BITE_CYCLE - 0.055;
    }
    if let Some(frame) = name
        .strip_prefix("model-bite-")
        .and_then(|n| n.parse::<u32>().ok())
    {
        p.attack = (savanna_pride::game::BITE_CYCLE - frame as f32 / 30.).max(0.);
    }
    let leap = name
        .strip_prefix("model-jump-")
        .and_then(|n| n.parse::<u32>().ok())
        .map(|frame| frame as f32 / 30.);
    let mut jump_advance = 0.;
    if let Some(t) = leap {
        let flight = 2. * DODGE_LAUNCH_SPEED / DODGE_GRAVITY;
        jump_advance = DODGE_SPEED * t.min(flight);
        p.jump = (DODGE_LAUNCH_SPEED * t - 0.5 * DODGE_GRAVITY * t * t).max(0.);
        p.jump_pose = if t < flight {
            JumpPose::Airborne(t / flight)
        } else if t < flight + JUMP_LAND_TIME {
            JumpPose::Landing((t - flight) / JUMP_LAND_TIME)
        } else {
            JumpPose::None
        };
    }
    p.stalk = name == "model-stalk";
    p.roar = name == "model-roar";
    if name == "model-lod" {
        p.detail = 0;
    }
    if name == "model-cub" {
        p.scale = 0.44;
    }
    let (position, target, fovy) = match name {
        _ if live_species == Some(Species::Giraffe) => ([8., 4., 4.], [0., 2.65, 0.35], 6.4),
        _ if live_species == Some(Species::Elephant) => ([8., 3.6, 4.], [0., 1.6, 0.4], 4.5),
        _ if live_species.is_some() => ([8., 3., 4.], [0., 1.15, 0.], 3.35),
        _ if remains.is_some_and(|(species, _)| species.large()) => {
            ([8., 9., 10.], [0., 0.5, 0.], 8.5)
        }
        _ if remains.is_some() => ([5.8, 6.0, 6.8], [0., 0.35, 0.], 4.7),
        "model-front" => ([0., 2.25, 9.], [0., 1.3, 0.], 3.25),
        "model-face" | "model-roar" => ([1.1, 2.25, 8.], [0., 1.95, 1.2], 1.8),
        "model-side" => ([9., 2.05, 0.], [0., 1.28, -0.35], 3.6),
        "model-top" => ([0., 9., -0.34], [0., 1.28, -0.35], 4.6),
        n if n.starts_with("model-jump-") => ([8., 2.89, 3.35], [0., 1.9, 1.1], 5.65),
        n if n.starts_with("model-bite-") => ([8., 2.7, 3.0], [0., 1.65, 0.55], 5.25),
        "model-rear" => ([4.6, 3.3, -8.], [0., 1.18, -0.3], 3.8),
        name if name.contains("walk") || name.contains("run") => {
            ([8., 2.5, 3.], [0., 1.28, -0.25], 3.8)
        }
        "model-cub" => ([5.6, 3.3, 7.], [0., 0.65, 0.], 2.1),
        _ => ([5.6, 3.2, 7.], [0., 1.28, -0.25], 3.8),
    };
    let camera = r::Camera3D {
        position: v(position),
        target: v(target),
        up: v([0., 1., 0.]),
        fovy,
        projection: r::CameraProjection::CAMERA_ORTHOGRAPHIC as i32,
    };
    let mut g = Geometry::default();
    let (travel, lift) = savanna_pride::game::bite_arc(p.attack);
    let advance = travel * savanna_pride::game::BITE_DISTANCE + jump_advance;
    p.jump += lift;
    // Soft concentric contact shadow on an untextured neutral studio floor.
    g.quad(
        [-100., -0.02, -100.],
        [-100., -0.02, 100.],
        [100., -0.02, 100.],
        [100., -0.02, -100.],
        0xc9c9b9,
    );
    g.transform.pos[2] = advance;
    for (radius, c) in [(1.0, 0xc0c0b1), (0.85, 0xb8b8a8), (0.68, 0xaeaf9f)] {
        let sides = 48;
        for i in 0..sides {
            let a = i as f32 * TAU / sides as f32;
            let b = (i + 1) as f32 * TAU / sides as f32;
            g.tri(
                [0., 0.002 + (1. - radius) * 0.004, -0.15],
                [
                    a.sin() * 0.77 * radius * p.scale,
                    0.002 + (1. - radius) * 0.004,
                    -0.15 + a.cos() * 1.85 * radius * p.scale,
                ],
                [
                    b.sin() * 0.77 * radius * p.scale,
                    0.002 + (1. - radius) * 0.004,
                    -0.15 + b.cos() * 1.85 * radius * p.scale,
                ],
                c,
            );
        }
    }
    g.transform.scale = p.scale;
    g.transform.pos[1] = p.jump;
    if let Some(species) = live_species {
        crate::model_render::actor(&mut g, &p, species.model_name(), 0);
    } else if let Some((species, bones)) = remains {
        let start = g.vertices.len();
        if bones {
            crate::animals::skeleton(&mut g, &p, species);
        } else {
            crate::animals::carcass(&mut g, &p, species);
        }
        for vertex in g.vertices[start..].chunks_exact_mut(3) {
            vertex[1] -= savanna_pride::world::height(V2::new(vertex[0], vertex[2]));
        }
    } else if name == "model-cub" {
        crate::model_render::actor(&mut g, &p, "cub", 0);
    } else {
        lion::draw(&mut g, &p, male, coat);
    }
    let material = unsafe { r::LoadMaterialDefault() };
    unsafe {
        (*material.maps).texture = texture;
    }
    Studio {
        mesh: g.upload(),
        material,
        camera,
    }
}
