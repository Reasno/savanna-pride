use savanna_pride::{
    campaign::{EAST_BANK_TRAIL, OPEN_EAST, OPEN_NORTH, WaterPact},
    content::{CUB, CUB_TRACK, NACRE_FORD},
    game::*,
    math::V2,
    world::World,
};

fn shore_crossing(world: &World, start_time: f32, route: &str, waypoints: &[V2]) {
    let mut game = Game::default();
    game.chapter = OPEN_EAST;
    game.territories[0] = true;
    game.pride.recruited = true;
    game.pride.stores = 2;
    game.player.pos = EAST_BANK_TRAIL[0];
    game.pride.pos = game.player.pos + V2::new(-2., -2.);
    game.player.health = 66.;
    game.player.hunger = 60.;
    game.time = start_time;
    game.campaign.supply_clock = f64::from(start_time);
    let mut hits = Vec::new();
    let mut furthest: f32 = 0.;
    for &waypoint in waypoints {
        for _ in 0..660 {
            let delta = waypoint - game.player.pos;
            if delta.len() < 1.3 || game.retreat.is_some() {
                break;
            }
            let hp = game.player.health;
            game.update(
                1. / 60.,
                Control {
                    movement: delta.unit(),
                    ..Control::default()
                },
                world,
            );
            for a in &game.animals {
                if a.species == Species::Hyena && a.alert > 0. {
                    furthest = furthest.max(a.pos.dist(a.home));
                }
            }
            if game.player.health < hp - 0.1 {
                let attacker = game
                    .animals
                    .iter()
                    .filter(|a| a.species == Species::Hyena && a.alive() && a.cooldown > 1.25)
                    .min_by(|a, b| {
                        a.pos
                            .dist(game.player.pos)
                            .total_cmp(&b.pos.dist(game.player.pos))
                    });
                if let Some(a) = attacker {
                    hits.push((
                        a.id,
                        [a.home.x.round() as i32, a.home.z.round() as i32],
                        a.pos.dist(a.home).round() as u32,
                    ));
                }
            }
        }
    }
    println!(
        "shore {route} at={start_time:3.0} seconds={:.2} health={:.0} stamina={:.0} defeats={} arrived={} furthest_pursuit={furthest:.1} hits={hits:?}",
        game.time - start_time,
        game.player.health,
        game.player.stamina,
        game.stats.defeats,
        game.player.pos.dist(*waypoints.last().unwrap()) < 2.,
    );
}

fn cub_rescue(world: &World, start_time: f64) {
    let mut game = Game::default();
    game.chapter = 7;
    game.territories[0] = true;
    game.campaign.supply_clock = start_time;
    game.pride.recruited = true;
    game.pride.stores = 2;
    game.player.pos = EAST_BANK_TRAIL[2];
    game.pride.pos = game.player.pos + V2::new(-2., 2.);
    game.player.health = 66.;
    game.player.hunger = 60.;
    let mut alerted = false;
    for _ in 0..1500 {
        let target = if game.chapter == 7 {
            CUB_TRACK
        } else {
            game.objective_pos()
        };
        let ready = game.context().0 == "X  Rescue the cub";
        let delta = target - game.player.pos;
        game.update(
            1. / 60.,
            Control {
                movement: if ready { V2::default() } else { delta.unit() },
                stalk: true,
                interact: ready,
                ..Default::default()
            },
            world,
        );
        alerted |= game
            .animals
            .iter()
            .any(|a| matches!(a.id, 4 | 5) && a.alert > 0.);
        if game.pride.cub || game.retreat.is_some() {
            break;
        }
    }
    println!(
        "cub at={start_time:3.0} seconds={:.2} hp={:.0} rescued={} alerted={alerted} food={} distance={:.1} prompt={}",
        f64::from(game.time) - start_time,
        game.player.health,
        game.pride.cub,
        game.pride.stores,
        game.player.pos.dist(CUB),
        game.context().0
    );
}

fn reed_crossing(world: &World, tactical: bool) {
    let mut game = Game::default();
    game.chapter = 10;
    game.territories[0] = true;
    game.pride.recruited = true;
    game.pride.cub = true;
    game.pride.stores = 2;
    game.player.pos = NACRE_FORD + V2::new(3., 0.);
    game.pride.pos = NACRE_FORD;
    game.player.health = 66.;
    game.player.hunger = 60.;
    game.campaign.supply_clock = 90.;
    let mut swings = 0;
    let mut evades = 0;
    let mut scares = 0;
    let mut last_evade = 0.;
    let mut ticks = 0;
    for tick in 0..3600 {
        let enemies = || {
            game.animals
                .iter()
                .filter(|a| a.alive() && (210..220).contains(&a.id))
        };
        let Some(target) = enemies().min_by(|a, b| {
            a.pos
                .dist(game.player.pos)
                .total_cmp(&b.pos.dist(game.player.pos))
        }) else {
            if tick > 0 {
                break;
            }
            game.update(1. / 60., Control::default(), world);
            continue;
        };
        let delta = target.pos - game.player.pos;
        let threat = enemies()
            .find(|a| a.windup > 0. && a.windup < 0.22 && a.pos.dist(game.player.pos) < 5.5);
        let roar = tactical
            && game.objective_hint().0.starts_with("Y")
            && game.player.stamina >= 20.
            && game.player.roar == 0.;
        let evade = !roar
            && tactical
            && tick as f32 >= last_evade
            && game.player.stamina >= 9.
            && threat.is_some();
        let attack = !roar
            && !evade
            && (!tactical || !enemies().any(|a| a.windup > 0.))
            && delta.len() < 4.1;
        let movement = if let Some(a) = threat.filter(|_| evade) {
            let to = a.pos - game.player.pos;
            V2::new(to.z, -to.x).unit()
        } else if delta.len() > 3.35 || delta.unit().dot(V2::from_angle(game.player.yaw)) < 0.68 {
            delta.unit()
        } else {
            V2::default()
        };
        if evade {
            last_evade = tick as f32 + 47.;
            evades += 1;
        }
        scares += u32::from(roar);
        if attack && game.player.attack == 0. && game.player.stamina >= 6. {
            swings += 1;
        }
        game.update(
            1. / 60.,
            Control {
                movement,
                jump: evade,
                attack,
                roar,
                ..Default::default()
            },
            world,
        );
        ticks = tick + 1;
        if game.retreat.is_some() {
            break;
        }
    }
    let remaining: Vec<_> = game
        .animals
        .iter()
        .filter(|a| a.alive() && (210..220).contains(&a.id))
        .map(|a| (a.id, a.health))
        .collect();
    println!(
        "ford tactical={tactical} seconds={:.2} hp={:.0} stamina={:.0} defeats={} swings={swings} evades={evades} roars={scares} remaining={remaining:?}",
        ticks as f32 / 60.,
        game.player.health,
        game.player.stamina,
        game.stats.defeats,
    );
}

fn nara_approach(world: &World, start_time: f64) {
    let mut game = Game::default();
    game.chapter = 9;
    game.territories[0] = true;
    game.pride.recruited = true;
    game.pride.cub = true;
    game.pride.stores = 2;
    game.player.pos = V2::new(61., -25.8);
    game.pride.pos = game.player.pos + V2::new(-2., 1.);
    game.player.health = 66.;
    game.player.hunger = 58.;
    game.campaign.supply_clock = start_time;
    for _ in 0..60 {
        game.update(1. / 60., Control::default(), world);
    }
    let mut hits = Vec::new();
    for _ in 0..1200 {
        let target = game.objective_pos();
        let delta = target - game.player.pos;
        if game.story_interaction_ready() || game.retreat.is_some() {
            break;
        }
        let hp = game.player.health;
        game.update(
            1. / 60.,
            Control {
                movement: delta.unit(),
                stalk: true,
                ..Default::default()
            },
            world,
        );
        if game.player.health < hp - 0.1 {
            hits.push((
                [
                    game.player.pos.x.round() as i32,
                    game.player.pos.z.round() as i32,
                ],
                game.animals
                    .iter()
                    .filter(|a| {
                        a.alive()
                            && a.species.dangerous()
                            && a.pos.dist(game.player.pos) < 6.
                            && a.cooldown > 1.2
                    })
                    .map(|a| a.id)
                    .collect::<Vec<_>>(),
            ));
        }
    }
    println!(
        "meet at={start_time} hp={:.0} defeats={} reached={} hits={hits:?}",
        game.player.health,
        game.stats.defeats,
        game.story_interaction_ready()
    );
}

fn scout_splitrock(world: &World, start_time: f64) {
    let mut game = Game::default();
    game.chapter = 12;
    game.territories = [true, true, false];
    game.pride.recruited = true;
    game.pride.cub = true;
    game.pride.stores = 7;
    game.player.pos = V2::new(5.4, 6.15);
    game.pride.pos = V2::new(3.1, 4.2);
    game.player.health = 42.;
    game.player.hunger = 52.;
    game.campaign.supply_clock = start_time;
    game.wild.dens_seen[1] = true;
    game.wild.safe_for[1] = 540.;
    let mut visits = Vec::new();
    let mut hits = Vec::new();
    for _ in 0..4200 {
        if game.chapter >= 15 || game.retreat.is_some() {
            break;
        }
        let objective = game.objective_pos();
        let delta = objective - game.player.pos;
        if !visits.contains(&objective) {
            visits.push(objective);
        }
        let hp = game.player.health;
        game.update(
            1. / 60.,
            Control {
                movement: if delta.len() > 0.35 {
                    delta.unit()
                } else {
                    V2::default()
                },
                stalk: delta.len() < 15.,
                interact: game.story_interaction_ready(),
                ..Default::default()
            },
            world,
        );
        if game.player.health < hp - 0.1 {
            hits.push((
                game.player.pos,
                game.animals
                    .iter()
                    .filter(|a| a.alive() && a.pos.dist(game.player.pos) < 6. && a.cooldown > 1.2)
                    .map(|a| a.id)
                    .collect::<Vec<_>>(),
            ));
        }
    }
    println!(
        "spring at={start_time} seconds={:.1} chapter={} hp={:.0} food={} position={:?} visits={visits:?} hits={hits:?}",
        f64::from(game.time) - start_time,
        game.chapter,
        game.player.health,
        game.pride.stores,
        game.player.pos,
    );
}

fn herd_at_bend(world: &World, walking: bool) {
    let mut game = Game::showcase("journey-herd");
    game.player.pos = V2::new(-0.455, -41.099);
    let mut seconds = 0.;
    for _ in 0..680 {
        if game.chapter != 15 || game.retreat.is_some() {
            break;
        }
        let delta = game.objective_pos() - game.player.pos;
        game.update(
            1. / 60.,
            Control {
                movement: if walking {
                    delta.unit() * (delta.len() / 0.55).min(1.)
                } else {
                    V2::default()
                },
                ..Default::default()
            },
            world,
        );
        seconds += 1. / 60.;
    }
    println!(
        "herd walking={walking} seconds={seconds:.2} chapter={} pos={:?} route={:?}",
        game.chapter,
        game.player.pos,
        game.herd_route(),
    );
}

fn northern_journey(world: &World, pact: WaterPact, start_time: f64, stalk: bool) {
    let mut game = Game::default();
    game.chapter = OPEN_NORTH;
    game.territories = [true; 3];
    game.campaign.pact = pact;
    game.campaign.supply_clock = start_time;
    game.pride.recruited = true;
    game.pride.cub = true;
    game.pride.cub_fed = 6;
    game.pride.stores = savanna_pride::provisions::FOOD_MISSIONS[2].target;
    game.player.pos = V2::new(-22., -47.);
    game.pride.pos = V2::new(-20., -44.);
    game.player.health = 45.;
    game.player.hunger = 65.;
    let mut milestones = Vec::new();
    let mut hits = Vec::new();
    let mut travel = 0.;
    let mut total = 0.;
    let mut last_hp = game.player.health;
    let mut share_basis = None;
    let mut rushed = false;
    let mut dodges = 0;
    for _ in 0..9600 {
        if game.retreat.is_some() || game.chapter == 24 {
            break;
        }
        let chapter = game.chapter;
        let pos = game.player.pos;
        let to = game.objective_pos() - pos;
        let ready = game.story_interaction_ready();
        if chapter == 21 && game.player.health < 53. && game.wild.meal_cooldown == 0. {
            game.eat();
        }
        let mut control = Control {
            movement: if ready {
                V2::default()
            } else {
                to.unit() * (to.len() / 0.6).min(1.)
            },
            interact: ready,
            stalk: stalk && chapter != 21 && chapter != 23,
            ..Default::default()
        };
        if chapter == 21 {
            let king = game
                .animals
                .iter()
                .find(|a| a.species == Species::Rival)
                .unwrap();
            let to = king.pos - pos;
            let threat = king.windup > 0. && king.windup < if king.rush { 0.47 } else { 0.18 }
                || king.charge > 0. && to.len() < 8.;
            rushed |= king.charge > 0.;
            if threat {
                let side = V2::new(king.yaw.cos(), -king.yaw.sin());
                let first = if (pos - king.pos).dot(side) > 0. {
                    side
                } else {
                    side * -1.
                };
                let direction = [first, first * -1.].into_iter().find(|&d| {
                    let end = pos + d * 1.7;
                    world.body_clear(end, d.angle(), savanna_pride::world::Body::LION)
                });
                control.movement = direction.unwrap_or(first);
                control.jump = game.player.jump == 0. && game.player.stamina >= 9.;
                dodges += u32::from(control.jump);
            } else {
                let facing = to.unit().dot(V2::from_angle(game.player.yaw));
                control.movement = if to.len() > 3.9 || facing < 0.7 {
                    to.unit()
                } else {
                    V2::default()
                };
                control.attack = to.len() < 5.1 && king.cooldown >= 0.66;
            }
        }
        if chapter == 20 && ready {
            share_basis = Some(game.food_today().shared);
        }
        game.update(1. / 60., control, world);
        total += 1. / 60.;
        if chapter <= 20 {
            travel += pos.dist(game.player.pos);
        }
        if game.player.health < last_hp - 1. {
            hits.push((
                chapter,
                game.player.health.round() as i32,
                game.animals
                    .iter()
                    .filter(|a| a.pos.dist(game.player.pos) < 7. && a.alert > 0.)
                    .map(|a| (a.id, a.species, a.home))
                    .collect::<Vec<_>>(),
            ));
        }
        last_hp = game.player.health;
        if game.chapter != chapter {
            milestones.push((
                game.chapter,
                game.player.pos,
                game.player.health.round() as i32,
            ));
        }
    }
    let boss = game.animals.iter().find(|a| a.species == Species::Rival);
    println!(
        "north {pact:?} at={start_time} stalk={stalk} seconds={total:.2} travel_to_boss={travel:.1} chapter={} hp={:.0} food={} shared={} charged={rushed} dodges={dodges} defeats={} pos={:?} objective={:?} boss={:?} milestones={milestones:?} hits={hits:?}",
        game.chapter,
        game.player.health,
        game.pride.stores,
        game.food_today().shared - share_basis.unwrap_or(0),
        game.stats.defeats,
        game.player.pos,
        game.objective_pos(),
        boss.map(|a| (a.health, a.pos)),
    );
}

fn opening_ambush(world: &World, start_time: f64) {
    let mut game = Game::default();
    game.chapter = 3;
    game.campaign.supply_clock = start_time;
    game.pride.recruited = true;
    game.player.pos = V2::new(-28.3, -5.2);
    game.player.hunger = 65.;
    let mut attackers = Vec::new();
    let mut setup = true;
    let mut camera_turn = 165;
    for i in 0..1920 {
        if game.chapter == 4 || game.retreat.is_some() {
            break;
        }
        let delta = V2::new(-32., 9.) - game.player.pos;
        let c = if i < 240 {
            Control::default()
        } else if setup && delta.len() > 8.5 {
            Control {
                movement: delta.unit(),
                stalk: true,
                ..Control::default()
            }
        } else {
            setup = false;
            let zebra = game.animals.iter().find(|a| a.id == 103).unwrap();
            let delta = zebra.pos - game.player.pos;
            if camera_turn > 0 {
                camera_turn -= 1;
                Control::default()
            } else {
                Control {
                    movement: delta.unit(),
                    attack: delta.len() < if zebra.sena_hit { 3.5 } else { 4.2 },
                    sprint: !zebra.sena_hit,
                    ..Control::default()
                }
            }
        };
        let before = game.player.health;
        game.update(1. / 60., c, world);
        if game.player.health < before - 1. {
            attackers.extend(
                game.animals
                    .iter()
                    .filter(|a| {
                        a.alive()
                            && a.species.dangerous()
                            && a.pos.dist(game.player.pos) < 5.5
                            && a.cooldown >= 1.1
                    })
                    .map(|a| (a.id, a.home)),
            );
        }
    }
    println!(
        "ambush at={start_time:.0} chapter={} hp={:.0} time={:.2} player={:?} zebra={:?} attackers={attackers:?}",
        game.chapter,
        game.player.health,
        game.time - start_time as f32,
        game.player.pos,
        game.animals
            .iter()
            .find(|a| a.id == 103)
            .map(|a| (a.pos, a.health, a.sena_hit))
    );
}

fn thorn_outpost(world: &World, tactical: bool) {
    let mut g = Game::showcase("outpost");
    let camp = savanna_pride::wild::RIVAL_DENS[0].pos;
    let before = g.raid_chance(None);
    let mut elapsed = 0.;
    for tick in 0..2700 {
        if g.wild.secured[0] || g.retreat.is_some() {
            break;
        }
        let p = g.player.pos;
        let enemies = || {
            g.animals
                .iter()
                .filter(|a| (200..210).contains(&a.id) && a.alive())
        };
        let nearest = enemies().min_by(|a, b| a.pos.dist(p).total_cmp(&b.pos.dist(p)));
        let mut c = Control::default();
        if let Some(a) = nearest {
            let to = a.pos - p;
            if to.len() > 3.4 || to.unit().dot(V2::from_angle(g.player.yaw)) < 0.68 {
                c.movement = to.unit();
            }
            if tactical && g.context().0 == "Y  Drive off wounded guards" {
                c.roar = true;
            } else if let Some(strike) = enemies().find(|a| {
                tactical && (0.0..0.22).contains(&a.windup) && a.windup > 0. && a.pos.dist(p) < 5.2
            }) {
                let attack = strike.pos - p;
                c.movement = V2::new(attack.z, -attack.x).unit();
                c.jump = g.player.jump == 0. && g.player.stamina >= 9.;
            } else {
                c.attack = to.len() <= 4.15
                    && (!tactical || !enemies().any(|a| a.windup > 0. && a.pos.dist(p) < 5.));
            }
        } else {
            if p.dist(camp) > 5. {
                c.movement = (camp - p).unit();
            }
            c.roar = g.context().0 == "Y  Secure the outpost";
        }
        g.update(1. / 60., c, world);
        elapsed = (tick + 1) as f32 / 60.;
    }
    println!(
        "thorn tactical={tactical} seconds={elapsed:.2} hp={:.0} food={} risk={before}->{} secured={} defeats={}",
        g.player.health,
        g.pride.stores,
        g.raid_chance(None),
        g.wild.secured[0],
        g.stats.defeats
    );
}

fn dodge_controls() {
    let world = World::with_solids(vec![]);
    for hz in [20, 30, 60] {
        let dt = 1. / hz as f32;
        for (name, movement, held) in [
            ("tap", V2::new(1., 0.), false),
            ("held", V2::new(1., 0.), true),
            ("neutral", V2::default(), false),
        ] {
            let mut g = Game::new(1);
            g.animals.clear();
            g.player.pos = V2::new(0., -22.);
            let start = g.player.pos;
            g.update(
                dt,
                Control {
                    jump: true,
                    movement,
                    ..Default::default()
                },
                &world,
            );
            while g.player.evade > 0. {
                g.update(
                    dt,
                    Control {
                        movement: if held { movement } else { V2::default() },
                        ..Default::default()
                    },
                    &world,
                );
            }
            let displacement = g.player.pos - start;
            println!(
                "dodge hz={hz} {name} travel={:.2} dx={:.2} dz={:.2}",
                displacement.len(),
                displacement.x,
                displacement.z,
            );
        }
    }
}

fn main() {
    let world = World::with_solids(vec![]);
    for species in [
        Species::Warthog,
        Species::Buffalo,
        Species::Hyena,
        Species::Rival,
    ] {
        for tactical in [false, true] {
            let mut g = Game::new(1);
            g.chapter = savanna_pride::campaign::BOSS_CHAPTER;
            g.story.chapter = g.chapter;
            g.player.hunger = 90.;
            g.player.pos = V2::new(0., -39.);
            g.player.yaw = 0.;
            let mut enemy = g
                .animals
                .iter()
                .find(|a| a.species == species)
                .unwrap()
                .clone();
            enemy.pos = V2::new(0., -35.5);
            enemy.home = enemy.pos;
            enemy.yaw = std::f32::consts::PI;
            enemy.alert = 8.;
            g.animals = vec![enemy];
            let mut frames = 0;
            let mut dodged_commitment = false;
            while frames < 3600 && g.animals[0].alive() && g.stats.defeats == 0 {
                let enemy = &g.animals[0];
                let delta = enemy.pos - g.player.pos;
                if tactical && species == Species::Rival {
                    let committed = enemy.windup > 0. || enemy.charge > 0.;
                    let in_danger = g
                        .combat_hint(&world)
                        .is_some_and(|h| matches!(h.cue, CombatCue::Dodge | CombatCue::Sidestep));
                    let danger_now = in_danger
                        && (enemy.charge > 0.
                            || enemy.windup < if enemy.rush { 0.4 } else { 0.28 });
                    if !committed {
                        dodged_commitment = false;
                    }
                    let side = V2::new(enemy.yaw.cos(), -enemy.yaw.sin());
                    let jump = danger_now
                        && !dodged_commitment
                        && g.player.jump == 0.
                        && g.player.stamina >= 9.;
                    dodged_commitment |= jump;
                    let movement = if danger_now {
                        if delta.dot(side) > 0. {
                            side * -1.
                        } else {
                            side
                        }
                    } else if !committed
                        && (delta.len() > 3.8
                            || delta.unit().dot(V2::from_angle(g.player.yaw)) < 0.7)
                    {
                        delta.unit()
                    } else {
                        V2::default()
                    };
                    g.update(
                        1. / 60.,
                        Control {
                            movement,
                            jump,
                            attack: !committed && enemy.cooldown > 0.99 && delta.len() < 4.8,
                            ..Default::default()
                        },
                        &world,
                    );
                    frames += 1;
                    continue;
                }
                let dodging = tactical
                    && (enemy.windup > 0. && enemy.windup < if enemy.rush { 0.5 } else { 0.16 }
                        || enemy.charge > 0.);
                let movement = if dodging {
                    V2::new(delta.z, -delta.x).unit()
                } else if delta.len() > 3.6 || delta.unit().dot(V2::from_angle(g.player.yaw)) < 0.7
                {
                    delta.unit()
                } else {
                    V2::default()
                };
                g.update(
                    1. / 60.,
                    Control {
                        movement,
                        attack: !dodging,
                        jump: dodging,
                        ..Default::default()
                    },
                    &world,
                );
                frames += 1;
            }
            println!(
                "{species:?} tactical={tactical} seconds={:.2} health={:.1} stamina={:.1} defeats={} killed={} food={}",
                frames as f32 / 60.,
                g.player.health,
                g.player.stamina,
                g.stats.defeats,
                !g.animals[0].alive(),
                g.animals[0].food
            );
        }
    }
    let mut g = Game::new(1);
    g.animals.clear();
    g.pride.stores = 4;
    g.player.health = 50.;
    for _ in 0..36_000 {
        g.update(1. / 60., Control::default(), &world);
        if g.player.hunger < 25. && g.pride.stores > 0 {
            g.eat();
        }
    }
    println!(
        "10min expedition: hunger={:.1} food={} health={:.1}",
        g.player.hunger, g.pride.stores, g.player.health
    );
    let terrain = World::new();
    for (name, route) in [
        (
            "direct",
            &[
                V2::new(-7., 20.),
                V2::new(16., 5.),
                V2::new(29., -5.),
                V2::new(37., -12.),
            ][..],
        ),
        ("trail", &EAST_BANK_TRAIL[1..]),
    ] {
        for time in [30., 60., 90.] {
            shore_crossing(&terrain, time, name, route);
        }
    }
    for time in [30., 60., 90., 120., 150.] {
        cub_rescue(&terrain, time);
    }
    for tactical in [false, true] {
        reed_crossing(&terrain, tactical);
    }
    for time in [0., 70., 95., 120., 150.] {
        nara_approach(&terrain, time);
    }
    for time in [90., 130., 175.] {
        scout_splitrock(&terrain, time);
    }
    for walking in [false, true] {
        herd_at_bend(&terrain, walking);
    }
    for pact in [WaterPact::Shared, WaterPact::Separate] {
        for time in [120., 180., 240.] {
            for stalk in [false, true] {
                northern_journey(&terrain, pact, time, stalk);
            }
        }
    }
    for t in [15., 25., 35., 45., 55., 75., 95.] {
        opening_ambush(&terrain, t);
    }
    for tactical in [false, true] {
        thorn_outpost(&terrain, tactical);
    }
    dodge_controls();
}
