use crate::{
    content::CAMP,
    food::FoodIn,
    game::Game,
    math::V2,
    pride::Duty,
    world::{Body, World},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct SoloHunter {
    target: Option<u32>,
    search: u32,
    recovering: bool,
    rest_site: Option<V2>,
}

impl Game {
    /// Scripted rendezvous and healthy followers can recover while waiting in the field.
    pub(crate) fn heal_waiting_hunters(&mut self, dt: f32, world: &World) {
        let cap = 120. + self.player.skills[2] as f32 * 12.;
        for i in 0..4 {
            if !self.hunter_available(i)
                || self.hunter_recovering(i)
                || !(self.hunter_on_mission(i) || self.duty(i) == Duty::Hunt)
            {
                continue;
            }
            let (pos, _, hp) = self.worker_pose(i);
            let (speed, cooldown) = if i == 0 {
                (self.pride.speed, self.pride.cooldown)
            } else {
                let c = &self.pride.companions[i - 1];
                (c.speed, c.cooldown)
            };
            if hp >= cap
                || speed >= 0.2
                || cooldown > 0.
                || self
                    .animals
                    .iter()
                    .any(|a| a.active() && a.alert > 0. && a.pos.dist(pos) < 14.)
                || !world.rest_ground(
                    pos,
                    Body::LION.scaled(if i == 0 {
                        0.86
                    } else {
                        crate::game::Companion::scale(i)
                    }),
                )
            {
                continue;
            }
            let hp = (hp + dt * 4.).min(cap);
            if i == 0 {
                self.pride.health = hp;
            } else {
                self.pride.companions[i - 1].health = hp;
            }
        }
    }
    pub fn hunter_recovering(&self, member: usize) -> bool {
        self.hunter_available(member)
            && !self.hunter_on_mission(member)
            && (self.solo_hunters[member].recovering || self.worker_pose(member).2 <= 10.)
    }
    pub(crate) fn solo_state_valid(&self) -> bool {
        self.solo_hunters
            .iter()
            .all(|h| h.target.is_none_or(|id| id < 100) && h.rest_site.is_none_or(|p| p.finite()))
    }
    pub fn hunter_resting(&self, member: usize) -> bool {
        let (pos, _, health) = self.worker_pose(member);
        if self.chapter == 23 {
            let speed = if member == 0 {
                self.pride.speed
            } else {
                self.pride.companions[member - 1].speed
            };
            return self.hunter_available(member) && pos.dist(CAMP) < 12. && speed < 0.2;
        }
        self.hunter_available(member)
            && !self.hunter_on_mission(member)
            && (self.solo_hunters[member].recovering
                || health <= 10.
                || self.active_duty(member) == Duty::Idle && pos.dist(CAMP) < 13.)
            && if member == 0 {
                self.pride.speed < 0.2
            } else {
                self.pride.companions[member - 1].speed < 0.2
            }
    }

    fn worker_pose(&self, member: usize) -> (V2, f32, f32) {
        if member == 0 {
            (self.pride.pos, self.pride.yaw, self.pride.health)
        } else {
            let c = &self.pride.companions[member - 1];
            (c.pos, c.yaw, c.health)
        }
    }

    pub(crate) fn update_worker(&mut self, member: usize, dt: f32, world: &World) -> bool {
        if !self.hunter_available(member) || self.hunter_on_mission(member) {
            return false;
        }
        let duty = self.active_duty(member);
        let (pos, yaw, health) = self.worker_pose(member);
        if health <= 10. {
            if !self.solo_hunters[member].recovering {
                self.solo_hunters[member].rest_site = None;
            }
            self.solo_hunters[member].recovering = true;
        }
        let recovering = self.solo_hunters[member].recovering;
        if duty == Duty::Hunt && !recovering {
            self.solo_hunters[member].rest_site = None;
            self.solo_hunters[member].target = None;
            return false;
        }
        let access = self.access();
        let body = Body::LION.scaled(if member == 0 {
            0.86
        } else {
            crate::game::Companion::scale(member)
        });
        let origin = if recovering {
            pos
        } else {
            crate::pride::hunter_home(member)
        };
        let home = if recovering || duty == Duty::Idle {
            let site = self.solo_hunters[member]
                .rest_site
                .filter(|p| {
                    (recovering || p.dist(origin) < 12.)
                        && world.rest_ground(*p, body)
                        && access.contains(*p)
                })
                .unwrap_or_else(|| world.rest_site(origin, body, access));
            self.solo_hunters[member].rest_site = Some(site);
            site
        } else {
            self.solo_hunters[member].rest_site = None;
            world.resolve_body(origin, yaw, body)
        };
        let working = !recovering;
        let solo = working && duty == Duty::Forage && self.pride.stores < self.food_capacity();
        let guard = working && duty == Duty::Guard;
        let target = if solo {
            let eligible = |a: &crate::game::Animal| {
                a.id < 100
                    && a.active()
                    && a.species.food() > 0
                    && a.departure.is_none()
                    && a.arrival.is_none()
                    && access.contains(a.pos)
                    && access.contains(a.home)
                    && !self
                        .solo_hunters
                        .iter()
                        .enumerate()
                        .any(|(i, h)| i != member && h.target == Some(a.id))
            };
            self.animals
                .iter()
                .position(|a| eligible(a) && Some(a.id) == self.solo_hunters[member].target)
                .or_else(|| {
                    self.animals
                        .iter()
                        .enumerate()
                        .filter(|(_, a)| eligible(a) && a.pos.dist(pos) < 28.)
                        .min_by(|(_, a), (_, b)| a.pos.dist(pos).total_cmp(&b.pos.dist(pos)))
                        .map(|(i, _)| i)
                })
        } else if guard {
            self.raid_target(pos)
        } else {
            None
        };
        self.solo_hunters[member].target = target.filter(|_| solo).map(|i| self.animals[i].id);
        let destination = if let Some(i) = target {
            self.animals[i].pos
        } else if solo {
            let sites: Vec<_> = self
                .animals
                .iter()
                .filter(|a| {
                    a.id < 100
                        && a.species.food() > 0
                        && access.contains(a.home)
                        && a.departure.is_none()
                })
                .map(|a| a.home)
                .collect();
            if sites.is_empty() {
                home
            } else {
                let i = (self.solo_hunters[member].search as usize + member * 3) % sites.len();
                if pos.dist(sites[i]) < 3. {
                    self.solo_hunters[member].search =
                        self.solo_hunters[member].search.wrapping_add(1);
                }
                sites[i]
            }
        } else if guard {
            CAMP + V2::new(0., -8.)
                + V2::from_angle(self.motion_phase * 0.18 + member as f32 * 1.7) * 5.
        } else {
            home
        };
        let distance = pos.dist(destination);
        let stop = if recovering || duty == Duty::Idle {
            0.12
        } else {
            1.4
        };
        let step = (dt * if target.is_some() { 8.1 } else { 4.2 }).min((distance - stop).max(0.));
        let (next, heading) = if recovering
            && (!world.body_clear(pos, yaw, body) || !access.body_clear(pos, yaw, body))
        {
            // Ordinary steering requires each step to finish clear. A saved
            // pose across a cliff edge may need several steps just to get clear.
            let safe = world.resolve_body_with_limits(pos, yaw, body, access.east, access.north);
            let escape = safe - pos;
            if world.body_clear(safe, yaw, body) && access.body_clear(safe, yaw, body) {
                self.solo_hunters[member].rest_site = None;
                (pos + escape.unit() * escape.len().min(dt * 4.2), yaw)
            } else {
                (pos, yaw)
            }
        } else if step == 0. {
            (pos, yaw)
        } else if member == 0 {
            world.navigate(
                access,
                &mut self.pride.navigation,
                pos,
                yaw,
                destination,
                step,
                body,
                dt,
                |_| true,
            )
        } else {
            world.navigate(
                access,
                &mut self.pride.companions[member - 1].navigation,
                pos,
                yaw,
                destination,
                step,
                body,
                dt,
                |_| true,
            )
        };
        let speed = next.dist(pos) / dt;
        let cooldown = if member == 0 {
            &mut self.pride.cooldown
        } else {
            &mut self.pride.companions[member - 1].cooldown
        };
        *cooldown = (*cooldown - dt).max(0.);
        let ready = *cooldown == 0.;
        let cap = 120. + self.player.skills[2] as f32 * 12.;
        let healing = if recovering || duty == Duty::Idle {
            next.dist(home) < 1. && speed < 0.2 && world.rest_ground(next, body)
        } else {
            next.dist(home) < 2. || guard && target.is_none() && next.dist(CAMP) < 16.
        };
        let hp = if healing {
            (health + dt * 8.).min(cap)
        } else {
            health
        };
        if recovering && hp >= cap {
            self.solo_hunters[member].recovering = false;
            self.solo_hunters[member].rest_site = None;
        }
        if member == 0 {
            self.pride.pos = next;
            self.pride.yaw = heading;
            self.pride.speed = speed;
            self.pride.stride_phase += speed * dt * 2.;
            self.pride.health = hp;
        } else {
            let c = &mut self.pride.companions[member - 1];
            c.pos = next;
            c.yaw = heading;
            c.speed = speed;
            c.stride_phase += speed * dt * 2.;
            c.health = hp;
        }
        if let Some(i) = target
            && ready
            && next.dist(self.animals[i].pos) < 4.2
            && world.melee_clear(next, self.animals[i].pos)
        {
            if member == 0 {
                self.pride.cooldown = crate::game::SENA_STRIKE_INTERVAL;
            } else {
                self.pride.companions[member - 1].cooldown = crate::game::SENA_STRIKE_INTERVAL;
            }
            self.animals[i].sena_hit = true;
            self.hurt_animal_from(i, 11. + self.player.skills[2] as f32 * 2., next, true);
            if solo && !self.animals[i].alive() {
                let before = self.pride.stores;
                self.add_food(FoodIn::Forage, self.animals[i].food);
                self.animals[i].food -= self.pride.stores - before;
                self.solo_hunters[member].target = None;
                self.save_due = true;
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{Animal, Species},
        save::SaveData,
    };

    fn setup(duty: Duty) -> Game {
        let mut g = Game::new(1);
        g.chapter = 24;
        g.territories = [true; 3];
        g.pride.recruited = true;
        g.pride.command = duty;
        g.pride.stores = 2;
        g.player.pos = V2::new(0., -80.);
        g.pride.pos = CAMP + V2::new(0., -9.);
        g.animals.clear();
        g
    }

    #[test]
    fn wounded_hunters_rest_clear_of_camp_rock_then_resume_after_reload() {
        let world = World::new();
        for member in 0..4 {
            let mut g = setup(Duty::Hunt);
            g.pride.home_duties = [Duty::Hunt; 3];
            g.campaign.nara_joined = true;
            g.campaign.sisters_joined = true;
            let start = crate::world::CAMP_SUMMIT;
            if member == 0 {
                g.pride.pos = start;
                g.pride.health = 1.;
            } else {
                let c = &mut g.pride.companions[member - 1];
                c.pos = start;
                c.health = 1.;
            }
            let body = Body::LION.scaled(if member == 0 {
                0.86
            } else {
                crate::game::Companion::scale(member)
            });
            assert!(!world.rest_ground(start, body));
            let mut reloaded = false;
            for _ in 0..2800 {
                world.begin_navigation_frame();
                let before = g.worker_pose(member);
                if !g.update_worker(member, 0.05, &world) {
                    break;
                }
                let (pos, _, hp) = g.worker_pose(member);
                assert!(pos.dist(before.0) <= 0.24);
                if hp > before.2 {
                    assert!(world.rest_ground(pos, body));
                }
                if !reloaded && hp > 20. {
                    g = SaveData::decode(
                        &serde_json::to_vec(&SaveData {
                            game: Some(g),
                            ..Default::default()
                        })
                        .unwrap(),
                    )
                    .unwrap()
                    .game
                    .unwrap();
                    assert!(g.hunter_recovering(member));
                    reloaded = true;
                }
            }
            assert!(reloaded, "member {member}: {:?}", g.worker_pose(member));
            assert_eq!(g.worker_pose(member).2, 120.);
            assert!(!g.hunter_recovering(member));
            assert_eq!(g.active_duty(member), Duty::Hunt);
        }
    }
    #[test]
    fn injured_lioness_escapes_a_saved_pose_caught_on_the_camp_cliff() {
        let world = World::new();
        let member = 1;
        let body = Body::LION.scaled(crate::game::Companion::scale(member));
        let mut g = setup(Duty::Hunt);
        g.campaign.nara_joined = true;
        g.pride.home_duties[0] = Duty::Hunt;
        // A saved standing pose whose front and hind paws straddle the cliff.
        let start = CAMP + V2::new(-11., 3.);
        let yaw = std::f32::consts::PI;
        assert!(!world.body_clear(start, yaw, body));
        let c = &mut g.pride.companions[0];
        c.pos = start;
        c.yaw = yaw;
        c.health = 2.;
        g.solo_hunters[member].recovering = true;
        g.solo_hunters[member].rest_site = Some(world.rest_site(start, body, g.access()));
        let mut g = SaveData::decode(
            &serde_json::to_vec(&SaveData {
                game: Some(g),
                ..Default::default()
            })
            .unwrap(),
        )
        .unwrap()
        .game
        .unwrap();
        for _ in 0..1200 {
            world.begin_navigation_frame();
            let before = g.worker_pose(member);
            if !g.update_worker(member, 0.05, &world) {
                break;
            }
            let (pos, _, hp) = g.worker_pose(member);
            assert!(pos.dist(before.0) <= 0.24);
            if hp > before.2 {
                assert!(world.rest_ground(pos, body));
            }
        }
        assert_eq!(
            g.worker_pose(member).2,
            120.,
            "pose: {:?}",
            g.worker_pose(member)
        );
        assert!(!g.hunter_recovering(member));
        assert_eq!(g.active_duty(member), Duty::Hunt);
    }

    #[test]
    fn solo_hits_are_local_but_offscreen_catches_still_count() {
        for (distance, audible) in [(6., true), (40., false)] {
            let mut g = setup(Duty::Forage);
            let pos = g.pride.pos + V2::new(0., -2.);
            g.player.pos = pos + V2::new(distance, 0.);
            g.animals.push(Animal::new(50, Species::Zebra, pos, 0.));
            g.animals[0].health = 1.;
            g.update_worker(0, 0.05, &World::with_solids(vec![]));
            assert_eq!(g.events.contains(&crate::game::Event::Hit), audible);
            assert!(!g.animals[0].alive());
            assert_eq!(g.food_today().gathered, 2);
        }
    }
    #[test]
    fn solo_kills_store_actual_food_and_leave_capacity_overflow_on_carcass() {
        for space in [1, 2] {
            let mut g = setup(Duty::Forage);
            g.pride.stores = g.food_capacity() - space;
            g.animals.push(Animal::new(
                50,
                Species::Zebra,
                g.pride.pos + V2::new(0., -2.),
                0.,
            ));
            g.animals[0].health = 1.;
            let world = World::with_solids(vec![]);
            assert!(g.update_worker(0, 0.05, &world));
            assert!(!g.animals[0].alive());
            assert_eq!(g.food_today().gathered, space);
            assert_eq!(g.pride.stores, g.food_capacity());
            assert_eq!(g.animals[0].food, 2 - space);
            for _ in 0..100 {
                g.update_worker(0, 0.05, &world);
            }
            assert_eq!(g.food_today().gathered, space);
        }
    }

    #[test]
    fn no_daily_income_and_empty_workers_rest_then_resume_without_losing_assignment() {
        let mut g = setup(Duty::Forage);
        g.pride.stores = 0;
        let world = World::with_solids(vec![]);
        for _ in 0..800 {
            g.update_worker(0, 0.05, &world);
        }
        assert!(g.hunter_resting(0));
        g.update_supplies(0.05);
        assert_eq!(g.pride.stores, 0);
        let saved = SaveData {
            game: Some(g),
            ..Default::default()
        };
        let mut g = SaveData::decode(&serde_json::to_vec(&saved).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert_eq!(g.duty(0), Duty::Forage);
        g.collect_food(1);
        assert_eq!(g.active_duty(0), Duty::Forage);
        assert!(!g.hunter_resting(0));
    }

    #[test]
    fn solo_ignores_scripted_prey_and_other_hunters_targets() {
        let mut g = setup(Duty::Forage);
        for id in [50, 100] {
            g.animals.push(Animal::new(
                id,
                Species::Zebra,
                g.pride.pos + V2::new(0., -2.),
                0.,
            ));
        }
        g.solo_hunters[1].target = Some(50);
        let world = World::with_solids(vec![]);
        g.update_worker(0, 0.05, &world);
        assert_eq!(g.animals[0].health, Species::Zebra.health());
        assert_eq!(g.animals[1].health, Species::Zebra.health());
        g.solo_hunters[1].target = None;
        g.update_worker(0, 0.05, &world);
        assert!(g.animals[0].health < Species::Zebra.health());
    }

    #[test]
    fn solo_pursuit_and_animal_ai_continue_offscreen_across_save() {
        let mut g = setup(Duty::Forage);
        g.chapter = 10;
        g.player.pos = V2::new(55., 30.);
        g.pride.pos = V2::new(-30., -20.);
        g.animals.push(Animal::new(
            50,
            Species::Zebra,
            g.pride.pos + V2::new(0., -12.),
            0.,
        ));
        let world = World::with_solids(vec![]);
        let origin = g.animals[0].pos;
        let mut restored = false;
        for frame in 0..2400 {
            g.update_animals(0.05, &world);
            g.update_worker(0, 0.05, &world);
            if frame == 40 {
                assert!(g.animals[0].pos.dist(origin) > 0.5);
                assert_eq!(g.solo_hunters[0].target, Some(50));
                let bytes = serde_json::to_vec(&SaveData {
                    game: Some(g),
                    ..Default::default()
                })
                .unwrap();
                g = SaveData::decode(&bytes).unwrap().game.unwrap();
                restored = true;
            }
            if !g.animals[0].alive() {
                break;
            }
        }
        assert!(restored);
        assert!(!g.animals[0].alive(), "{:?}", g.pride.pos);
        assert_eq!(g.pride.stores, 4);
        assert_eq!(g.food_today().gathered, 2);
        assert!(g.player.pos.dist(g.animals[0].pos) > 45.);
    }

    #[test]
    fn guard_patrols_and_kills_ordinary_invaders_without_event_or_nearby_player() {
        let mut g = setup(Duty::Guard);
        let world = World::with_solids(vec![]);
        let before = g.pride.pos;
        for _ in 0..200 {
            g.motion_phase += 0.05;
            g.update_worker(0, 0.05, &world);
        }
        assert!(g.pride.pos.dist(before) > 1.);
        g.animals.push(Animal::new(
            8,
            Species::Hyena,
            g.pride.pos + V2::new(0., -2.),
            0.,
        ));
        for _ in 0..400 {
            g.motion_phase += 0.05;
            g.update_pride(0.05, &world);
        }
        assert!(!g.animals[0].alive());
        assert_eq!(g.pride.stores, 2);
        assert_eq!(g.food_today().gathered, 0);
        g.animals[0] = Animal::new(8, Species::Hyena, CAMP + V2::new(0., -40.), 0.);
        for _ in 0..400 {
            g.motion_phase += 0.05;
            g.update_pride(0.05, &world);
        }
        assert_eq!(g.animals[0].health, Species::Hyena.health());
        assert!(g.pride.pos.dist(CAMP) < 16.);
    }
}
