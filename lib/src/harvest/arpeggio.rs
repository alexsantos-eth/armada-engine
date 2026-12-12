//! The notes a rarer pickup adds to its chime, played one after another as a rising arpeggio.

/// Real milliseconds between one note of the arpeggio and the next.
pub(crate) const STEP_MS: f64 = 65.0;

/// Notes waiting their turn, each as the milliseconds left before it sounds and its semitones.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Arpeggio {
    waiting: Vec<(f64, i32)>,
}

impl Arpeggio {
    /// Queues `intervals` over `base` semitones, the first one `STEP_MS` from now and each next one
    /// a step after it. Notes still waiting from an earlier pickup stay in the queue.
    pub(crate) fn queue(&mut self, base: i32, intervals: &[i32], max: i32) {
        for (index, interval) in intervals.iter().enumerate() {
            let at = STEP_MS * (index + 1) as f64;
            self.waiting.push((at, (base + interval).min(max)));
        }
    }

    /// Ages the queue by `elapsed_ms` and returns the notes whose turn has come, in order.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) -> Vec<i32> {
        let mut due = Vec::new();
        self.waiting.retain_mut(|(left, note)| {
            *left -= elapsed_ms.max(0.0);
            if *left <= 0.0 {
                due.push(*note);
                false
            } else {
                true
            }
        });
        due
    }
}

#[cfg(test)]
#[path = "arpeggio.test.rs"]
mod tests;
