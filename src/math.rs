use serde::{Deserialize, Serialize};
use std::ops::{Add, AddAssign, Mul, Sub};

#[derive(Debug, Default, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct V2 {
    pub x: f32,
    pub z: f32,
}
impl V2 {
    pub const fn new(x: f32, z: f32) -> Self {
        Self { x, z }
    }
    pub fn len(self) -> f32 {
        self.x.hypot(self.z)
    }
    pub fn dist(self, b: Self) -> f32 {
        (self - b).len()
    }
    pub fn unit(self) -> Self {
        let l = self.len();
        if l > 0.0001 {
            self * (1. / l)
        } else {
            Self::default()
        }
    }
    pub fn dot(self, b: Self) -> f32 {
        self.x * b.x + self.z * b.z
    }
    pub fn from_angle(a: f32) -> Self {
        Self::new(a.sin(), a.cos())
    }
    pub fn angle(self) -> f32 {
        self.x.atan2(self.z)
    }
    pub fn finite(self) -> bool {
        self.x.is_finite() && self.z.is_finite()
    }
}
impl Add for V2 {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self::new(self.x + b.x, self.z + b.z)
    }
}
impl Sub for V2 {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self::new(self.x - b.x, self.z - b.z)
    }
}
impl Mul<f32> for V2 {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        Self::new(self.x * b, self.z * b)
    }
}
impl AddAssign for V2 {
    fn add_assign(&mut self, b: Self) {
        *self = *self + b;
    }
}

pub fn angle_lerp(a: f32, b: f32, t: f32) -> f32 {
    let delta =
        (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    a + delta * t.clamp(0., 1.)
}

#[derive(Clone, Copy)]
pub struct Rng(pub u64);
impl Rng {
    pub fn next_u32(&mut self) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (self.0 >> 32) as u32
    }
    pub fn float(&mut self) -> f32 {
        self.next_u32() as f32 / u32::MAX as f32
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.float()
    }
}
