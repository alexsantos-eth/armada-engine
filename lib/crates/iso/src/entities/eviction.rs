//! Entities left standing on terrain that cannot bear them once the roads are carved.

use crate::entities::entity::{Entity, get_entity_footprint_for};
use crate::grid::{CellMap, SpatialIndex};
use crate::terrain::TerrainColumn;

/// Removes from `entities` and `placed` every entity whose footprint now covers a column that does
/// not bear entities (the stairs a road laid over it), returning how many it removed.
pub fn evict_unsupported(
    columns: &[TerrainColumn],
    entities: &mut Vec<Entity>,
    placed: &mut SpatialIndex<Entity>,
) -> usize {
    let mut by_cell = CellMap::new();
    for column in columns {
        let _ = by_cell.insert(column.coord, column.surface);
    }
    let before = entities.len();
    entities.retain(|entity| {
        let bears = get_entity_footprint_for(entity).into_iter().all(|cell| {
            by_cell
                .get(cell)
                .ok()
                .flatten()
                .is_none_or(|surface| surface.bears_entities())
        });
        if !bears {
            placed.remove(entity);
        }
        bears
    });
    before - entities.len()
}

#[cfg(test)]
#[path = "eviction.test.rs"]
mod tests;
