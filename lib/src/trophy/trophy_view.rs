//! The spinning trophy's state and where its drawing lands on screen.

use iso::assets::{InkBox, SpriteLayout, ink_layout};
use iso::grid::WorldCoord;
use iso::projection::{GridPoint, ProjectionConfig, ScreenPoint};

use crate::game::scene::player_feet;

/// The trophy: the column it stands on and how long it has been turning.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Trophy {
    cell: WorldCoord,
    elapsed_ms: f64,
}

/// Where a trophy is drawn: its place in the grid, its feet on screen and its sprite's rectangle.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TrophyStand {
    pub at: GridPoint,
    pub feet: ScreenPoint,
    pub layout: SpriteLayout,
    /// The height of the column's top it stands on.
    pub level: f64,
}

impl Trophy {
    /// The trophy beside the column the player spawns on.
    pub(crate) fn at(spawn: WorldCoord) -> Self {
        Self {
            cell: iso::trophy::trophy_cell(spawn),
            elapsed_ms: 0.0,
        }
    }

    /// The column it stands on.
    pub(crate) fn cell(&self) -> WorldCoord {
        self.cell
    }

    /// Turns it on by `ms`.
    pub(crate) fn advance(&mut self, ms: f64) {
        self.elapsed_ms += ms;
    }

    /// The frame of a sheet of `columns` turns it shows now.
    pub(crate) fn frame(&self, columns: usize) -> usize {
        iso::trophy::spin_frame(self.elapsed_ms, columns)
    }

    /// Where its drawing lands when its column's top is at `elevation`, or `None` while that
    /// column is not loaded.
    pub(crate) fn stand_on(
        &self,
        elevation: Option<i32>,
        projection: ProjectionConfig,
        ink: InkBox,
    ) -> Option<TrophyStand> {
        elevation.map(|elevation| self.stand(f64::from(elevation), projection, ink))
    }

    /// Where its drawing lands when its column's top is at `elevation`.
    fn stand(&self, elevation: f64, projection: ProjectionConfig, ink: InkBox) -> TrophyStand {
        let at = GridPoint {
            x: f64::from(self.cell.x),
            y: f64::from(self.cell.y),
        };
        let feet = player_feet(at, elevation, projection);
        TrophyStand {
            at,
            feet,
            layout: ink_layout(feet, ink, projection.tile_width),
            level: elevation,
        }
    }
}

#[cfg(test)]
#[path = "trophy_view.test.rs"]
mod tests;
