use savanna_pride::{
    campaign::OPEN_NORTH,
    game::{Control, Game, Species},
    math::V2,
    pride::Duty,
    world::World,
};

fn main() {
    let world = World::with_solids(vec![]);
    for hunters in [1, 2, 4] {
        let mut game = Game::default();
        game.chapter = OPEN_NORTH;
        game.pride.recruited = true;
        game.pride.stores = 24;
        game.player.pos = V2::new(0., -40.);
        game.pride.pos = V2::new(-2., -37.);
        for member in 1..hunters {
            game.assign_duty(member, Duty::Hunt);
            game.pride.companions[member - 1].pos = V2::new(member as f32 * 2., -37.);
        }
        let income = game.food_plan().0;
        let mut prey = game
            .animals
            .iter()
            .find(|a| a.species == Species::Buffalo)
            .unwrap()
            .clone();
        prey.pos = V2::new(0., -35.);
        prey.home = prey.pos;
        game.animals = vec![prey];
        game.animals[0].alert = 3.;
        let start_hp = game.player.health;
        let mut frames = 0;
        for _ in 0..1800 {
            if game.animals[0].health == 0. || game.retreat.is_some() {
                break;
            }
            game.update(
                1. / 60.,
                Control {
                    attack: true,
                    ..Default::default()
                },
                &world,
            );
            frames += 1;
        }
        println!(
            "hunters={hunters} seconds={:.2} prey_hp={:.0} player_hp={:.0}->{:.0} cooperative_hunts={} daily_income={income}",
            frames as f32 / 60.,
            game.animals[0].health,
            start_hp,
            game.player.health,
            game.stats.cooperative_hunts,
        );
    }
}
