use savanna_pride::{
    game::{Control, Game, Species},
    math::V2,
    pride::Duty,
    world::World,
};

fn main() {
    let world = World::with_solids(vec![]);
    for species in [Species::Buffalo, Species::Giraffe, Species::Elephant] {
        for hunters in [0, 1, 3, 4] {
            let mut game = Game::default();
            // Measure free hunting without story duties or unrelated encounters.
            game.chapter = 24;
            game.territories = [true; 3];
            game.wild.raid_checked = true;
            game.wild.next_event = 600.;
            game.wild.safe_for = [600.; 3];
            game.pride.recruited = hunters > 0;
            // A hunter that has not joined keeps its old duty, so a group case
            // must recruit exactly the lionesses it assigns.
            game.campaign.nara_joined = hunters > 1;
            game.campaign.sisters_joined = hunters > 2;
            game.pride.stores = 24;
            game.player.hunger = 100.;
            game.player.pos = V2::new(0., -40.);
            game.pride.home_duties = [Duty::Idle; 3];
            if hunters > 0 {
                assert!(game.assign_duty(0, Duty::Hunt));
            }
            game.pride.pos = V2::new(-2., -37.);
            for member in 1..hunters {
                assert!(game.assign_duty(member, Duty::Hunt));
                game.pride.companions[member - 1].pos = V2::new(member as f32 * 2., -37.);
            }
            let mut prey = game.animals[0].clone();
            prey.species = species;
            prey.pos = V2::new(0., -35.);
            prey.home = prey.pos;
            prey.health = species.health() - 1.;
            prey.alert = 6.;
            game.animals = vec![prey];
            let mut frames = 0;
            while frames < 3600 && game.animals[0].alive() && game.retreat.is_none() {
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
                "{species:?} companions={hunters} seconds={:.2} prey_hp={:.0} player_hp={:.0} defeated={} assisted={}",
                frames as f32 / 60.,
                game.animals[0].health,
                game.player.health,
                game.retreat.is_some(),
                game.stats.cooperative_hunts
            );
            if species.large() && hunters == 0 {
                assert!(
                    game.retreat.is_some() && game.animals[0].alive(),
                    "solo risk"
                );
                assert!(
                    game.animals[0].health < species.health() - 26.,
                    "the player can reach the body"
                );
            }
            if species.large() && hunters >= 3 {
                assert!(
                    !game.animals[0].alive() && game.retreat.is_none(),
                    "group hunt is winnable"
                );
                assert!(game.stats.cooperative_hunts > 0, "hunters assist the kill");
            }
        }
    }
}
