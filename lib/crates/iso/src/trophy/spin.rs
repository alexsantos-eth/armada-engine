//! Where the trophy stands and which turn of its sheet it shows.

use crate::grid::WorldCoord;

/// Where the trophy stands from the column the player spawns on, in columns.
pub const TROPHY_OFFSET: (i32, i32) = (1, 0);
/// Milliseconds the trophy takes to turn once all the way round.
pub const TURN_MS: f64 = 4800.0;

/// The column the trophy stands on, given the column the player spawns on.
pub fn trophy_cell(spawn: WorldCoord) -> WorldCoord {
    WorldCoord {
        x: spawn.x + TROPHY_OFFSET.0,
        y: spawn.y + TROPHY_OFFSET.1,
    }
}

/// The frame of a sheet of `frames` turns that the trophy shows `elapsed_ms` into its spin.
pub fn spin_frame(elapsed_ms: f64, frames: usize) -> usize {
    if frames == 0 {
        return 0;
    }
    let turn = (elapsed_ms / TURN_MS).rem_euclid(1.0);
    ((turn * frames as f64) as usize).min(frames - 1)
}

#[cfg(test)]
#[path = "spin.test.rs"]
mod tests;
