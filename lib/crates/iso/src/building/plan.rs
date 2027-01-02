use iso_engine_core::building::{PlacingConfig, is_near};

use super::catalog::BuildGroup;
use crate::entities::{
    Entity, EntityBlueprint, get_entity_footprint_for, get_shape_footprint, placement_by_hand,
};
use crate::grid::{ChunkCoord, WorldCoord, WorldRect, chunks_in_rect, to_chunk_coord};
use crate::player::physics::PLAYER_RADIUS;
use crate::terrain::TerrainMaterial;
use crate::world::ChunkManager;

/// Columns around a cell what a shelf needs has to stand within.
pub const NEEDS_REACH: i32 = 12;
/// Columns the widest entity covers from its anchor.
const FOOTPRINT_MOST: i32 = 8;
/// How what is being placed goes along with the player, who walks off it towards the viewer.
pub const PLACING: PlacingConfig = PlacingConfig {
    body_radius: PLAYER_RADIUS,
    ..PlacingConfig::DEFAULT
};

/// The entities of the chunks `area` touches.
fn standing_in(manager: &ChunkManager, area: WorldRect) -> impl Iterator<Item = &Entity> {
    chunks_in_rect(area)
        .into_iter()
        .filter_map(|coord: ChunkCoord| manager.entities_chunk(coord))
        .flatten()
}

/// The square of `reach` columns around `cell`.
fn around(cell: WorldCoord, reach: i32) -> WorldRect {
    WorldRect {
        min_x: cell.x - reach,
        min_y: cell.y - reach,
        max_x: cell.x + reach,
        max_y: cell.y + reach,
    }
}

/// Whether what `group` needs stands within [`NEEDS_REACH`] columns of `cell`.
pub fn has_needs(manager: &ChunkManager, group: &BuildGroup, cell: WorldCoord) -> bool {
    let Some(needs) = group.needs.as_deref() else {
        return true;
    };
    let places = standing_in(manager, around(cell, NEEDS_REACH))
        .filter(|entity| entity.type_() == needs)
        .map(|entity| WorldCoord {
            x: entity.x(),
            y: entity.y(),
        });
    is_near(cell, NEEDS_REACH, places)
}

/// The level `blueprint` would stand at anchored on `cell`, if it fits there with what already stands.
pub fn fits_by_hand(
    manager: &ChunkManager,
    cell: WorldCoord,
    blueprint: &EntityBlueprint,
) -> Option<i32> {
    let (wide, deep) = blueprint.shape.size();
    let area = WorldRect {
        min_x: cell.x,
        min_y: cell.y,
        max_x: cell.x + wide - 1,
        max_y: cell.y + deep - 1,
    };
    let columns: Vec<_> = chunks_in_rect(area)
        .into_iter()
        .filter_map(|coord| manager.terrain_chunk(coord))
        .flatten()
        .copied()
        .collect();
    let standing: Vec<Entity> = standing_in(manager, around(cell, FOOTPRINT_MOST))
        .cloned()
        .collect();
    placement_by_hand(cell, blueprint, &columns, &standing).map(|placed| placed.elevation)
}

/// The ids of what stands on the cells `blueprint` would cover anchored on `cell`.
pub fn in_the_way(
    manager: &ChunkManager,
    cell: WorldCoord,
    blueprint: &EntityBlueprint,
) -> Vec<String> {
    let cells = get_shape_footprint(cell, &blueprint.shape);
    standing_in(manager, around(cell, FOOTPRINT_MOST))
        .filter(|entity| {
            let feet = get_entity_footprint_for(entity);
            cells.iter().any(|cell| feet.contains(cell))
        })
        .map(|entity| entity.id().to_owned())
        .collect()
}

/// Whether the ground of `cell` can be laid with `surface`: dry, bare and not already so.
pub fn takes_surface(manager: &ChunkManager, cell: WorldCoord, surface: TerrainMaterial) -> bool {
    let Some(column) = manager.column_at(cell.x, cell.y) else {
        return false;
    };
    let bare = manager
        .entities_chunk(to_chunk_coord(cell))
        .is_some_and(|_| {
            !standing_in(manager, around(cell, 1))
                .any(|entity| get_entity_footprint_for(entity).contains(&cell))
        });
    let paved = matches!(
        column.surface,
        TerrainMaterial::Water | TerrainMaterial::Stairs | TerrainMaterial::Ice
    );
    bare && !paved && column.elevation >= 0 && column.surface != surface
}

#[cfg(test)]
#[path = "plan.test.rs"]
mod tests;
