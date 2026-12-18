//! Supply the collision height field to Blender in game coordinates (meters, Y up).
use savanna_pride::{
    content::{CAMP, WATER},
    game::Game,
    math::V2,
    wild::RIVAL_DENS,
    world,
};
use serde_json::json;

fn blend(a: u32, b: u32, t: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |out, s| {
        let x = ((a >> s) & 255) as f32;
        let y = ((b >> s) & 255) as f32;
        out | ((x + (y - x) * t.clamp(0., 1.)) as u32) << s
    })
}
fn ground_color(p: V2) -> u32 {
    let mix = world::landscape(p);
    let patch = (1. + (p.x * 0.09).sin() * (p.z * 0.13).cos()) * 0.5;
    // Broad ochre grass runs and cooler olive swales remain readable in motion.
    let sweep = 0.5 + 0.5 * (p.x * 0.078 + p.z * 0.032 + (p.z * 0.09).sin()).sin();
    let grassland = blend(blend(0xcba556, 0xf6dc94, sweep), 0xeabb72, patch * 0.28);
    let sandstone = blend(0xc78055, 0xf0bd8c, patch);
    let lakebank = blend(0xa0af7c, 0xe2d49b, patch);
    let base = blend(blend(grassland, sandstone, mix.ridge), lakebank, mix.shore);
    let wear = ((3.4 - world::east_bank_trail_gap(p)) / 2.1).clamp(0., 1.);
    blend(base, blend(0xe9c28a, 0xfce3ac, patch), wear * 0.83)
}
fn cliff(from: V2, to: V2, rise: f32) -> serde_json::Value {
    let tangent = (to - from).unit();
    let outside = V2::new(tangent.z, -tangent.x);
    let ridge = |p: V2| {
        rise * (2.75
            + (p.x * 0.28 + p.z * 0.35).sin() * 0.78
            + (p.x * 0.44 - p.z * 0.63).sin() * 0.3)
    };
    let point = |p: V2, h| [p.x, world::height(p) + h, p.z];
    let stone = |p| blend(ground_color(p), 0xa27c5a, 0.48);
    let a = from + outside * 4.1;
    let b = to + outside * 4.1;
    json!({
        "vertices":[point(from,-0.7),point(to,-0.7),
                    point(from,ridge(from)*0.48),point(to,ridge(to)*0.48),
                    point(from+outside*1.1,ridge(from)),point(to+outside*1.1,ridge(to)),
                    point(a,ridge(a)+0.20),point(b,ridge(b)+0.20)],
        "colors":[ground_color(from),ground_color(to),stone(from),stone(to),
                  blend(stone(from),0xc8a47b,0.35),blend(stone(to),0xc8a47b,0.35),
                  ground_color(a),ground_color(b)]
    })
}
fn main() {
    let radius = world::TILE_RADIUS * 12;
    let points: Vec<_> = (-radius..=radius)
        .flat_map(|z| {
            (-radius..=radius).map(move |x| {
                let p = V2::new(x as f32 * 2., z as f32 * 2.);
                let mix = world::landscape(p);
                let rim = p - WATER;
                let level = if rim.x.abs().max(rim.z.abs()) <= 10. {
                    Some(-0.72)
                } else if world::spring_distance(p) < 1.05 {
                    Some(world::SPRING_WATER_LEVEL)
                } else {
                    None
                };
                json!([
                    p.x,
                    world::terrain_height(p),
                    p.z,
                    mix.ridge,
                    mix.shore,
                    ground_color(p),
                    level
                ])
            })
        })
        .collect();
    let mut cliffs = Vec::new();
    for side in 0..world::perimeter().len() {
        let a = world::perimeter()[side];
        let delta = world::perimeter()[(side + 1) % world::perimeter().len()] - a;
        let pieces = (delta.len() / 5.).ceil() as usize;
        for i in 0..pieces {
            cliffs.push(cliff(
                a + delta * (i as f32 / pieces as f32),
                a + delta * ((i + 1) as f32 / pieces as f32),
                1.,
            ));
        }
    }
    let barriers: Vec<_> = [0, 6, 12]
        .into_iter()
        .map(|chapter| {
            let mut game = Game::new(1);
            game.chapter = chapter;
            let faces: Vec<_> = game
                .access()
                .ridge_segments()
                .into_iter()
                .map(|(a, b)| cliff(a, b, 0.64))
                .collect();
            json!({"chapter":chapter,"faces":faces})
        })
        .collect();
    println!(
        "{}",
        json!({"grid_radius": radius,"points": points, "cliffs": cliffs, "barriers": barriers,
            "camp":[CAMP.x,world::height(CAMP),CAMP.z],
            "shade_trees":world::World::new().props.iter()
                .filter(|p| matches!(p.kind,world::PropKind::Acacia))
                .map(|p|[p.pos.x,p.pos.z,p.scale,p.yaw]).collect::<Vec<_>>(),
        "rival_dens":RIVAL_DENS.map(|den|[den.pos.x,den.pos.z]),
        "shelter":world::CAMP_SHELTER.map(|(p,radius,top)|json!({"offset":[p.x,p.z],"radius":radius,"top":top})),
        "camp_canopies":world::CAMP_CANOPIES,
        "camp_rock":{"vertices":world::camp_rock_vertices(),"faces":world::camp_rock_faces(),
            "outline":world::camp_rock_outline()},
        "acacia":world::ACACIA_BRANCHES.map(|end|json!({
            "end":end,"leaves":world::acacia_leaves(end)
        }))})
    );
}
