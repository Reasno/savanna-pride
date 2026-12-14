use super::*;
use crate::drinking::DrinkPhase;

const PREY: [Species; 6] = [
    Species::Gazelle,
    Species::Zebra,
    Species::Warthog,
    Species::Buffalo,
    Species::Giraffe,
    Species::Elephant,
];

fn setup(species: Species, pos: V2) -> Game {
    let mut g = Game::new(1);
    g.chapter = 24;
    g.territories = [true; 3];
    g.player.pos = CAMP;
    g.pride.recruited = false;
    g.wild.raid_checked = true;
    g.wild.next_event = 600.;
    g.animals = vec![Animal::new(80, species, pos, 0.)];
    g
}

#[test]
fn camp_guard_covers_whole_bodies_and_segments_for_every_prey_species() {
    for species in PREY {
        let radius = species.camp_clearance();
        let from = CAMP + V2::new(radius + 1., 0.);
        assert!(!species.camp_step(from, CAMP));
        assert!(!species.camp_step(from, CAMP - V2::new(radius + 1., 0.)));
        let edge = species.camp_position(from, CAMP);
        assert!((edge.dist(CAMP) - radius).abs() < 0.001);
        for yaw in [0., 0.8, 1.6, 3.2, 5.] {
            let body = species.body();
            for along in [-body.back, 0., body.front] {
                assert!(
                    (edge + V2::from_angle(yaw) * along).dist(CAMP) - body.radius
                        >= crate::habitat::CAMP_PREY_RADIUS - 0.001
                );
            }
        }
    }
}

#[test]
fn saved_prey_walk_out_continuously_then_keep_out_at_multiple_frame_rates() {
    let world = World::new();
    for species in PREY {
        for dt in [1. / 30., 1. / 60., 1. / 120.] {
            let original = CAMP + V2::new(-12., -8.);
            let g = setup(species, original);
            let mut g: Game = serde_json::from_slice(&serde_json::to_vec(&g).unwrap()).unwrap();
            assert_eq!(g.animals[0].pos, original);
            let mut minimum = original.dist(CAMP);
            for _ in 0..(12. / dt) as usize {
                let before = g.animals[0].pos;
                g.update_animals(dt, &world);
                let a = &g.animals[0];
                assert!(a.pos.dist(before) < 0.45, "{species:?} jumped");
                assert!(
                    a.pos.dist(CAMP) >= minimum - 0.001,
                    "{species:?} moved inward"
                );
                minimum = a.pos.dist(CAMP).min(species.camp_clearance());
            }
            assert!(
                g.animals[0].pos.dist(CAMP) >= species.camp_clearance() - 0.001,
                "{species:?} failed to leave at {dt}: {:?}",
                g.animals[0].pos
            );
            assert!(g.animals[0].home.dist(CAMP) > species.camp_clearance());
        }
    }
}

#[test]
fn wandering_fleeing_stagger_and_crowding_cannot_push_prey_into_camp() {
    let world = World::with_solids(vec![]);
    for species in PREY {
        let radius = species.camp_clearance();
        for mode in 0..4 {
            let pos = CAMP + V2::new(radius + 0.1, 0.);
            let mut g = setup(species, pos);
            g.animals[0].home = CAMP + V2::new(radius + 0.5, 0.);
            if mode == 1 {
                g.player.pos = pos + V2::new(5., 0.);
                g.animals[0].alert = 10.;
            } else if mode == 2 {
                g.animals[0].stun = 2.;
                g.animals[0].knock = V2::new(-12., 0.);
            } else if mode == 3 {
                g.player.pos = pos + V2::new(0.3, 0.);
                g.animals
                    .push(Animal::new(81, Species::Hyena, pos + V2::new(0.2, 0.), 0.));
            }
            for _ in 0..240 {
                g.update_animals(1. / 60., &world);
                g.separate_bodies(&world);
                assert!(
                    g.animals[0].pos.dist(CAMP) >= radius - 0.001,
                    "{species:?}, mode {mode}"
                );
            }
        }
    }
}

#[test]
fn migration_and_drinking_routes_go_around_the_den() {
    let world = World::with_solids(vec![]);
    for species in PREY {
        let radius = species.camp_clearance();
        for drinking in [false, true] {
            if drinking && species.large() {
                continue;
            }
            let from = if drinking {
                CAMP + V2::new(-radius - 1., -6.)
            } else {
                CAMP + V2::new(-radius - 3., 0.)
            };
            let mut g = setup(species, from);
            let target = if drinking {
                CAMP + V2::new(-radius + 3., 12.)
            } else {
                CAMP + V2::new(radius + 3., 0.)
            };
            g.animals[0].home = target;
            if drinking {
                g.animals[0].drinking.phase = DrinkPhase::Returning;
            } else {
                g.animals[0].arrival = Some(target);
            }
            for _ in 0..7200 {
                g.update_animals(1. / 60., &world);
                assert!(g.animals[0].pos.dist(CAMP) >= radius - 0.001);
                if g.animals[0].pos.dist(target) < 0.6 {
                    break;
                }
            }
            assert!(
                g.animals[0].pos.dist(target) < 0.6,
                "{species:?} route stalled (drinking={drinking}) at {:?}",
                g.animals[0].pos
            );
        }
    }
}

#[test]
fn initial_prey_stay_out_and_carcasses_and_predators_keep_their_rules() {
    let initial = Game::new(1);
    for a in initial
        .animals
        .iter()
        .filter(|a| a.alive() && !a.species.predator())
    {
        assert!(a.pos.dist(CAMP) >= a.species.camp_clearance());
    }
    let world = World::new();
    let mut g = setup(Species::Gazelle, CAMP + V2::new(-4., -8.));
    let before = g.animals[0].pos;
    g.animals[0].health = 0.;
    g.animals[0].corpse = 120.;
    g.animals[0].food = 1;
    g.update_animals(1. / 60., &world);
    g.separate_bodies(&world);
    assert_eq!(g.animals[0].pos, before);
    assert_eq!(g.animals[0].food, 1);
    for species in [Species::Hyena, Species::Nomad, Species::Rival] {
        let mut g = setup(species, CAMP + V2::new(-8., 0.));
        let before = g.animals[0].pos;
        let access = g.access();
        assert!(!g.animals[0].leave_camp(1. / 60., &world, access));
        assert_eq!(g.animals[0].pos, before);
        assert!(species.camp_step(CAMP + V2::new(30., 0.), CAMP));
    }
}
