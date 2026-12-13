//! The crash site where the player's ship lies: the one entity the world puts by the spawn on
//! purpose, instead of rolling for it.

use crate::entities::blueprint::{EntityBlueprint, EntityCatalog};
use crate::entities::entity::{Entity, get_shape_footprint};
use crate::grid::{CellMap, SpatialIndex, WorldCoord};
use crate::settlements::WorldSettlements;
use crate::terrain::{TerrainColumn, TerrainMaterial};

/// The column the player spawns by in a world with no settlement near its origin (the nearest
/// walkable one to it); see [`spawn_centre`].
pub const SPAWN_CENTRE: WorldCoord = WorldCoord { x: -120, y: -72 };
/// The blueprint of the wreck.
pub const CRASHED_SHIP: &str = "crashed_ship";

/// The column the player spawns by in the world of `settlements`: the end of a road of the village
/// nearest the origin, so the ship and the player always land beside a settlement; without one in
/// reach, [`SPAWN_CENTRE`].
pub fn spawn_centre(settlements: Option<&WorldSettlements>) -> WorldCoord {
    settlements
        .and_then(WorldSettlements::spawn_gate)
        .unwrap_or(SPAWN_CENTRE)
}

/// Where the ship would lie if the ground allowed: behind the spawn, its nose toward it.
fn ideal_anchor(spawn: WorldCoord) -> WorldCoord {
    WorldCoord {
        x: spawn.x - 3,
        y: spawn.y - 1,
    }
}
/// How far from the ideal anchor the wreck may settle, in columns, when the ground is not flat.
const SEARCH: i32 = 6;

/// Anchors to try, nearest to the ideal one first (ties by x, then y).
fn candidates(ideal: WorldCoord) -> Vec<WorldCoord> {
    let mut spots: Vec<WorldCoord> = (-SEARCH..=SEARCH)
        .flat_map(|dx| (-SEARCH..=SEARCH).map(move |dy| (dx, dy)))
        .map(|(dx, dy)| WorldCoord {
            x: ideal.x + dx,
            y: ideal.y + dy,
        })
        .collect();
    let distance = |spot: &WorldCoord| (spot.x - ideal.x).pow(2) + (spot.y - ideal.y).pow(2);
    spots.sort_by_key(|spot| (distance(spot), spot.x, spot.y));
    spots
}

/// The elevation of the footprint at `anchor` if every column of it is dry, open ground of one
/// level and free: a ship may lie on grass, sand or bare earth, wherever the spawn happens to be.
fn level_ground(
    anchor: WorldCoord,
    blueprint: &EntityBlueprint,
    columns: &CellMap<TerrainColumn>,
    placed: &SpatialIndex<Entity>,
) -> Option<(i32, Vec<WorldCoord>)> {
    let footprint = get_shape_footprint(anchor, &blueprint.shape);
    let mut elevation = None;
    for cell in &footprint {
        let column = columns.get(*cell).ok().flatten()?;
        let open = matches!(
            column.surface,
            TerrainMaterial::Grass | TerrainMaterial::Sand | TerrainMaterial::Ground
        );
        if !open || placed.is_occupied(*cell) || elevation.is_some_and(|e| e != column.elevation) {
            return None;
        }
        elevation = Some(column.elevation);
    }
    Some((elevation?, footprint))
}

/// Lays the wreck in `columns` if they hold the ideal anchor behind `spawn`, on the first level, dry ground that
/// fits its footprint without covering the spawn column. Only the chunk that holds the ideal
/// anchor decides, so a wreck is never laid twice.
pub fn raise_crashed_ship(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    placed: &mut SpatialIndex<Entity>,
    spawn: WorldCoord,
) -> Option<Entity> {
    let ideal = ideal_anchor(spawn);
    let blueprint = catalog
        .entities
        .iter()
        .find(|blueprint| blueprint.id == CRASHED_SHIP)?;
    let mut columns_map = CellMap::new();
    for column in columns {
        let _ = columns_map.insert(column.coord, *column);
    }
    if !matches!(columns_map.get(ideal), Ok(Some(_))) {
        return None;
    }
    for spot in candidates(ideal) {
        let Some((elevation, footprint)) = level_ground(spot, blueprint, &columns_map, placed)
        else {
            continue;
        };
        if footprint.contains(&spawn) {
            continue;
        }
        let entity = Entity::new(spot.x, spot.y, blueprint, elevation);
        if placed.insert(entity.clone(), &footprint).is_ok() {
            return Some(entity);
        }
    }
    None
}

#[cfg(test)]
#[path = "crash_site.test.rs"]
mod tests;
