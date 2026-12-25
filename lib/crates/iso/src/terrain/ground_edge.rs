use crate::grid::WorldCoord;

/// Corners of a column as `(dx, dy, bit)`: bit `1` is the +x −y corner, `2` +x +y, `4` −x +y and `8` −x −y.
const CORNERS: [(i32, i32, u8); 4] = [(1, -1, 1), (1, 1, 2), (-1, 1, 4), (-1, -1, 8)];

/// The corners of the grass column `coord` that touch bare ground, as the four-bit mask of its edge artwork.
pub fn ground_edge_mask(coord: WorldCoord, is_ground: impl Fn(WorldCoord) -> bool) -> u8 {
    let ground = |dx: i32, dy: i32| {
        is_ground(WorldCoord {
            x: coord.x + dx,
            y: coord.y + dy,
        })
    };
    CORNERS
        .into_iter()
        .filter(|&(dx, dy, _)| ground(dx, 0) || ground(0, dy) || ground(dx, dy))
        .fold(0, |mask, (_, _, bit)| mask | bit)
}

#[cfg(test)]
#[path = "ground_edge.test.rs"]
mod tests;
