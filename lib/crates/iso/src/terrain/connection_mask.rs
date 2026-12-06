//! Connection mask of a path column: which of its neighbours continue the road.

use crate::grid::WorldCoord;
use crate::terrain::{TerrainMaterial, is_road};

/// The sides of `coord` that host a path, as a four-bit mask matching the path block artwork: bit
/// `1` is +x, bit `2` +y, bit `4` -x and bit `8` -y.
pub fn connection_mask(
    coord: WorldCoord,
    at: impl Fn(WorldCoord) -> Option<TerrainMaterial>,
) -> u8 {
    const SIDES: [(i32, i32, u8); 4] = [(1, 0, 1), (0, 1, 2), (-1, 0, 4), (0, -1, 8)];
    let mut mask = 0u8;
    for (dx, dy, bit) in SIDES {
        let neighbour = WorldCoord {
            x: coord.x + dx,
            y: coord.y + dy,
        };
        if at(neighbour).is_some_and(is_road) {
            mask |= bit;
        }
    }
    mask
}

/// Whether `coord` is part of a road two columns wide: it sits in a square of four road columns.
pub fn is_wide_road(coord: WorldCoord, at: impl Fn(WorldCoord) -> Option<TerrainMaterial>) -> bool {
    let road = |dx: i32, dy: i32| {
        at(WorldCoord {
            x: coord.x + dx,
            y: coord.y + dy,
        })
        .is_some_and(is_road)
    };
    [(1, 1), (1, -1), (-1, 1), (-1, -1)]
        .into_iter()
        .any(|(dx, dy)| road(dx, 0) && road(0, dy) && road(dx, dy))
}

#[cfg(test)]
#[path = "connection_mask.test.rs"]
mod tests;
