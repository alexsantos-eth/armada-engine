//! The virtual stick's analog math.

use iso::player::{PLAYER_RUN_SPEED, PLAYER_SPEED};
use iso::projection::GridPoint;

/// Deflection below which the stick reads as idle.
pub(crate) const DEADZONE: f64 = 0.18;
/// Deflection at which the run modifier kicks in, mirroring Shift on the keyboard.
pub(crate) const RUN_THRESHOLD: f64 = 0.8;
/// Deflection a running stick has to drop under to walk again, so a thumb resting near
/// [`RUN_THRESHOLD`] does not flicker between the two gaits.
pub(crate) const RUN_RELEASE: f64 = 0.65;

/// Columns a second the stick asks for at `magnitude`: walking speed in proportion up to
/// [`RUN_THRESHOLD`], then on to the running speed at full tilt, with no jump where running starts.
pub(crate) fn stick_speed(magnitude: f64) -> f64 {
    let walk = PLAYER_SPEED * magnitude.min(RUN_THRESHOLD);
    if magnitude <= RUN_THRESHOLD {
        return walk;
    }
    let past = (magnitude - RUN_THRESHOLD) / (1.0 - RUN_THRESHOLD);
    walk + (PLAYER_RUN_SPEED - walk) * past.min(1.0)
}

/// What one stick sample produces: the walk vector, the analog magnitude and the run flag.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct StickReading {
    pub(crate) walk: GridPoint,
    pub(crate) magnitude: f64,
    pub(crate) run: bool,
}

/// Reads the stick at `(dx, dy)` screen pixels from the base centre, clamped to `radius`;
/// `was_running` is the last reading's run flag.
pub(crate) fn stick_reading(dx: f64, dy: f64, radius: f64, was_running: bool) -> StickReading {
    let idle = StickReading {
        walk: GridPoint { x: 0.0, y: 0.0 },
        magnitude: 0.0,
        run: false,
    };
    if radius <= 0.0 {
        return idle;
    }
    let len = dx.hypot(dy);
    let magnitude = (len / radius).min(1.0);
    if magnitude < DEADZONE {
        return idle;
    }
    let direction = world_direction(dx, dy).unwrap_or_default();
    let run = magnitude >= RUN_THRESHOLD || (was_running && magnitude >= RUN_RELEASE);
    let full = if run { PLAYER_RUN_SPEED } else { PLAYER_SPEED };
    let reach = stick_speed(magnitude) / full;
    StickReading {
        walk: GridPoint {
            x: direction.x * reach,
            y: direction.y * reach,
        },
        magnitude,
        run,
    }
}

/// The unit direction in world columns that a screen offset `(dx, dy)` points to, by the same
/// transform as the keyboard's: `None` where the offset is nothing.
pub(crate) fn world_direction(dx: f64, dy: f64) -> Option<GridPoint> {
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= f64::EPSILON {
        return None;
    }
    let across = dx / len;
    let up = -dy / len;
    let raw_x = across + up;
    let raw_y = up - across;
    let raw_len = raw_x.hypot(raw_y);
    Some(GridPoint {
        x: raw_x / raw_len,
        y: raw_y / raw_len,
    })
}

/// The knob position for an offset, clamped to `radius` so it never escapes the base.
pub(crate) fn clamp_offset(dx: f64, dy: f64, radius: f64) -> (f64, f64) {
    let len = dx.hypot(dy);
    if len <= radius || len == 0.0 {
        return (dx, dy);
    }
    (dx / len * radius, dy / len * radius)
}

#[cfg(test)]
#[path = "stick.test.rs"]
mod tests;
