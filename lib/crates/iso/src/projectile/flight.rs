//! A thrown shot: a body that obeys gravity and the terrain, and the throw that launches it.

use crate::debris::{Body, FALL_STEP, Floor};
use crate::projection::GridPoint;

/// Shots in the air or lying about at once; the oldest gives way to a new throw.
pub const MAX_SHOTS: usize = 8;

/// Milliseconds a shot must wait after a throw before the next one leaves.
pub const COOLDOWN_MS: f64 = 220.0;

/// Columns per second a throw at the weakest and at the strongest power leaves at.
pub const SPEED_RANGE: (f64, f64) = (2.5, 6.5);

/// Blocks per second a throw rises at, so the arc is the same however hard it goes.
pub const LOFT: f64 = 6.0;

/// Milliseconds a shot keeps glowing once it lies still, before it goes out.
pub const EMBER_MS: f64 = 1400.0;

/// What a step of a flight ran into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Impact {
    /// The top of a column, or the water.
    Ground,
    /// The side of a column taller than the shot.
    Wall,
}

/// One shot, from the throw to the moment it goes out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub body: Body,
    /// Milliseconds since it left the hand.
    pub age_ms: f64,
    /// Milliseconds it has lain still.
    pub rest_ms: f64,
}

/// The velocity of a throw towards `direction` (a unit vector of columns) at `power`, 0 to 1.
pub fn launch_velocity(direction: GridPoint, power: f64) -> [f64; 3] {
    let power = if power.is_finite() {
        power.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let speed = SPEED_RANGE.0 + (SPEED_RANGE.1 - SPEED_RANGE.0) * power;
    [direction.x * speed, direction.y * speed, LOFT]
}

impl Flight {
    /// A shot that leaves `from` (columns and blocks above sea level) towards `direction`.
    pub fn thrown(from: [f64; 3], direction: GridPoint, power: f64) -> Self {
        Self {
            body: Body {
                at: from,
                velocity: launch_velocity(direction, power),
                resting: false,
                afloat: false,
                age: 0.0,
            },
            age_ms: 0.0,
            rest_ms: 0.0,
        }
    }

    /// Advances the flight by one [`FALL_STEP`] over `ground` and says what it struck, if anything.
    pub fn step(&mut self, ground: &dyn Fn(i32, i32) -> Option<Floor>) -> Option<Impact> {
        self.age_ms += FALL_STEP * 1000.0;
        if self.body.resting {
            self.rest_ms += FALL_STEP * 1000.0;
            return None;
        }
        let before = self.body.velocity;
        self.body.step(ground);
        let after = self.body.velocity;
        let wall = (0..2).any(|axis| before[axis] * after[axis] < 0.0);
        let landed = self.body.resting || (before[2] < 0.0 && after[2] > 0.0);
        if wall {
            Some(Impact::Wall)
        } else if landed {
            Some(Impact::Ground)
        } else {
            None
        }
    }

    /// Whether it has gone out: it lay still for [`EMBER_MS`].
    pub fn spent(&self) -> bool {
        self.rest_ms >= EMBER_MS
    }

    /// How much of its glow is left, 1 in flight and 0 when it goes out.
    pub fn glow(&self) -> f64 {
        (1.0 - self.rest_ms / EMBER_MS).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
#[path = "flight.test.rs"]
mod tests;
