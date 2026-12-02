//! The chase camera: behind and above the ship, following its heading through critically damped
//! springs, with the field of view opening a little under boost.
//!
//! Everything here is relative to the ship's position (the draw origin), so no large coordinate
//! reaches an `f32` matrix.

use iso::space::{Pose, Vec3 as DomainVec3, forward_from};
use macroquad::prelude::*;

/// Distance behind the ship at cruise, in world units.
pub(crate) const DISTANCE: f32 = 18.0;
/// Extra distance behind the ship under boost.
pub(crate) const BOOST_DISTANCE: f32 = 5.0;
/// Height above the ship's line of flight.
pub(crate) const HEIGHT: f32 = 7.5;
/// How far ahead of the ship the camera looks.
pub(crate) const LOOK_AHEAD: f32 = 38.0;
/// How far below the ship's line of flight the camera aims, which lifts the ship up the screen so
/// its flame stays in view.
pub(crate) const LOOK_DROP: f32 = 7.0;
/// Field of view at cruise, radians.
pub(crate) const FOV: f32 = 0.9;
/// Field of view under boost, radians.
pub(crate) const BOOST_FOV: f32 = 1.06;
/// Natural frequency of the heading spring (1/s): higher follows tighter.
pub(crate) const TURN_OMEGA: f32 = 6.5;
/// Natural frequency of the distance and field-of-view springs (1/s).
pub(crate) const ZOOM_OMEGA: f32 = 4.0;

/// A domain vector in Macroquad's maths.
pub(crate) fn glam_of(v: DomainVec3) -> Vec3 {
    vec3(v.x, v.y, v.z)
}

/// One step of a critically damped spring: `(value, velocity)` moved towards `target`.
pub(crate) fn spring(value: f32, velocity: f32, target: f32, omega: f32, dt: f32) -> (f32, f32) {
    let gap = value - target;
    let decay = (-omega * dt).exp();
    let push = (velocity + omega * gap) * dt;
    (
        target + (gap + push) * decay,
        (velocity - omega * push) * decay,
    )
}

fn nearest_turn(from: f32, to: f32) -> f32 {
    from + iso::space::wrap_angle(to - from)
}

/// Where the camera stands and looks, relative to the ship.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CameraView {
    pub(crate) eye: Vec3,
    pub(crate) target: Vec3,
    pub(crate) up: Vec3,
    pub(crate) fov: f32,
}

/// The camera's springs.
#[derive(Clone, Debug)]
pub(crate) struct ChaseCamera {
    yaw: f32,
    pitch: f32,
    yaw_rate: f32,
    pitch_rate: f32,
    distance: f32,
    distance_rate: f32,
    fov: f32,
    fov_rate: f32,
}

impl ChaseCamera {
    /// A camera at rest behind a ship posed at `pose`.
    pub(crate) fn new(pose: &Pose) -> Self {
        Self {
            yaw: pose.yaw,
            pitch: pose.pitch,
            yaw_rate: 0.0,
            pitch_rate: 0.0,
            distance: DISTANCE,
            distance_rate: 0.0,
            fov: FOV,
            fov_rate: 0.0,
        }
    }

    /// Puts the camera straight behind `pose`, at rest.
    pub(crate) fn snap(&mut self, pose: &Pose) {
        *self = Self::new(pose);
    }

    /// Follows the ship for `dt` seconds.
    pub(crate) fn step(&mut self, pose: &Pose, boost: bool, dt: f32) {
        let yaw_goal = nearest_turn(self.yaw, pose.yaw);
        (self.yaw, self.yaw_rate) = spring(self.yaw, self.yaw_rate, yaw_goal, TURN_OMEGA, dt);
        self.yaw = iso::space::wrap_angle(self.yaw);
        (self.pitch, self.pitch_rate) =
            spring(self.pitch, self.pitch_rate, pose.pitch, TURN_OMEGA, dt);
        let (distance, fov) = if boost {
            (DISTANCE + BOOST_DISTANCE, BOOST_FOV)
        } else {
            (DISTANCE, FOV)
        };
        (self.distance, self.distance_rate) =
            spring(self.distance, self.distance_rate, distance, ZOOM_OMEGA, dt);
        (self.fov, self.fov_rate) = spring(self.fov, self.fov_rate, fov, ZOOM_OMEGA, dt);
    }

    /// The camera for a ship heading as `pose` says now.
    pub(crate) fn view(&self, pose: &Pose) -> CameraView {
        let behind = glam_of(forward_from(self.yaw, self.pitch));
        let flat = Pose {
            roll: 0.0,
            yaw: self.yaw,
            pitch: self.pitch,
            ..*pose
        };
        let (_, up, _) = flat.axes();
        let up = glam_of(up);
        CameraView {
            eye: -behind * self.distance + up * HEIGHT,
            target: glam_of(forward_from(pose.yaw, pose.pitch)) * LOOK_AHEAD - up * LOOK_DROP,
            up,
            fov: self.fov,
        }
    }
}

#[cfg(test)]
#[path = "camera.test.rs"]
mod tests;
