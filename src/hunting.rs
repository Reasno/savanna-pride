use crate::{game::Game, math::V2, pride::Duty};

/// A shared prey and fixed approach axis keep hunters on their assigned sides.
#[derive(Debug, Clone)]
pub(crate) struct HuntPlan {
    target: u32,
    axis: V2,
    members: [bool; 4],
    committed: bool,
    called: bool,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        game::{Animal, Species},
        save::SaveData,
        world::{Body, Solid, World},
    };

    fn hunt() -> Game {
        let mut g = Game::new(1);
        g.chapter = 24;
        g.territories = [true; 3];
        g.pride.recruited = true;
        g.campaign.nara_joined = true;
        g.campaign.sisters_joined = true;
        g.pride.stores = 24;
        g.pride.command = Duty::Hunt;
        g.pride.home_duties = [Duty::Hunt; 3];
        g.player.pos = V2::new(0., -40.);
        g.player.stalking = true;
        g.pride.pos = V2::new(-2., -38.);
        for (i, companion) in g.pride.companions.iter_mut().enumerate() {
            companion.pos = V2::new(2. + i as f32 * 2., -38.);
        }
        g.animals = vec![Animal::new(0, Species::Buffalo, V2::new(0., -28.), 0.)];
        g
    }

    #[test]
    fn hunters_stage_on_both_sides_without_striking_then_converge() {
        let mut g = hunt();
        let world = World::with_solids(vec![]);
        for _ in 0..700 {
            g.update_pride(1. / 60., &world);
        }
        assert_eq!(g.animals[0].health, 180.);
        assert_eq!(g.pride.cooldown, 0.);
        assert!(g.pride.pos.x > 6. && g.pride.companions[0].pos.x < -6.);
        assert!(g.pride.companions[1].pos.x > 8.);
        assert!(g.pride.companions[2].pos.x < -8.);
        g.player.roar = 7.;
        let mut struck = [false; 4];
        for _ in 0..300 {
            g.update_pride(1. / 60., &world);
            struck[0] |= g.pride.cooldown > 0.;
            for (i, c) in g.pride.companions.iter().enumerate() {
                struck[i + 1] |= c.cooldown > 0.;
            }
        }
        assert!(struck.iter().all(|&s| s), "{struck:?}");
        assert!(g.animals[0].health < 180.);
    }

    #[test]
    fn quiet_hunters_do_not_spook_their_target_in_live_simulation() {
        let mut g = hunt();
        let world = World::with_solids(vec![]);
        g.boss_dead = true;
        g.campaign.food_missions_done = 7;
        g.wild.secured = [true; 3];
        g.wild.safe_for = [600.; 3];
        g.wild.next_event = 600.;
        g.wild.raid_checked = true;
        g.pride.home_duties = [Duty::Hunt, Duty::Forage, Duty::Guard];
        for companion in &mut g.pride.companions[1..] {
            companion.pos = crate::content::CAMP;
        }
        for _ in 0..600 {
            g.update(
                1. / 60.,
                crate::game::Control {
                    stalk: true,
                    ..Default::default()
                },
                &world,
            );
            let prey = g.animals.iter().find(|a| a.id == 0).unwrap();
            assert_eq!(prey.alert, 0., "quiet staging alarmed the prey");
            assert_eq!(prey.health, 180., "quiet staging became an attack");
        }
        let prey = g.animals.iter().find(|a| a.id == 0).unwrap();
        assert!(g.pride.pos.x - prey.pos.x > 5.);
        assert!(g.pride.companions[0].pos.x - prey.pos.x < -5.);
    }

    #[test]
    fn one_target_and_lanes_survive_player_turns_and_duty_changes() {
        let mut g = hunt();
        g.animals
            .push(Animal::new(1, Species::Zebra, V2::new(6., -26.), 0.));
        g.update_hunt_plan();
        let axis = g.hunt_plan.as_ref().unwrap().axis;
        let left = g.hunt_route(1, g.pride.companions[0].pos).unwrap().1;
        g.player.pos.x = 8.;
        g.player.yaw = 2.;
        g.assign_duty(0, Duty::Forage);
        g.update_hunt_plan();
        assert_eq!(g.hunt_plan.as_ref().unwrap().axis, axis);
        assert_eq!(g.hunt_route(1, g.pride.companions[0].pos).unwrap().1, left);
        assert!(g.hunt_route(0, g.pride.pos).is_none());
        for member in 1..4 {
            assert_eq!(
                g.hunt_route(member, g.pride.companions[member - 1].pos)
                    .unwrap()
                    .0,
                0
            );
        }
    }

    #[test]
    fn forage_guard_absent_and_wounded_members_do_not_join() {
        let mut g = hunt();
        g.assign_duty(0, Duty::Forage);
        g.assign_duty(1, Duty::Guard);
        g.pride.companions[1].health = 10.;
        g.campaign.sisters_joined = false;
        g.update_hunt_plan();
        assert!(g.hunt_plan.is_none());
        g.campaign.sisters_joined = true;
        g.update_hunt_plan();
        assert_eq!(
            g.hunt_plan.as_ref().unwrap().members,
            [false, false, false, true]
        );
    }

    #[test]
    fn hunters_navigate_around_rocks_to_their_flanks() {
        let mut g = hunt();
        g.pride.pos.z = -41.;
        for c in &mut g.pride.companions {
            c.pos.z = -41.;
        }
        let world = World::with_solids(vec![Solid {
            pos: V2::new(0., -35.),
            radius: 2.5,
            top: 4.,
        }]);
        for _ in 0..850 {
            g.update_pride(1. / 60., &world);
            assert!(world.body_clear(g.pride.pos, g.pride.yaw, Body::LION.scaled(0.86)));
            for (i, c) in g.pride.companions.iter().enumerate() {
                assert!(world.body_clear(
                    c.pos,
                    c.yaw,
                    Body::LION.scaled(crate::game::Companion::scale(i + 1))
                ));
            }
        }
        assert!(g.pride.pos.x > 6. && g.pride.companions[0].pos.x < -6.);
        assert_eq!(g.animals[0].health, 180.);
    }

    #[test]
    fn prey_death_distance_and_reload_reset_transient_coordination() {
        let mut g = hunt();
        g.update_hunt_plan();
        let data = SaveData {
            game: Some(g.clone()),
            ..Default::default()
        };
        let mut loaded = SaveData::decode(&serde_json::to_vec(&data).unwrap())
            .unwrap()
            .game
            .unwrap();
        assert!(loaded.hunt_plan.is_none());
        loaded.update_hunt_plan();
        assert!(loaded.hunt_plan.is_some());
        loaded.player.pos = V2::new(0., -60.);
        loaded.update_hunt_plan();
        assert!(loaded.hunt_plan.is_none());
        g.animals[0].health = 0.;
        g.update_hunt_plan();
        assert!(g.hunt_plan.is_none());
    }

    #[test]
    fn spring_hunters_can_finish_without_a_player_bite_or_roar() {
        let mut g = hunt();
        g.chapter = 18;
        g.animals[0].id = crate::campaign::AMBUSH_ID;
        g.animals[0].species = Species::Zebra;
        g.animals[0].health = 1.;
        g.animals[0].alert = 6.;
        g.player.pos = g.animals[0].pos - V2::new(0., 6.);
        g.pride.pos = g.animals[0].pos + V2::new(0., 3.);
        for c in &mut g.pride.companions {
            c.pos = g.animals[0].pos + V2::new(2., 0.);
        }
        for _ in 0..240 {
            g.update_pride(1. / 60., &World::with_solids(vec![]));
        }
        assert_eq!(g.animals[0].health, 0.);
        assert!(g.animals[0].food > 0);
        assert_eq!(g.stats.hunts, 1);
    }

    #[test]
    fn close_roar_locks_nearest_prey_and_only_calls_eligible_hunters() {
        let mut g = hunt();
        g.animals[0].pos.z = -34.;
        g.animals[0].home = g.animals[0].pos;
        g.update_hunt_plan();
        g.assign_duty(2, Duty::Forage);
        g.assign_duty(3, Duty::Guard);
        let mut nearer = g.animals[0].clone();
        nearer.id = 1;
        nearer.pos = V2::new(0., -36.);
        nearer.home = nearer.pos;
        nearer.roar_exposure = 6.;
        g.animals.push(nearer);
        assert!(g.call_ambush());
        g.update_hunt_plan();
        assert_eq!(g.hunt_plan.as_ref().unwrap().target, 1);
        assert!(g.hunt_called(0) && g.hunt_called(1));
        assert!(g.hunt_route(2, g.pride.companions[1].pos).is_none());
        assert!(g.hunt_route(3, g.pride.companions[2].pos).is_none());
        for i in 0..2 {
            assert_eq!(g.hunt_route(i, g.player.pos).unwrap().0, 1);
        }
    }

    #[test]
    fn calling_requires_close_stalking_and_expires_with_exposure() {
        let mut g = hunt();
        assert!(!g.call_ambush());
        g.animals[0].pos.z = -32.;
        g.animals[0].home = g.animals[0].pos;
        g.player.stalking = false;
        assert!(!g.call_ambush());
        g.player.stalking = true;
        g.animals[0].roar_exposure = 6.;
        assert!(g.call_ambush());
        assert!(g.hunt_called(0));
        g.animals[0].roar_exposure = 0.;
        assert!(!g.hunt_called(0));
    }
}

impl Game {
    pub(crate) fn call_ambush(&mut self) -> bool {
        if !self.player.stalking
            || self.sneaking_to_cub()
            || self.water_scene_active()
            || matches!(self.chapter, 14 | 17 | 22 | 23)
            || self.spring_escort()
            || self.retreat.is_some()
        {
            return false;
        }
        let members = std::array::from_fn(|i| self.hunt_member(i));
        if !members.iter().any(|&present| present) {
            return false;
        }
        let access = self.access();
        let prey = self
            .animals
            .iter()
            .filter(|a| {
                a.active()
                    && a.species.food() > 0
                    && access.contains(a.home)
                    && access.contains(a.pos)
                    && a.pos.dist(self.player.pos) <= 8.
                    && (!matches!(self.chapter, 4 | 18) || a.id == crate::campaign::AMBUSH_ID)
            })
            .min_by(|a, b| {
                a.pos
                    .dist(self.player.pos)
                    .total_cmp(&b.pos.dist(self.player.pos))
            });
        let Some(prey) = prey else { return false };
        let axis = self
            .hunt_plan
            .as_ref()
            .filter(|p| p.target == prey.id)
            .map(|p| p.axis)
            .unwrap_or_else(|| {
                let axis = (prey.pos - self.player.pos).unit();
                if axis.len() < 0.5 {
                    V2::from_angle(self.player.yaw)
                } else {
                    axis
                }
            });
        self.hunt_plan = Some(HuntPlan {
            target: prey.id,
            axis,
            members,
            committed: true,
            called: true,
        });
        true
    }

    pub(crate) fn hunt_called(&self, member: usize) -> bool {
        self.hunt_plan.as_ref().is_some_and(|p| {
            p.called
                && p.members[member]
                && self
                    .animals
                    .iter()
                    .any(|a| a.id == p.target && a.active() && a.roar_exposure > 0.)
        })
    }

    pub(crate) fn quiet_hunt_members(&self) -> Option<(u32, [bool; 4])> {
        let plan = self.hunt_plan.as_ref().filter(|plan| !plan.committed)?;
        Some((
            plan.target,
            std::array::from_fn(|member| plan.members[member] && self.hunt_member(member)),
        ))
    }

    fn hunt_member(&self, member: usize) -> bool {
        let health = if member == 0 {
            self.pride.health
        } else {
            self.pride.companions[member - 1].health
        };
        self.hunter_available(member)
            && !self.hunter_recovering(member)
            && health > 10.
            && (self.active_duty(member) == Duty::Hunt || self.mission_hunt(member))
            && !(member == 1 && self.story_guide().is_some())
    }

    pub(crate) fn update_hunt_plan(&mut self) {
        if self.sneaking_to_cub()
            || self.water_scene_active()
            || matches!(self.chapter, 14 | 17 | 22 | 23)
            || self.spring_escort()
            || self.retreat.is_some()
        {
            self.hunt_plan = None;
            return;
        }
        let members = std::array::from_fn(|i| self.hunt_member(i));
        if !members.iter().any(|&present| present) {
            self.hunt_plan = None;
            return;
        }
        let access = self.access();
        let valid = |a: &&crate::game::Animal| {
            a.active()
                && a.species.food() > 0
                && access.contains(a.home)
                && access.contains(a.pos)
                && a.pos.dist(self.player.pos) < 24.
        };
        let retained = self
            .hunt_plan
            .as_ref()
            .and_then(|p| self.animals.iter().find(|a| a.id == p.target).filter(valid));
        let prey = retained.or_else(|| {
            self.animals
                .iter()
                .filter(valid)
                .filter(|a| {
                    if matches!(self.chapter, 4 | 18) {
                        a.id == crate::campaign::AMBUSH_ID && a.alert > 0.
                    } else {
                        a.pos.dist(self.player.pos) < 18. && (self.player.stalking || a.alert > 0.)
                    }
                })
                .min_by(|a, b| {
                    a.pos
                        .dist(self.player.pos)
                        .total_cmp(&b.pos.dist(self.player.pos))
                })
        });
        let Some(prey) = prey else {
            self.hunt_plan = None;
            return;
        };
        let committed = prey.alert > 0.
            || prey.health < prey.health_cap()
            || self.player.attack > 0.
            || self.player.roar > 6.5;
        if let Some(plan) = &mut self.hunt_plan {
            if plan.target == prey.id {
                // Original membership defines lane numbers; current eligibility
                // is checked separately when a hunter requests its route.
                plan.committed |= committed;
                return;
            }
        }
        let mut axis = (prey.pos - self.player.pos).unit();
        if axis.len() < 0.5 {
            axis = V2::from_angle(self.player.yaw);
        }
        self.hunt_plan = Some(HuntPlan {
            target: prey.id,
            axis,
            members,
            committed,
            called: false,
        });
    }

    pub(crate) fn hunt_route(&self, member: usize, from: V2) -> Option<(usize, V2, bool)> {
        let plan = self.hunt_plan.as_ref()?;
        if !plan.members[member] || !self.hunt_member(member) {
            return None;
        }
        // Sena's introductory intercept retains its authored route.
        if member == 0 && matches!(self.chapter, 4 | 18) {
            return None;
        }
        let (index, prey) = self
            .animals
            .iter()
            .enumerate()
            .find(|(_, a)| a.id == plan.target && a.active())?;
        let rank = plan.members[..member].iter().filter(|&&p| p).count();
        let side = if rank % 2 == 0 { 1. } else { -1. };
        let perpendicular = V2::new(plan.axis.z, -plan.axis.x);
        let lateral = perpendicular * side;
        let offset = from - prey.pos;
        let destination = if plan.committed {
            prey.pos + lateral * (2.3 + (rank / 2) as f32 * 0.6)
        } else if offset.dot(plan.axis) < 1. && offset.dot(lateral) < 6. {
            prey.pos - plan.axis * 7. + lateral * 8.
        } else {
            prey.pos + plan.axis * 3. + lateral * (8. + (rank / 2) as f32 * 2.)
        };
        Some((index, destination, plan.committed))
    }
}
