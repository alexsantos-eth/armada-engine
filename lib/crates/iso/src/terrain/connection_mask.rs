use crate::grid::WorldCoord;
use crate::terrain::{TerrainMaterial, is_road};

/// The sides of `coord` that host a path, as a four-bit mask matching the path block artwork: bit `1` is +x.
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

/// The sides of `coord` that join a road one column wide: road neighbours that are not part of a wide road.
pub fn narrow_road_mask(
    coord: WorldCoord,
    at: impl Fn(WorldCoord) -> Option<TerrainMaterial>,
) -> u8 {
    const SIDES: [(i32, i32, u8); 4] = [(1, 0, 1), (0, 1, 2), (-1, 0, 4), (0, -1, 8)];
    SIDES
        .into_iter()
        .filter(|&(dx, dy, _)| {
            let neighbour = WorldCoord {
                x: coord.x + dx,
                y: coord.y + dy,
            };
            at(neighbour).is_some_and(is_road) && !is_wide_road(neighbour, &at)
        })
        .fold(0, |mask, (_, _, bit)| mask | bit)
}

#[cfg(test)]
#[path = "connection_mask.test.rs"]
mod tests;
