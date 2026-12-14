//! Stride lengths in model metres; shared with the Blender foot trajectories.
use std::{collections::HashMap, sync::OnceLock};

#[derive(Clone, Copy)]
pub struct Gait {
    pub run_weight: f32,
    pub stride: f32,
}

pub fn at(name: &str, speed: f32, scale: f32, stalk: bool) -> Gait {
    static TABLE: OnceLock<HashMap<String, [f32; 4]>> = OnceLock::new();
    let [walk, run, slow, fast] = TABLE.get_or_init(|| {
        serde_json::from_str(include_str!("../assets/models/gaits.json")).expect("animal gaits")
    })[name];
    let t = if stalk {
        0.
    } else {
        ((speed / scale - slow) / (fast - slow)).clamp(0., 1.)
    };
    let t = t * t * (3. - 2. * t);
    Gait {
        run_weight: t,
        stride: scale
            * if stalk {
                walk * 0.71
            } else {
                walk + (run - walk) * t
            },
    }
}

pub fn advance(phase: &mut f32, name: &str, speed: f32, dt: f32, scale: f32, stalk: bool) {
    let stride = at(name, speed, scale, stalk).stride;
    *phase =
        (*phase + speed * dt * std::f32::consts::TAU / stride).rem_euclid(std::f32::consts::TAU);
}
