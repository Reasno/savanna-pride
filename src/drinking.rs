//! Ordinary prey visit a reachable bank between grazing and alarm responses.
use crate::{
    campaign::Access,
    content::{SPRING, WATER},
    game::{Animal, Species},
    math::V2,
    world::{Navigation, World, height},
};
use serde::{Deserialize, Serialize};

const DRINK_SECONDS: f32 = 8.;

pub(crate) const SPRING_GAZELLES: [u32; 2] = [96, 97];

impl crate::game::Game {
    pub(crate) fn ensure_spring_herd(&mut self) {
        if self.chapter < 16 || self.final_hunt_active() {
            return;
        }
        for (id, offset) in SPRING_GAZELLES
            .into_iter()
            .zip([V2::new(-12., 0.), V2::new(0., -13.)])
        {
            if self.animals.iter().any(|a| a.id == id) || self.animals.len() >= 60 {
                continue;
            }
            self.summon_animal(id, Species::Gazelle, SPRING + offset, 0.);
            if let Some(a) = self.animals.iter_mut().find(|a| a.id == id) {
                a.drinking.cooldown = 1. + (id - 96) as f32 * 3.;
            }
        }
    }

    pub(crate) fn release_spring_herd(&mut self, world: &World) {
        if self.narrative.spring_herd_released
            || !(self.chapter > 16
                || self.chapter == 16
                    && self.player.pos.dist(crate::content::SPRING_BANK) > 8.
                    && self.player.pos.dist(SPRING) > 10.)
        {
            return;
        }
        self.send_spring_herd_to_water(world);
        self.narrative.spring_herd_released = true;
        self.save_due = true;
    }

    pub(crate) fn stage_standoff_herd(&mut self, world: &World) {
        if self.chapter == 19
            && self.campaign.steps & 1 == 0
            && self.campaign.spring_standoff_clock == 0.
        {
            self.send_spring_herd_to_water(world);
            if !self.narrative.spring_standoff_herd_staged && self.spring_herd_ready_for_roar() {
                self.narrative.spring_standoff_herd_staged = true;
                self.save_due = true;
            }
        }
    }

    pub(crate) fn spring_herd_ready_for_roar(&self) -> bool {
        let mut living = self
            .animals
            .iter()
            .filter(|a| SPRING_GAZELLES.contains(&a.id) && a.active())
            .peekable();
        living.peek().is_none()
            || living.any(|a| {
                a.alert > 0.
                    || a.arrival.is_none()
                        && a.drinking.phase == DrinkPhase::Drinking
                        && a.drinking.elapsed >= 2.
            })
    }

    fn send_spring_herd_to_water(&mut self, world: &World) {
        let access = self.access();
        let water = [None, self.water_levels()[1]];
        for a in &mut self.animals {
            if !SPRING_GAZELLES.contains(&a.id)
                || !a.active()
                || a.arrival.is_some()
                || a.alert > 0.
                || matches!(a.drinking.phase, DrinkPhase::Going | DrinkPhase::Drinking)
            {
                continue;
            }
            if let Some((bank, facing)) = a.drinking_bank(world, access, water) {
                a.drinking = Drinking {
                    bank,
                    facing,
                    phase: DrinkPhase::Going,
                    ..Drinking::default()
                };
                a.navigation = Navigation::default();
            }
        }
    }

    pub(crate) fn scatter_spring_herd(&mut self) {
        for (id, offset) in SPRING_GAZELLES
            .into_iter()
            .zip([V2::new(-17., -1.), V2::new(13., -12.)])
        {
            if let Some(a) = self.animals.iter_mut().find(|a| {
                a.id == id && a.active() && a.pos.dist(SPRING) < 14. && a.arrival.is_none()
            }) {
                a.stop_drinking();
                a.alert = 5.;
                a.arrival = Some(SPRING + offset);
                a.navigation = Navigation::default();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn king_arriving_before_drinking_gazelles_starts_standoff_and_survives_reload() {
        use crate::{
            content::SPRING_WATCH,
            game::{Control, Game},
            save::SaveData,
        };
        let world = World::new();
        let mut g = Game::new(1);
        g.chapter = 19;
        g.story.chapter = 19;
        g.campaign.food_missions_done = 7;
        g.player.pos = SPRING_WATCH;
        g.player.hunger = 100.;
        g.animals.clear();
        g.wild.next_event = 600.;
        g.wild.raid_timer = 120.;
        // A previously staged save must still finish the actual water approach.
        g.narrative.spring_standoff_herd_staged = true;
        g.sync_story();
        let mut drank = false;
        for _ in 0..2400 {
            let before: Vec<_> = g.animals.iter().map(|a| (a.id, a.pos)).collect();
            g.update(1. / 30., Control::default(), &world);
            for (id, pos) in before {
                if let Some(a) = g.animals.iter().find(|a| a.id == id) {
                    assert!(a.pos.dist(pos) < 0.7, "{id} moved discontinuously");
                }
            }
            if g.campaign.spring_standoff_clock > 0. {
                assert!(
                    !drank,
                    "this setup is meant to cover the king arriving before the gazelles drink"
                );
                assert!(g.animals.iter().any(|a| SPRING_GAZELLES.contains(&a.id)
                    && a.alert > 0.
                    && a.arrival.is_some()));
                let positions: Vec<_> = g.animals.iter().map(|a| (a.id, a.pos)).collect();
                let clock = g.campaign.spring_standoff_clock;
                let bytes = serde_json::to_vec(&SaveData {
                    game: Some(g),
                    ..Default::default()
                })
                .unwrap();
                g = SaveData::decode(&bytes).unwrap().game.unwrap();
                assert!(g.campaign.spring_standoff_clock >= clock);
                for (id, pos) in positions {
                    assert_eq!(g.animals.iter().find(|a| a.id == id).unwrap().pos, pos);
                }
                return;
            }
            drank |= g.animals.iter().any(|a| {
                SPRING_GAZELLES.contains(&a.id)
                    && a.drinking.phase == DrinkPhase::Drinking
                    && a.drinking.elapsed >= 1.5
            });
        }
        panic!(
            "observation did not reach the roar: {:?}",
            g.animals
                .iter()
                .filter(|a| SPRING_GAZELLES.contains(&a.id) || a.id == 40)
                .map(|a| (a.id, a.pos, a.arrival, a.drinking.clone(), a.alert))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn hunted_spring_gazelles_do_not_block_the_king() {
        let mut g = crate::game::Game::new(1);
        g.animals.clear();
        assert!(g.spring_herd_ready_for_roar());
        let mut deer = Animal::new(96, Species::Gazelle, SPRING, 0.);
        deer.health = 0.;
        deer.corpse = 30.;
        g.animals.push(deer);
        assert!(g.spring_herd_ready_for_roar());
    }

    #[test]
    fn spring_herd_turns_back_then_drinks_after_the_bank_is_open() {
        let world = World::new();
        let mut g = crate::game::Game::new(1);
        g.chapter = 16;
        g.ensure_spring_herd();
        let levels = g.water_levels();
        for id in [96, 97] {
            let a = g.animals.iter_mut().find(|a| a.id == id).unwrap();
            let mut turned = false;
            for _ in 0..2400 {
                world.begin_navigation_frame();
                a.respect_spring_bank(false);
                turned |= a.drinking.phase == DrinkPhase::Returning;
                a.update_drinking(0.05, &world, Access::FULL, levels);
                assert_ne!(a.drinking.phase, DrinkPhase::Drinking);
            }
            assert!(turned, "spring animal {id} must visibly turn back");
            let mut drank = false;
            for _ in 0..4800 {
                world.begin_navigation_frame();
                a.respect_spring_bank(true);
                a.update_drinking(0.05, &world, Access::FULL, levels);
                drank |= a.drinking.phase == DrinkPhase::Drinking;
            }
            assert!(drank, "spring animal {id} must reach real water");
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DrinkPhase {
    #[default]
    Grazing,
    Going,
    Drinking,
    Returning,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Drinking {
    pub phase: DrinkPhase,
    pub bank: V2,
    pub facing: f32,
    pub elapsed: f32,
    pub cooldown: f32,
}

impl Drinking {
    pub(crate) fn new(id: u32) -> Self {
        Self {
            cooldown: 35. + (id * 37 % 90) as f32,
            ..Self::default()
        }
    }

    pub fn weight(&self) -> f32 {
        if self.phase != DrinkPhase::Drinking {
            return 0.;
        }
        let t = self.elapsed.min(DRINK_SECONDS - self.elapsed).clamp(0., 1.);
        t * t * (3. - 2. * t)
    }

    pub(crate) fn valid(&self) -> bool {
        self.bank.finite()
            && self.bank.x.abs() < 150.
            && self.bank.z.abs() < 150.
            && self.facing.is_finite()
            && self.elapsed.is_finite()
            && self.elapsed >= 0.
            && self.cooldown.is_finite()
            && self.cooldown >= 0.
    }
}

impl Animal {
    /// Prey approach the occupied spring, then turn back at the scent line.
    pub(crate) fn respect_spring_bank(&mut self, open: bool) {
        if !open
            && self.drinking.bank.dist(SPRING) < 11.
            && (self.drinking.phase == DrinkPhase::Drinking
                || self.drinking.phase == DrinkPhase::Going
                    && self.pos.dist(self.drinking.bank) < 3.)
        {
            self.drinking.phase = DrinkPhase::Returning;
            self.drinking.elapsed = 0.;
            self.navigation = Navigation::default();
        }
    }
    pub(crate) fn stop_drinking(&mut self) {
        if self.drinking.phase != DrinkPhase::Grazing {
            self.drinking.phase = DrinkPhase::Grazing;
            self.drinking.elapsed = 0.;
            self.drinking.cooldown = 45. + (self.id * 13 % 35) as f32;
            self.navigation = Navigation::default();
        }
    }

    fn drinking_bank(
        &self,
        world: &World,
        access: Access,
        levels: [Option<f32>; 2],
    ) -> Option<(V2, f32)> {
        let body = self.species.body();
        let mut best = None;
        let mut cost = f32::INFINITY;
        for ((center, radius), level) in [(WATER, 14.), (SPRING, 9.)].into_iter().zip(levels) {
            let Some(level) = level else {
                continue;
            };
            if self.home.dist(center) > 32. || !access.contains(center) {
                continue;
            }
            // Resolve the bank against the same triangulated ground as the
            // visible water surface, then keep the four feet on its dry side.
            let preferred = (self.home - center).angle() + (self.id % 5) as f32 * 0.19;
            for i in 0..24 {
                let angle = preferred + i as f32 * std::f32::consts::TAU / 24.;
                let outward = V2::from_angle(angle);
                let (mut lo, mut hi) = (0., radius);
                if height(center) >= level || height(center + outward * hi) <= level {
                    continue;
                }
                for _ in 0..16 {
                    let mid = (lo + hi) * 0.5;
                    if height(center + outward * mid) < level {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                let bank = center + outward * (hi + 0.95);
                let facing = (outward * -1.).angle();
                let candidate = self.pos.dist(bank) + i.min(24 - i) as f32 * 0.15;
                if candidate < cost
                    && bank.dist(self.home) < 32.
                    && bank.dist(crate::content::CAMP) >= self.species.camp_clearance()
                    && access.body_clear(bank, facing, body)
                    && world.body_clear(bank, facing, body)
                {
                    cost = candidate;
                    best = Some((bank, facing));
                }
            }
        }
        best
    }

    /// Returns true when the water visit owns this frame's movement.
    pub(crate) fn update_drinking(
        &mut self,
        dt: f32,
        world: &World,
        access: Access,
        levels: [Option<f32>; 2],
    ) -> bool {
        if matches!(
            self.drinking.phase,
            DrinkPhase::Going | DrinkPhase::Drinking
        ) {
            let pool =
                usize::from(self.drinking.bank.dist(SPRING) < self.drinking.bank.dist(WATER));
            let (center, reach) = [(WATER, 16.), (SPRING, 11.)][pool];
            if levels[pool].is_none() || self.drinking.bank.dist(center) > reach {
                self.stop_drinking();
            }
        }
        if self.drinking.phase == DrinkPhase::Grazing {
            self.drinking.cooldown = (self.drinking.cooldown - dt).max(0.);
            if self.drinking.cooldown > 0. {
                return false;
            }
            let Some((bank, facing)) = self.drinking_bank(world, access, levels) else {
                self.drinking.cooldown = 60.;
                return false;
            };
            self.drinking.bank = bank;
            self.drinking.facing = facing;
            self.drinking.phase = DrinkPhase::Going;
            self.drinking.elapsed = 0.;
            self.navigation = Navigation::default();
        }
        self.drinking.elapsed += dt;
        if self.drinking.phase == DrinkPhase::Drinking {
            // Crowding can push an animal off its chosen spot. Walk back
            // rather than continuing to drink away from the water.
            if self.pos.dist(self.drinking.bank) > 0.4 {
                self.drinking.phase = DrinkPhase::Going;
                self.drinking.elapsed = 0.;
            } else {
                self.speed = 0.;
                if self.drinking.elapsed >= DRINK_SECONDS {
                    self.drinking.phase = DrinkPhase::Returning;
                    self.drinking.elapsed = 0.;
                    self.navigation = Navigation::default();
                }
                return true;
            }
        }
        let returning = self.drinking.phase == DrinkPhase::Returning;
        let target = if returning {
            self.species.camp_target(self.home)
        } else {
            self.drinking.bank
        };
        if self.pos.dist(target) < 0.16 {
            self.speed = 0.;
            if returning {
                self.stop_drinking();
                self.drinking.cooldown = 110. + (self.id * 29 % 60) as f32;
            } else {
                let (pos, yaw) = access.move_body(
                    world,
                    self.pos,
                    self.yaw,
                    self.pos,
                    self.drinking.facing,
                    self.species.body(),
                );
                self.pos = self.species.camp_position(self.pos, pos);
                self.yaw = yaw;
                if (crate::math::angle_lerp(self.yaw, self.drinking.facing, 1.) - self.yaw).abs()
                    < 0.02
                {
                    self.drinking.phase = DrinkPhase::Drinking;
                    self.drinking.elapsed = 0.;
                }
            }
            return true;
        }
        // A blocked bank must not trap wildlife in a perpetual journey.
        if self.drinking.elapsed > 45. {
            self.stop_drinking();
            return false;
        }
        let before = self.pos;
        let species = self.species;
        (self.pos, self.yaw) = world.navigate(
            access,
            &mut self.navigation,
            self.pos,
            self.yaw,
            target,
            dt * if self.species == Species::Buffalo {
                1.2
            } else {
                1.6
            },
            self.species.body(),
            dt,
            |p| species.camp_step(before, p),
        );
        self.speed = self.pos.dist(before) / dt;
        self.species.stride_phase(&mut self.phase, self.speed, dt);
        true
    }
}
