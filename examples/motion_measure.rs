//! Deterministic jump, dodge and charge measurements across update rates.
use savanna_pride::{
    game::{Control, Game},
    math::V2,
    world::World,
};
use serde_json::json;

fn main() {
    let mut motions = Vec::new();
    for hz in [20, 32, 60, 120] {
        for action in ["jump", "dodge"] {
            let dt = 1. / hz as f32;
            let arena = World::with_solids(vec![]);
            let mut game = Game::default();
            game.animals.clear();
            game.player.pos = V2::new(0., -40.);
            let start = game.player.pos;
            let mut peak = 0f32;
            let mut air_frames = 0;
            let mut protected_frames = 0;
            for i in 0..hz * 2 {
                let input = if i == 0 {
                    Control {
                        movement: V2::new(0., 1.),
                        jump: action == "jump",
                        dodge: action == "dodge",
                        ..Default::default()
                    }
                } else {
                    Control::default()
                };
                game.update(dt, input, &arena);
                peak = peak.max(game.player.jump);
                air_frames += usize::from(game.player.jump > 0.);
                protected_frames += usize::from(game.player.evade > 0.);
            }
            motions.push(json!({
                "hz": hz, "action": action, "peak_m": peak,
                "distance_m": game.player.pos.dist(start),
                "air_seconds": air_frames as f32 * dt,
                "protected_seconds": protected_frames as f32 * dt,
                "final_health": game.player.health,
            }));
        }
    }
    let mut combat = Vec::new();
    for hz in [20, 32, 60] {
        let dt = 1. / hz as f32;
        let arena = World::new();
        let start_at = (0.56 / dt).ceil() as usize;
        for evade in [false, true] {
            let mut game = Game::showcase("combat-charge");
            for frame in 0..(1.7 / dt).ceil() as usize {
                game.update(
                    dt,
                    Control {
                        dodge: evade && frame == start_at,
                        movement: if evade && frame >= start_at {
                            V2::new(-1., 0.)
                        } else {
                            V2::default()
                        },
                        ..Default::default()
                    },
                    &arena,
                );
            }
            combat.push(json!({"hz":hz,"dodge":evade,"final_health":game.player.health}));
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"motions": motions, "combat":combat})).unwrap()
    );
}
