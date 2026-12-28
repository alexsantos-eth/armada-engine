use iso::player::physics::get_player_facing;
use iso::projection::GridPoint;

/// Facings a sheet draws, and the real milliseconds a figure takes to turn one of them.
const FACINGS: i32 = 16;
pub(super) const TURN_MS: f64 = 34.0;
/// Columns a figure of the player's size covers in a whole walk cycle.
pub(super) const STRIDE: f64 = 1.15;
/// Columns of the walk sheet after the standing one.
const WALK_POSES: usize = 8;

/// How a figure of the fight turns and walks on screen.
#[derive(Clone, Copy, Debug)]
pub(super) struct Gait {
    facing: i32,
    turning_ms: f64,
    walked: f64,
    drawn_at: GridPoint,
    /// Whether it was drawn this frame.
    pub(super) seen: bool,
}

impl Gait {
    /// Someone first drawn at `at` looking along `heading`, each `id` on its own foot.
    pub(super) fn new(id: u64, heading: GridPoint, at: GridPoint) -> Self {
        Self {
            facing: facing_of(heading),
            turning_ms: 0.0,
            walked: (id % 8) as f64 * STRIDE / 8.0,
            drawn_at: at,
            seen: true,
        }
    }

    /// Takes a frame: turns it towards `heading` and answers with the columns it moved since the last one.
    pub(super) fn step(&mut self, heading: GridPoint, at: GridPoint, elapsed_ms: f64) -> f64 {
        let moved = (at.x - self.drawn_at.x).hypot(at.y - self.drawn_at.y);
        self.drawn_at = at;
        self.seen = true;
        self.turn(facing_of(heading), elapsed_ms);
        moved
    }

    /// The facing it is drawn in.
    pub(super) const fn facing(&self) -> usize {
        self.facing as usize
    }

    /// The column of the walk sheet after `moved` columns more, for a figure `size` times the player.
    pub(super) fn stride(&mut self, moved: f64, size: f64) -> usize {
        self.walked += moved / size;
        let share = (self.walked / STRIDE).fract();
        1 + ((share * WALK_POSES as f64) as usize).min(WALK_POSES - 1)
    }

    /// Turns towards `target` by the shorter way round, one facing every [`TURN_MS`].
    fn turn(&mut self, target: i32, elapsed_ms: f64) {
        if self.facing == target {
            self.turning_ms = 0.0;
            return;
        }
        self.turning_ms += elapsed_ms.max(0.0);
        let steps = (self.turning_ms / TURN_MS).floor();
        self.turning_ms -= steps * TURN_MS;
        let apart = (target - self.facing + FACINGS / 2).rem_euclid(FACINGS) - FACINGS / 2;
        let step = (steps as i32).min(apart.abs()) * apart.signum();
        self.facing = (self.facing + step).rem_euclid(FACINGS);
    }
}

/// The facing that looks along `heading`.
fn facing_of(heading: GridPoint) -> i32 {
    get_player_facing(heading).unwrap_or(0) as i32
}

#[cfg(test)]
#[path = "gait.test.rs"]
mod tests;
