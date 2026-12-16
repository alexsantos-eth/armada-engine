//! The windows of each building, as the voxel pipeline packed them
//! (`artifacts/vox/clay/vox_windows_pack.py` → `content/json/entity-windows.json`).

use std::collections::HashMap;

use serde::Deserialize;

use crate::debris::{
    VOXELS_PER_BLOCK, VOXELS_PER_TILE, footprint_offset, model_to_grid, parts_key,
};
use crate::projection::GridPoint;

/// One lit opening, a window or a door: the middle of its pane on the outer face of a wall.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opening {
    /// Columns from the anchor tile's centre.
    pub at: GridPoint,
    /// Blocks above the ground, to the middle of the pane.
    pub height: f64,
    /// Width of the pane across the wall, in columns.
    pub width: f64,
    /// Height of the pane, in blocks.
    pub tall: f64,
    /// The unit step on the grid that goes out of the wall, the way its light falls.
    pub out: GridPoint,
    /// A door, which reaches the ground; a window hangs on the wall.
    pub door: bool,
}

/// Why the windows could not be read.
#[derive(Debug)]
pub enum WindowsError {
    /// Not the JSON this module reads.
    Json(serde_json::Error),
    /// A file measured in other units than the engine's.
    Units,
}

impl std::fmt::Display for WindowsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(error) => write!(f, "entity windows: {error}"),
            Self::Units => write!(f, "entity windows: voxels per tile or block do not match"),
        }
    }
}

impl std::error::Error for WindowsError {}

#[derive(Deserialize)]
struct RawOpening {
    kind: String,
    at: [f64; 3],
    face: String,
    size: [f64; 2],
}

#[derive(Deserialize)]
struct RawBuilding {
    tiles: [u32; 3],
    openings: Vec<RawOpening>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCatalog {
    voxels_per_tile: f64,
    voxels_per_block: f64,
    entities: HashMap<String, RawBuilding>,
}

/// The lit openings of every building that has any, found by its sprite.
#[derive(Clone, Debug, Default)]
pub struct WindowCatalog {
    buildings: HashMap<String, Vec<Opening>>,
}

/// Reads `content/json/entity-windows.json`.
pub fn parse_windows(json: &str) -> Result<WindowCatalog, WindowsError> {
    let raw: RawCatalog = serde_json::from_str(json).map_err(WindowsError::Json)?;
    if raw.voxels_per_tile != VOXELS_PER_TILE || raw.voxels_per_block != VOXELS_PER_BLOCK {
        return Err(WindowsError::Units);
    }
    let buildings = raw
        .entities
        .into_iter()
        .map(|(key, building)| {
            let corner = footprint_offset(building.tiles);
            let openings = building
                .openings
                .iter()
                .map(|opening| {
                    let moved = model_to_grid(opening.at[0], opening.at[1]);
                    // The model's +x is the grid's -y and its +y the grid's -x.
                    let out = if opening.face == "x" {
                        GridPoint { x: 0.0, y: -1.0 }
                    } else {
                        GridPoint { x: -1.0, y: 0.0 }
                    };
                    Opening {
                        at: GridPoint {
                            x: moved.x + corner.x,
                            y: moved.y + corner.y,
                        },
                        height: opening.at[2] / VOXELS_PER_BLOCK,
                        width: opening.size[0] / VOXELS_PER_TILE,
                        tall: opening.size[1] / VOXELS_PER_BLOCK,
                        out,
                        door: opening.kind == "door",
                    }
                })
                .collect();
            (key, openings)
        })
        .collect();
    Ok(WindowCatalog { buildings })
}

impl WindowCatalog {
    /// The lit openings of the building drawn with `sprite` (`/assets/house/block_house_stone.png`).
    pub fn of_sprite(&self, sprite: &str) -> &[Opening] {
        self.buildings
            .get(parts_key(sprite))
            .map_or(&[], Vec::as_slice)
    }

    /// How many buildings have lit openings.
    pub fn len(&self) -> usize {
        self.buildings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.buildings.is_empty()
    }
}

#[cfg(test)]
#[path = "catalog.test.rs"]
mod tests;
