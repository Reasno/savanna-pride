//! Prey keep their whole body outside the den and walk out of occupied saves.
use crate::{
    campaign::Access,
    content::CAMP,
    game::{Animal, Species},
    math::V2,
    world::World,
};

pub(crate) const CAMP_PREY_RADIUS: f32 = 18.;

impl Species {
    pub(crate) fn camp_clearance(self) -> f32 {
        let body = self.body();
        CAMP_PREY_RADIUS + body.front.max(body.back) + body.radius
    }

    pub(crate) fn camp_target(self, target: V2) -> V2 {
        if self.predator() || target.dist(CAMP) >= self.camp_clearance() + 0.5 {
            return target;
        }
        let outward = target - CAMP;
        CAMP + if outward.len() < 0.01 {
            V2::new(0., -1.)
        } else {
            outward.unit()
        } * (self.camp_clearance() + 0.5)
    }

    pub(crate) fn camp_step(self, from: V2, to: V2) -> bool {
        if self.predator() {
            return true;
        }
        let radial = from - CAMP;
        let delta = to - from;
        if radial.len() < self.camp_clearance() - 0.0001 {
            // An animal already inside leaves continuously, never cutting
            // deeper through the camp on the way to an outside destination.
            return radial.dot(delta) >= -0.00001 && to.dist(CAMP) >= radial.len() - 0.00001;
        }
        let fraction = if delta.dot(delta) > 0.000001 {
            (-radial.dot(delta) / delta.dot(delta)).clamp(0., 1.)
        } else {
            0.
        };
        (radial + delta * fraction).len() >= self.camp_clearance() - 0.0001
    }

    pub(crate) fn camp_position(self, from: V2, to: V2) -> V2 {
        if self.camp_step(from, to) {
            return to;
        }
        let (mut lo, mut hi) = (0., 1.);
        for _ in 0..18 {
            let mid = (lo + hi) * 0.5;
            if self.camp_step(from, from + (to - from) * mid) {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        from + (to - from) * lo
    }
}

impl Animal {
    /// Takes priority over drinking, attacks and migration while leaving the den.
    pub(crate) fn leave_camp(&mut self, dt: f32, world: &World, access: Access) -> bool {
        if self.species.predator() || !self.alive() {
            return false;
        }
        self.home = self.species.camp_target(self.home);
        self.arrival = self.arrival.map(|p| self.species.camp_target(p));
        self.departure = self.departure.map(|p| self.species.camp_target(p));
        if self.pos.dist(CAMP) >= self.species.camp_clearance() {
            return false;
        }
        self.stop_drinking();
        self.windup = 0.;
        self.charge = 0.;
        self.strike_path = None;
        self.stun = (self.stun - dt).max(0.);
        self.knock = V2::default();
        self.cooldown = (self.cooldown - dt).max(0.);
        let before = self.pos;
        let species = self.species;
        let target = species.camp_target(before);
        (self.pos, self.yaw) = world.navigate(
            access,
            &mut self.navigation,
            before,
            self.yaw,
            target,
            species.speed().min(3.) * dt,
            species.body(),
            dt,
            |p| species.camp_step(before, p),
        );
        self.speed = self.pos.dist(before) / dt;
        species.stride_phase(&mut self.phase, self.speed, dt);
        true
    }
}
