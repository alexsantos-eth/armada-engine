use iso::combat::{AILMENTS, Hero};

/// Seconds the lens takes to follow what ails the player.
const FOLLOWS: f32 = 0.35;
/// Seconds after which the clock of the lens starts over: every wave of the shader fits whole in it.
const CLOCK_TURN: f32 = 20.0 * std::f32::consts::PI;

/// How the player's ailments feel through the camera, eased from one frame to the next.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Feeling {
    felt: [f32; AILMENTS.len()],
    clock: f32,
}

impl Feeling {
    /// Moves on `frame_ms` towards what `hero` carries.
    pub(crate) fn advance(&mut self, hero: &Hero, frame_ms: f64) {
        let seconds = (frame_ms / 1000.0) as f32;
        self.clock = (self.clock + seconds) % CLOCK_TURN;
        let step = seconds / FOLLOWS;
        for (felt, ailment) in self.felt.iter_mut().zip(AILMENTS) {
            let gap = hero.ails.strength(ailment) as f32 - *felt;
            *felt += gap.clamp(-step, step);
        }
    }

    /// What the grade's shader reads: how much burn, venom and daze, and its clock in seconds.
    pub(crate) const fn lens(&self) -> [f32; 4] {
        let [burn, venom, daze] = self.felt;
        [burn, venom, daze, self.clock]
    }
}

#[cfg(test)]
#[path = "feeling.test.rs"]
mod tests;
