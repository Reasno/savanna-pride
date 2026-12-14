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
