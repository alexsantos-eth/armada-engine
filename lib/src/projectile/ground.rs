//! What a shot finds under a column: the terrain, raised to the top of whatever solid stands on it.

use iso::debris::Floor;
use iso::player::PlayerGround;
use iso::terrain::TerrainMaterial;

/// The floor of column `(x, y)` for a shot: its terrain, or the top of the tallest solid entity on
/// it, which a shot below that top meets as a wall. `None` where the world is not there.
pub(crate) fn floor_at(ground: &dyn PlayerGround, x: i32, y: i32) -> Option<Floor> {
    let column = ground.column_at(x, y)?;
    let mut floor = Floor {
        top: f64::from(column.elevation),
        water: column.surface == TerrainMaterial::Water,
    };
    for obstacle in ground.occupancy_at(x, y) {
        if obstacle.blocked_side(0.0, 0.0) <= 0.0 {
            continue;
        }
        let top = obstacle.elevation.unwrap_or(floor.top) + obstacle.height.unwrap_or(1.0);
        if top > floor.top {
            floor = Floor { top, water: false };
        }
    }
    Some(floor)
}

#[cfg(test)]
#[path = "ground.test.rs"]
mod tests;
