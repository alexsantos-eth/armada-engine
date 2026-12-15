//! What the beds ask of the ground around the player: the nearest water for the surf, the grass
//! for the crickets and the trees within hearing for the birds.

use iso::items::{ItemCatalog, ToolKind};
use iso::projection::GridPoint;
use iso::services::soundscape::{HEARING_FAR, WAVES_REACH, distance};
use iso::terrain::TerrainMaterial;
use iso::world::ChunkManager;

/// Columns between samples when looking for water around the player.
const WATER_SEARCH_STEP: usize = 2;

/// Columns to the nearest water around `listener`, within the reach of the surf, looking at
/// every other column.
pub(crate) fn nearest_water(manager: &ChunkManager, listener: GridPoint) -> Option<f64> {
    let centre = iso::player::physics::get_player_column(listener);
    let reach = WAVES_REACH.ceil() as i32;
    let mut nearest: Option<f64> = None;
    for dx in (-reach..=reach).step_by(WATER_SEARCH_STEP) {
        for dy in (-reach..=reach).step_by(WATER_SEARCH_STEP) {
            let (x, y) = (centre.x + dx, centre.y + dy);
            let wet = manager
                .column_at(x, y)
                .is_some_and(|column| column.surface == TerrainMaterial::Water);
            if wet {
                let at = GridPoint {
                    x: f64::from(x) + 0.5,
                    y: f64::from(y) + 0.5,
                };
                let apart = distance(at, listener);
                nearest = Some(nearest.map_or(apart, |known| known.min(apart)));
            }
        }
    }
    nearest
}

/// Whether the player stands on grass of a biome without snow: where the crickets sing.
pub(crate) fn on_cricket_ground(manager: &ChunkManager, listener: GridPoint) -> bool {
    let cell = iso::player::physics::get_player_column(listener);
    let grass = manager
        .column_at(cell.x, cell.y)
        .is_some_and(|column| column.surface == TerrainMaterial::Grass);
    let snowy = manager
        .biomes()
        .is_some_and(|world| world.biome(cell.x, cell.y).snowy);
    grass && !snowy
}

/// The trees within hearing of the player: entities gathered with an axe, by their cell centres,
/// from the chunks around.
pub(crate) fn trees_in_hearing(
    manager: &ChunkManager,
    items: &ItemCatalog,
    listener: GridPoint,
) -> Vec<GridPoint> {
    let centre = iso::grid::to_chunk_coord(iso::player::physics::get_player_column(listener));
    let reach = (HEARING_FAR / f64::from(iso::grid::CHUNK_SIZE)).ceil() as i32;
    let mut trees = Vec::new();
    for dx in -reach..=reach {
        for dy in -reach..=reach {
            let coord = iso::grid::ChunkCoord {
                cx: centre.cx + dx,
                cy: centre.cy + dy,
            };
            let Some(entities) = manager.entities_chunk(coord) else {
                continue;
            };
            for entity in entities {
                let axe = items
                    .harvest_rule(entity.type_())
                    .is_some_and(|rule| rule.tool == Some(ToolKind::Axe));
                let at = GridPoint {
                    x: f64::from(entity.x()) + 0.5,
                    y: f64::from(entity.y()) + 0.5,
                };
                if axe && distance(at, listener) < HEARING_FAR {
                    trees.push(at);
                }
            }
        }
    }
    trees
}

#[cfg(test)]
#[path = "soundscape_ground.test.rs"]
mod tests;
