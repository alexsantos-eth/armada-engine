//! The body of a character: a square that goes wherever the character goes, as tall as the
//! character. The player walks through it and the character gives way.

use super::look::npc_look;
use super::wander::Npc;
use crate::grid::WorldCoord;
use crate::player::PLAYER_RADIUS;
use crate::projection::GridPoint;

/// Where a character's body is right now and how big it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NpcBody {
    /// The point of the grid its square is centred on: where its feet are this tick.
    pub centre: GridPoint,
    /// Side of the square, in blocks.
    pub side: f64,
    /// Level of its feet.
    pub elevation: f64,
    /// How tall it is, in blocks.
    pub height: f64,
}

impl Npc {
    /// Its body this tick: a square centred on its feet, scaled by its look, that follows it
    /// through every step, climb and drop.
    pub fn body(&self) -> NpcBody {
        let pose = self.pose();
        let scale = npc_look(self.kind, self.id).scale;
        let (side, height) = self.kind.body_size();
        NpcBody {
            centre: GridPoint {
                x: pose.x,
                y: pose.y,
            },
            side: side * scale,
            elevation: pose.elevation + pose.height,
            height: height * scale,
        }
    }
}

impl NpcBody {
    /// Whether its square reaches into `cell`.
    pub fn covers(&self, cell: WorldCoord) -> bool {
        let half = self.side / 2.0;
        let reaches = |centre: f64, at: i32| {
            let at = f64::from(at);
            centre + half > at - 0.5 && centre - half < at + 0.5
        };
        reaches(self.centre.x, cell.x) && reaches(self.centre.y, cell.y)
    }

    /// Whether a player body at `point` with its feet at `feet` presses on it: their squares
    /// overlap and the player is not above it.
    pub fn pressed_by(&self, point: GridPoint, feet: f64) -> bool {
        let reach = PLAYER_RADIUS + self.side / 2.0;
        (point.x - self.centre.x).abs() < reach
            && (point.y - self.centre.y).abs() < reach
            && feet < self.elevation + self.height
    }
}

#[cfg(test)]
#[path = "body.test.rs"]
mod tests;
