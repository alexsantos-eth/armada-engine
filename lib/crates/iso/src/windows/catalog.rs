//! The windows of each building, as the voxel pipeline packed them
//! (`artifacts/vox/clay/vox_windows_pack.py` → `content/json/entity-windows.json`).

use std::collections::HashMap;

use serde::Deserialize;

use crate::debris::{
    VOXELS_PER_BLOCK, VOXELS_PER_TILE, footprint_offset, model_to_grid, parts_key,
};
use crate::projection::GridPoint;

/// One lit window: the middle of its glass on the wall of a building.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    /// Columns from the anchor tile's centre.
    pub at: GridPoint,
    /// Blocks above the ground.
    pub height: f64,
    /// Width of the glass across the wall, in columns.
    pub width: f64,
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
struct RawWindow {
    at: [f64; 3],
    size: [f64; 2],
}

#[derive(Deserialize)]
struct RawBuilding {
    tiles: [u32; 3],
    windows: Vec<RawWindow>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawCatalog {
    voxels_per_tile: f64,
    voxels_per_block: f64,
    entities: HashMap<String, RawBuilding>,
}

/// The lit windows of every building that has any, found by its sprite.
#[derive(Clone, Debug, Default)]
pub struct WindowCatalog {
    buildings: HashMap<String, Vec<Window>>,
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
            let windows = building
                .windows
                .iter()
                .map(|window| {
                    let moved = model_to_grid(window.at[0], window.at[1]);
                    Window {
                        at: GridPoint {
                            x: moved.x + corner.x,
                            y: moved.y + corner.y,
                        },
                        height: window.at[2] / VOXELS_PER_BLOCK,
                        width: window.size[0] / VOXELS_PER_TILE,
                    }
                })
                .collect();
            (key, windows)
        })
        .collect();
    Ok(WindowCatalog { buildings })
}

impl WindowCatalog {
    /// The lit windows of the building drawn with `sprite` (`/assets/house/block_house_stone.png`).
    pub fn of_sprite(&self, sprite: &str) -> &[Window] {
        self.buildings
            .get(parts_key(sprite))
            .map_or(&[], Vec::as_slice)
    }

    /// How many buildings have lit windows.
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
