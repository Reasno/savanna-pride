//! Male, female and cub instances of the Blender lion assets.
use crate::{animals::Pose, geometry::Geometry};

pub fn draw(g: &mut Geometry, p: &Pose, male: bool, coat: u32) {
    crate::model_render::actor(g, p, if male { "lion" } else { "lioness" }, coat);
}
