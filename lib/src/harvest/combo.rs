//! The pickup chime climbs a scale while items are picked up one after another, and starts over
//! after a short pause.

/// Real milliseconds without a pickup after which the climb starts over.
pub(crate) const COMBO_WINDOW_MS: f64 = 1100.0;

/// Semitones above the chime's own pitch for each pickup of a run: a major scale over an octave and
/// a half, the last one held.
pub(crate) const LADDER: [i32; 10] = [0, 2, 4, 5, 7, 9, 11, 12, 14, 16];

/// How long the run of pickups is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct PickupCombo {
    count: usize,
    left_ms: f64,
}

impl PickupCombo {
    /// Counts a pickup and returns the semitones its chime is raised by.
    pub(crate) fn pick(&mut self) -> i32 {
        let steps = if self.left_ms > 0.0 { self.count } else { 0 };
        self.count = steps + 1;
        self.left_ms = COMBO_WINDOW_MS;
        LADDER[steps.min(LADDER.len() - 1)]
    }

    /// Ages the run by `elapsed_ms` of real time.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        self.left_ms = (self.left_ms - elapsed_ms.max(0.0)).max(0.0);
        if self.left_ms == 0.0 {
            self.count = 0;
        }
    }
}

#[cfg(test)]
#[path = "combo.test.rs"]
mod tests;
