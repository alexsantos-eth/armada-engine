//! What a blow does to the screen and the clock: the camera jolts for a moment and the world holds
//! still for a couple of frames, so a hit reads as heavy.

/// Real milliseconds the world holds still on a blow.
pub(crate) const HITSTOP_STRIKE_MS: f64 = 45.0;
/// Real milliseconds the world holds still on the blow that fells.
pub(crate) const HITSTOP_FELL_MS: f64 = 90.0;
/// Real milliseconds the camera jolt of a blow lasts.
pub(crate) const KICK_STRIKE_MS: f64 = 130.0;
/// Real milliseconds the camera jolt of a felling lasts.
pub(crate) const KICK_FELL_MS: f64 = 260.0;
/// Widest jolt of a blow, as a share of the tile's width.
pub(crate) const KICK_STRIKE: f64 = 0.018;
/// Widest jolt of a felling, as a share of the tile's width.
pub(crate) const KICK_FELL: f64 = 0.05;

/// The camera jolt and the stillness in flight.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Kick {
    strength: f64,
    left_ms: f64,
    total_ms: f64,
    hold_ms: f64,
}

impl Kick {
    /// A blow lands (`felled`: the one that gives way): jolts the camera and holds the world.
    pub(crate) fn blow(&mut self, felled: bool) {
        let (strength, ms, hold) = if felled {
            (KICK_FELL, KICK_FELL_MS, HITSTOP_FELL_MS)
        } else {
            (KICK_STRIKE, KICK_STRIKE_MS, HITSTOP_STRIKE_MS)
        };
        if strength * (ms) >= self.strength * self.left_ms {
            self.strength = strength;
            self.left_ms = ms;
            self.total_ms = ms;
        }
        self.hold_ms = self.hold_ms.max(hold);
    }

    /// The part of `elapsed_ms` the simulation may run: what is left once the stillness has
    /// taken its share.
    pub(crate) fn thaw(&mut self, elapsed_ms: f64) -> f64 {
        let held = self.hold_ms.min(elapsed_ms.max(0.0));
        self.hold_ms -= held;
        elapsed_ms.max(0.0) - held
    }

    /// Ages the jolt by `elapsed_ms` of real time.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        self.left_ms = (self.left_ms - elapsed_ms.max(0.0)).max(0.0);
    }

    /// The screen offset of the jolt, in tile widths: it rattles in two axes and dies away.
    pub(crate) fn offset(&self) -> (f64, f64) {
        if self.left_ms <= 0.0 || self.total_ms <= 0.0 {
            return (0.0, 0.0);
        }
        let fade = self.left_ms / self.total_ms;
        let phase = (self.total_ms - self.left_ms) / 16.0;
        let amount = self.strength * fade * fade;
        (
            amount * (phase * 2.1).sin(),
            amount * (phase * 2.9 + 1.0).cos(),
        )
    }
}

#[cfg(test)]
#[path = "kick.test.rs"]
mod tests;
