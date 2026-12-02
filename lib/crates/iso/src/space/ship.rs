//! The player's ship: smoothed turning, visual roll, cruise/boost speed and hull.
//!
//! Heading never loops: pitch is clamped to `±PITCH_LIMIT`. Roll is visual only and follows the
//! turn rate. The ship always flies forward; velocity relaxes toward `forward * speed`, so an
//! impact's push fades out instead of persisting.

use super::math::{Pose, Vec3, wrap_angle};

/// Maximum (and starting) hull points.
pub const MAX_HULL: u8 = 5;
/// Forward speed without boost, world units per second.
pub const CRUISE_SPEED: f32 = 60.0;
/// Forward speed with boost.
pub const BOOST_SPEED: f32 = 140.0;
/// Yaw rate at full input, rad/s.
pub const MAX_YAW_RATE: f32 = 1.4;
/// Pitch rate at full input, rad/s.
pub const MAX_PITCH_RATE: f32 = 1.0;
/// Pitch limit (60 degrees) in radians.
pub const PITCH_LIMIT: f32 = std::f32::consts::FRAC_PI_3;
/// Visual roll at full turn rate, radians.
pub const MAX_ROLL: f32 = 0.7;
/// How fast turn rates follow the input (1/s).
pub const TURN_SMOOTHING: f32 = 6.0;
/// How fast roll follows the turn rate (1/s).
pub const ROLL_SMOOTHING: f32 = 5.0;
/// How fast velocity relaxes toward the target velocity (1/s); this is the damping.
pub const VELOCITY_SMOOTHING: f32 = 2.5;
/// Seconds of invulnerability after a hit or a respawn.
pub const INVULNERABILITY_SECS: f32 = 1.5;
/// Collision sphere radius of the ship.
pub const SHIP_RADIUS: f32 = 3.0;

/// Steering input. `yaw` positive turns right, `pitch` positive pitches the nose up; both in -1..1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShipInput {
    pub yaw: f32,
    pub pitch: f32,
    pub boost: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ship {
    pub pose: Pose,
    pub velocity: Vec3,
    pub hull: u8,
    pub boost: bool,
    /// Seconds of invulnerability left.
    pub invulnerable: f32,
    yaw_rate: f32,
    pitch_rate: f32,
}

fn follow(current: f32, target: f32, rate: f32, dt: f32) -> f32 {
    current + (target - current) * (rate * dt).min(1.0)
}

impl Ship {
    /// New ship at `pose`, cruising, with a full hull.
    pub fn new(pose: Pose) -> Self {
        Self {
            pose,
            velocity: pose.forward() * CRUISE_SPEED,
            hull: MAX_HULL,
            boost: false,
            invulnerable: 0.0,
            yaw_rate: 0.0,
            pitch_rate: 0.0,
        }
    }

    pub fn speed(&self) -> f32 {
        self.velocity.length()
    }

    pub fn step(&mut self, input: ShipInput, dt: f32) {
        let yaw_in = input.yaw.clamp(-1.0, 1.0);
        let pitch_in = input.pitch.clamp(-1.0, 1.0);
        self.boost = input.boost;
        self.yaw_rate = follow(self.yaw_rate, yaw_in * MAX_YAW_RATE, TURN_SMOOTHING, dt);
        self.pitch_rate = follow(
            self.pitch_rate,
            pitch_in * MAX_PITCH_RATE,
            TURN_SMOOTHING,
            dt,
        );

        let p = &mut self.pose;
        p.yaw = wrap_angle(p.yaw - self.yaw_rate * dt);
        p.pitch = (p.pitch + self.pitch_rate * dt).clamp(-PITCH_LIMIT, PITCH_LIMIT);
        let roll_target = self.yaw_rate / MAX_YAW_RATE * MAX_ROLL;
        p.roll = follow(p.roll, roll_target, ROLL_SMOOTHING, dt);

        let speed = if self.boost {
            BOOST_SPEED
        } else {
            CRUISE_SPEED
        };
        let target = p.forward() * speed;
        self.velocity =
            self.velocity + (target - self.velocity) * (VELOCITY_SMOOTHING * dt).min(1.0);
        p.position += self.velocity * dt;
        self.invulnerable = (self.invulnerable - dt).max(0.0);
    }

    /// Takes one hull point unless invulnerable; returns whether damage was applied.
    pub fn take_hit(&mut self) -> bool {
        if self.invulnerable > 0.0 || self.hull == 0 {
            return false;
        }
        self.hull -= 1;
        self.invulnerable = INVULNERABILITY_SECS;
        true
    }

    /// Back at `pose` with a full hull, briefly invulnerable.
    pub fn respawn(&mut self, pose: Pose) {
        *self = Ship::new(pose);
        self.invulnerable = INVULNERABILITY_SECS;
    }
}

#[cfg(test)]
#[path = "ship.test.rs"]
mod tests;
