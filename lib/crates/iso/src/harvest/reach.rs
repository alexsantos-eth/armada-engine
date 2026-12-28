use crate::entities::{Entity, get_entity_footprint_for};
use crate::grid::WorldCoord;
use crate::items::ItemCatalog;
use crate::player::physics::PLAYER_RADIUS;
use crate::projection::GridPoint;

/// Farthest the player may be from touching an entity for it to be picked at all, in columns.
pub const HARVEST_SIGHT: f64 = 3.5;

/// Columns of gap left between the player's body and the entity's at which it strikes.
pub const HARVEST_CONTACT_SLACK: f64 = 0.08;

/// Gap, in columns, over which the approach slows from a full walk down to a creep.
pub const HARVEST_APPROACH_EASE: f64 = 0.6;

/// Slowest share of a full walk the approach eases down to.
pub const HARVEST_APPROACH_CREEP: f64 = 0.25;

/// Columns around a harvested entity's anchor its baked shadow may fall on.
pub const HARVEST_SHADOW_SPAN: i32 = 8;

/// Most blocks an entity's base may sit above or below the player's feet.
pub const HARVEST_LEVEL_REACH: f64 = 2.0;

/// Where the player's feet are: the column point (column centres are integers) and its height.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feet {
    pub at: GridPoint,
    pub elevation: f64,
}

/// One entity the player can gather.
#[derive(Clone, Debug, PartialEq)]
pub struct HarvestTarget {
    /// Instance id of the entity.
    pub id: String,
    /// Its anchor cell, which takes it away from the world.
    pub anchor: WorldCoord,
    /// Its blueprint, which names its harvest rule.
    pub blueprint: String,
    /// The block its base stands on, where the blows land.
    pub elevation: i32,
    /// Its footprint cell nearest the feet, the one the player walks towards.
    pub nearest: WorldCoord,
    /// Columns left between the player's body and that cell's collision square before they touch.
    pub gap: f64,
    /// Whether the gap is within [`HARVEST_CONTACT_SLACK`], so the player strikes from where it is.
    pub in_reach: bool,
}

/// The nearest harvestable of `entities` within [`HARVEST_SIGHT`] of `feet`; what is built, only touching it.
pub fn pick_harvest_target<'a>(
    feet: Feet,
    entities: impl IntoIterator<Item = &'a Entity>,
    items: &ItemCatalog,
) -> Option<HarvestTarget> {
    let mut best: Option<(f64, &Entity, WorldCoord)> = None;
    for entity in entities {
        let Some(rule) = items.harvest_rule(entity.type_()) else {
            continue;
        };
        if rule.owned && !entity.is_built() {
            continue;
        }
        if (f64::from(entity.elevation()) - feet.elevation).abs() > HARVEST_LEVEL_REACH {
            continue;
        }
        let Some((distance, cell)) = get_entity_footprint_for(entity)
            .into_iter()
            .map(|cell| (gap_to(entity, cell, feet.at), cell))
            .reduce(|a, b| if b.0 < a.0 { b } else { a })
        else {
            continue;
        };
        let sight = if rule.built {
            HARVEST_CONTACT_SLACK
        } else {
            HARVEST_SIGHT
        };
        if distance > sight {
            continue;
        }
        let closer = match best {
            None => true,
            Some((best_distance, best_entity, _)) => {
                distance < best_distance
                    || (distance == best_distance && entity.id() < best_entity.id())
            }
        };
        if closer {
            best = Some((distance, entity, cell));
        }
    }
    best.map(|(distance, entity, nearest)| HarvestTarget {
        id: entity.id().to_owned(),
        anchor: WorldCoord {
            x: entity.x(),
            y: entity.y(),
        },
        blueprint: entity.type_().to_owned(),
        elevation: entity.elevation(),
        nearest,
        gap: distance,
        in_reach: distance <= HARVEST_CONTACT_SLACK,
    })
}

/// Columns left between a player with feet at `at` and the collision square `entity` has on `cell`.
fn gap_to(entity: &Entity, cell: WorldCoord, at: GridPoint) -> f64 {
    let side = if entity.walkable() {
        0.0
    } else {
        entity.collision_at(cell.x, cell.y)
    };
    let centre = entity
        .collision_centre(cell.x, cell.y)
        .unwrap_or(GridPoint {
            x: f64::from(cell.x),
            y: f64::from(cell.y),
        });
    let apart = (centre.x - at.x).abs().max((centre.y - at.y).abs());
    apart - PLAYER_RADIUS - side / 2.0
}

/// The walk that takes a player whose feet are at `feet` straight towards `target`'s nearest cell.
pub fn approach_walk(target: &HarvestTarget, feet: GridPoint) -> GridPoint {
    let x = f64::from(target.nearest.x) - feet.x;
    let y = f64::from(target.nearest.y) - feet.y;
    let length = x.hypot(y);
    if length == 0.0 {
        return GridPoint { x: 0.0, y: 0.0 };
    }
    let pace = (target.gap / HARVEST_APPROACH_EASE).clamp(HARVEST_APPROACH_CREEP, 1.0);
    GridPoint {
        x: x / length * pace,
        y: y / length * pace,
    }
}

/// The columns around a harvested entity at `anchor` its baked shadow may have fallen.
pub fn shadow_area(anchor: WorldCoord) -> crate::grid::WorldRect {
    crate::grid::WorldRect {
        min_x: anchor.x - HARVEST_SHADOW_SPAN,
        min_y: anchor.y - HARVEST_SHADOW_SPAN,
        max_x: anchor.x + HARVEST_SHADOW_SPAN,
        max_y: anchor.y + HARVEST_SHADOW_SPAN,
    }
}

#[cfg(test)]
#[path = "reach.test.rs"]
mod tests;
