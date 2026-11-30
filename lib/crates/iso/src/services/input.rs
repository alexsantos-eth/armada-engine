//! Normalized player input, independent of keyboard, touch or gamepad.

use crate::projection::GridPoint;

/// A normalized movement direction (unit vector, or (0,0) when idle).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NormalizedInput {
    pub walk: GridPoint,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub run: bool,
    /// Whether the key that straps the jetpack on was pressed this frame: a press, not a hold,
    /// so the client toggles the equipment with it. Flying itself is the jump key held.
    pub jetpack_pressed: bool,
    /// Whether the gather key is held: work on what is in reach accumulates while it is.
    pub gather_held: bool,
}

/// Source of normalized input events.
pub trait InputService {
    /// Polls the current input state. Called once per frame.
    fn poll(&mut self) -> NormalizedInput;
}

#[cfg(test)]
#[path = "input.test.rs"]
mod tests;
