//! Where a beach meets the water, which corners of a cell are cut so the shore reads as a line and
//! not as a row of teeth.

use crate::grid::WorldCoord;
use crate::terrain::TerrainMaterial;

/// A corner of a cell, from the one at the top of the screen, clockwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner {
    Top,
    Right,
    Bottom,
    Left,
}

/// The four corners, in drawing order.
pub const CORNERS: [Corner; 4] = [Corner::Top, Corner::Right, Corner::Bottom, Corner::Left];

impl Corner {
    /// The three cells that meet this corner besides the cell itself: the two that share an edge with
    /// it and the one across the corner.
    pub const fn others(self) -> [(i32, i32); 3] {
        match self {
            Self::Top => [(-1, 0), (0, -1), (-1, -1)],
            Self::Right => [(0, -1), (1, 0), (1, -1)],
            Self::Bottom => [(1, 0), (0, 1), (1, 1)],
            Self::Left => [(0, 1), (-1, 0), (-1, 1)],
        }
    }

    /// The corner's position in the cell, from `(0, 0)` to `(1, 1)` along x and y.
    pub const fn at(self) -> (f64, f64) {
        match self {
            Self::Top => (0.0, 0.0),
            Self::Right => (1.0, 0.0),
            Self::Bottom => (1.0, 1.0),
            Self::Left => (0.0, 1.0),
        }
    }
}

/// The corners of the sand column at `coord` that stand over open water: both neighbours that share
/// them and the cell across them are water. Those get cut. Only the left and right ones are, which
/// the screen cuts with a vertical line; the top and bottom ones keep their points.
pub fn cut_corners(
    coord: WorldCoord,
    surface_at: impl Fn(WorldCoord) -> Option<TerrainMaterial>,
) -> Vec<Corner> {
    if surface_at(coord) != Some(TerrainMaterial::Sand) {
        return Vec::new();
    }
    [Corner::Right, Corner::Left]
        .into_iter()
        .filter(|corner| {
            corner.others().iter().all(|&(dx, dy)| {
                surface_at(WorldCoord {
                    x: coord.x + dx,
                    y: coord.y + dy,
                }) == Some(TerrainMaterial::Water)
            })
        })
        .collect()
}

/// The corners of the water cell at `coord` that the shore fills in: the three cells that meet there
/// are sand at one level. Each comes with that level.
pub fn fill_corners(
    coord: WorldCoord,
    surface_at: impl Fn(WorldCoord) -> Option<TerrainMaterial>,
    height_at: impl Fn(WorldCoord) -> Option<i32>,
) -> Vec<(Corner, i32)> {
    if surface_at(coord) != Some(TerrainMaterial::Water) {
        return Vec::new();
    }
    CORNERS
        .into_iter()
        .filter_map(|corner| {
            let mut level = None;
            for (dx, dy) in corner.others() {
                let at = WorldCoord {
                    x: coord.x + dx,
                    y: coord.y + dy,
                };
                if surface_at(at) != Some(TerrainMaterial::Sand) {
                    return None;
                }
                let height = height_at(at)?;
                if level.is_some_and(|seen| seen != height) {
                    return None;
                }
                level = Some(height);
            }
            Some((corner, level?))
        })
        .collect()
}

#[cfg(test)]
#[path = "shore_cut.test.rs"]
mod tests;
