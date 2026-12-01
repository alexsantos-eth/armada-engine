//! Which sides of a grass block drop away behind it.

use crate::grid::WorldCoord;
use crate::terrain::TerrainMaterial;

/// The sides of the block at `coord`, standing at `elevation`, that drop to lower dry ground, as a
/// two-bit mask matching the ledge block artwork: bit `1` is +x and bit `2` +y. They are the sides
/// the camera sees no face of, so the block's own edge has to show the drop. Water and stairs are
/// not ground that drops, and a missing neighbour drops nowhere.
pub fn ledge_mask(
    coord: WorldCoord,
    elevation: i32,
    at: impl Fn(WorldCoord) -> Option<(TerrainMaterial, i32)>,
) -> u8 {
    const SIDES: [(i32, i32, u8); 2] = [(1, 0, 1), (0, 1, 2)];
    let mut mask = 0u8;
    for (dx, dy, bit) in SIDES {
        let neighbour = WorldCoord {
            x: coord.x + dx,
            y: coord.y + dy,
        };
        if at(neighbour).is_some_and(|(material, height)| {
            height < elevation
                && !matches!(material, TerrainMaterial::Water | TerrainMaterial::Stairs)
        }) {
            mask |= bit;
        }
    }
    mask
}

#[cfg(test)]
#[path = "ledge_mask.test.rs"]
mod tests;
