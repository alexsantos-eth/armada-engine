//! Minimal f32 vector, pose and seeded RNG for the space domain (no graphics dependency).
//!
//! World space is right-handed with +y up. Yaw 0 faces +z and positive yaw turns toward +x.
//! Trigonometry goes through `det_math` so results match on every platform.

use crate::det_math;
use std::f32::consts::{PI, TAU};
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

/// A 3D vector in world units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const ZERO: Vec3 = Vec3::new(0.0, 0.0, 0.0);
    pub const Y: Vec3 = Vec3::new(0.0, 1.0, 0.0);

    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn dot(self, o: Vec3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn length_sq(self) -> f32 {
        self.dot(self)
    }

    pub fn length(self) -> f32 {
        self.length_sq().sqrt()
    }

    pub fn distance(self, o: Vec3) -> f32 {
        (self - o).length()
    }

    /// Unit vector, or zero when the length is negligible.
    pub fn normalized(self) -> Vec3 {
        let len = self.length();
        if len > 1e-6 {
            self * (1.0 / len)
        } else {
            Vec3::ZERO
        }
    }

    pub fn to_array(self) -> [f32; 3] {
        [self.x, self.y, self.z]
    }
}

impl Add for Vec3 {
    type Output = Vec3;
    fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl AddAssign for Vec3 {
    fn add_assign(&mut self, o: Vec3) {
        *self = *self + o;
    }
}

impl Sub for Vec3 {
    type Output = Vec3;
    fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f32> for Vec3 {
    type Output = Vec3;
    fn mul(self, k: f32) -> Vec3 {
        Vec3::new(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for Vec3 {
    type Output = Vec3;
    fn neg(self) -> Vec3 {
        Vec3::new(-self.x, -self.y, -self.z)
    }
}

/// Deterministic sine of `x` radians.
pub fn sin(x: f32) -> f32 {
    det_math::sin(f64::from(x)) as f32
}

/// Deterministic cosine of `x` radians.
pub fn cos(x: f32) -> f32 {
    det_math::cos(f64::from(x)) as f32
}

/// Wraps an angle into `(-π, π]`.
pub fn wrap_angle(a: f32) -> f32 {
    let w = (a + PI).rem_euclid(TAU) - PI;
    if w <= -PI { PI } else { w }
}

/// Unit forward vector for a yaw and pitch (radians).
pub fn forward_from(yaw: f32, pitch: f32) -> Vec3 {
    let cp = cos(pitch);
    Vec3::new(sin(yaw) * cp, sin(pitch), cos(yaw) * cp)
}

/// Yaw that makes a horizontal heading point along `(dx, dz)`.
pub fn yaw_toward(dx: f32, dz: f32) -> f32 {
    det_math::atan2(f64::from(dx), f64::from(dz)) as f32
}

/// Position plus orientation. `roll` is visual only: positive banks the right wing down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub roll: f32,
}

impl Pose {
    pub fn forward(&self) -> Vec3 {
        forward_from(self.yaw, self.pitch)
    }

    /// Orthonormal `(right, up, forward)` including roll, for building a model matrix.
    pub fn axes(&self) -> (Vec3, Vec3, Vec3) {
        let f = self.forward();
        let r0 = Vec3::new(-cos(self.yaw), 0.0, sin(self.yaw));
        let u0 = r0.cross(f);
        let (s, c) = (sin(self.roll), cos(self.roll));
        (r0 * c + u0 * -s, u0 * c + r0 * s, f)
    }
}

/// SplitMix64 finalizer over a seed and three integer coordinates.
pub fn hash3(seed: u64, a: i64, b: i64, c: i64) -> u64 {
    let mut v = seed
        ^ (a as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)
        ^ (b as u64).wrapping_mul(0xbf58_476d_1ce4_e5b9)
        ^ (c as u64).wrapping_mul(0x94d0_49bb_1331_11eb);
    v = (v ^ (v >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    v = (v ^ (v >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    v ^ (v >> 31)
}

/// Small seeded generator (SplitMix64). Same seed, same sequence.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// Uniform in `[0, 1)`.
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / 16_777_216.0
    }

    /// Uniform in `[lo, hi)`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// Uniform integer in `[0, n)`; `n` of zero gives 0.
    pub fn below(&mut self, n: u32) -> u32 {
        if n == 0 {
            0
        } else {
            (self.next_u64() % u64::from(n)) as u32
        }
    }

    /// Uniform unit vector.
    pub fn direction(&mut self) -> Vec3 {
        let y = self.range(-1.0, 1.0);
        let a = self.range(0.0, TAU);
        let r = (1.0 - y * y).max(0.0).sqrt();
        Vec3::new(r * cos(a), y, r * sin(a))
    }
}

#[cfg(test)]
#[path = "math.test.rs"]
mod tests;
