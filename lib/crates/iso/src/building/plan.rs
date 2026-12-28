use super::catalog::{BuildEntry, BuildGroup, Raised};
use crate::entities::{
    Entity, EntityBlueprint, EntityLengthAxis, EntityShape, get_entity_footprint_for,
    placement_by_hand,
};
use crate::grid::{ChunkCoord, WorldCoord, WorldRect, chunks_in_rect, to_chunk_coord};
use crate::terrain::TerrainMaterial;
use crate::world::ChunkManager;

/// Columns around a cell what a shelf needs has to stand within.
pub const NEEDS_REACH: i32 = 12;
/// Columns the widest entity covers from its anchor.
const FOOTPRINT_MOST: i32 = 8;

impl BuildEntry {
    /// The blueprint of its look number `look`, going round; `None` for a surface.
    pub fn look(&self, look: usize) -> Option<&str> {
        match &self.raised {
            Raised::Looks(looks) => looks.get(look % looks.len().max(1)).map(String::as_str),
            Raised::Surface(_) => None,
        }
    }

    /// How many looks the player has to choose from.
    pub fn looks(&self) -> usize {
        match &self.raised {
            Raised::Looks(looks) => looks.len(),
            Raised::Surface(_) => 1,
        }
    }
}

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
    standing_in(manager, around(cell, NEEDS_REACH))
        .filter(|entity| entity.type_() == needs)
        .any(|entity| {
            let (dx, dy) = (entity.x() - cell.x, entity.y() - cell.y);
            dx.abs().max(dy.abs()) <= NEEDS_REACH
        })
}

/// Columns something of `shape` covers along x and along y.
pub fn shape_size(shape: &EntityShape) -> (i32, i32) {
    match shape.axis {
        EntityLengthAxis::X => (shape.length.max(1), shape.width.max(1)),
        EntityLengthAxis::Y => (shape.width.max(1), shape.length.max(1)),
    }
}

/// The anchor of something of `size` that stands right beside `under`, towards `side`.
pub fn anchor_beside(under: WorldCoord, side: (i32, i32), size: (i32, i32)) -> WorldCoord {
    let along = |from: i32, step: i32, size: i32| match step {
        1 => from + 1,
        -1 => from - size,
        _ => from - (size - 1) / 2,
    };
    WorldCoord {
        x: along(under.x, side.0, size.0),
        y: along(under.y, side.1, size.1),
    }
}

/// The level `blueprint` would stand at anchored on `cell`, if it fits there with what already stands.
pub fn fits_by_hand(
    manager: &ChunkManager,
    cell: WorldCoord,
    blueprint: &EntityBlueprint,
) -> Option<i32> {
    let (wide, deep) = shape_size(&blueprint.shape);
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
