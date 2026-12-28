use super::catalog::{BuildEntry, BuildGroup, Raised};
use crate::entities::{Entity, get_entity_footprint_for};
use crate::grid::{ChunkCoord, WorldCoord, WorldRect, chunks_in_rect, to_chunk_coord};
use crate::terrain::TerrainMaterial;
use crate::world::ChunkManager;

/// Columns around a cell what a shelf needs has to stand within.
pub const NEEDS_REACH: i32 = 12;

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
