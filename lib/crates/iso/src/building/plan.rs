use super::catalog::{BuildEntry, BuildGroup, Raised};
use crate::entities::{
    Entity, EntityBlueprint, get_entity_footprint_for, get_shape_footprint, placement_by_hand,
};
use crate::grid::{ChunkCoord, WorldCoord, WorldRect, chunks_in_rect, to_chunk_coord};
use crate::player::physics::PLAYER_RADIUS;
use crate::projection::GridPoint;
use crate::terrain::TerrainMaterial;
use crate::world::ChunkManager;

/// Columns around a cell what a shelf needs has to stand within.
pub const NEEDS_REACH: i32 = 12;
/// Columns the widest entity covers from its anchor.
const FOOTPRINT_MOST: i32 = 8;
/// Columns past the edge of its cells the player walks before what they are placing follows them.
pub const ANCHOR_HOLDS: f64 = 0.2;
/// Columns of detour a block up or down is worth when walking off what goes up.
const CLIMB_COSTS: f64 = 2.0;
/// Columns closer a way out counts for each column it is towards the viewer, so what goes up hides nobody.
const NEAR_VIEWER: f64 = 0.15;

impl BuildEntry {
    /// The blueprint of its look number `look`, going round; `None` for a surface.
    pub fn look(&self, look: usize) -> Option<&str> {
        match &self.raised {
            Raised::Looks(looks) => looks.get(look % looks.len().max(1)).map(String::as_str),
            Raised::Surface(_) | Raised::Tool(_) => None,
        }
    }

    /// How many looks the player has to choose from.
    pub fn looks(&self) -> usize {
        match &self.raised {
            Raised::Looks(looks) => looks.len(),
            Raised::Surface(_) | Raised::Tool(_) => 1,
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

/// The anchor of something of `size` with a player at `point` in its middle, or `held` until they are off it.
pub fn anchor_under(point: GridPoint, size: (i32, i32), held: Option<WorldCoord>) -> WorldCoord {
    let along = |at: f64, size: i32, held: Option<i32>| {
        let middle = at - f64::from(size - 1) / 2.0;
        held.filter(|held| (middle - f64::from(*held)).abs() <= 0.5 + ANCHOR_HOLDS)
            .unwrap_or_else(|| middle.round() as i32)
    };
    WorldCoord {
        x: along(point.x, size.0, held.map(|held| held.x)),
        y: along(point.y, size.1, held.map(|held| held.y)),
    }
}

/// Whether a player at `point` is off all the cells of something of `size` anchored on `cell`.
pub fn is_off(point: GridPoint, cell: WorldCoord, size: (i32, i32)) -> bool {
    let off = |at: f64, first: i32, size: i32| {
        at <= f64::from(first) - 0.5 - PLAYER_RADIUS
            || at >= f64::from(first + size) - 0.5 + PLAYER_RADIUS
    };
    off(point.x, cell.x, size.0) || off(point.y, cell.y, size.1)
}

/// The nearest cell beside something of `size` on `cell` that `climb` lets a player at `point` walk out to.
pub fn way_out(
    point: GridPoint,
    cell: WorldCoord,
    size: (i32, i32),
    climb: impl Fn(WorldCoord) -> Option<i32>,
) -> Option<WorldCoord> {
    let at = |x: i32, y: i32| WorldCoord { x, y };
    let across =
        (cell.x..cell.x + size.0).flat_map(|x| [at(x, cell.y + size.1), at(x, cell.y - 1)]);
    let along = (cell.y..cell.y + size.1).flat_map(|y| [at(cell.x + size.0, y), at(cell.x - 1, y)]);
    let cost = |to: WorldCoord, climb: i32| {
        let far = (f64::from(to.x) - point.x).hypot(f64::from(to.y) - point.y);
        far + CLIMB_COSTS * f64::from(climb.abs()) - NEAR_VIEWER * f64::from(to.x + to.y)
    };
    across
        .chain(along)
        .filter_map(|to| climb(to).map(|climb| (cost(to, climb), to)))
        .min_by(|one, other| one.0.total_cmp(&other.0))
        .map(|(_, to)| to)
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
