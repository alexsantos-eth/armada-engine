//! The lots of a settlement: one building raised on every plot the block grid lays out.

use crate::entities::blueprint::EntityCatalog;
use crate::entities::entity::{Entity, get_shape_footprint};
use crate::entities::placement::{PlacementContext, find_placement};
use crate::grid::{CellMap, SpatialIndex, WorldCoord, WorldRect};
use crate::settlements::{Lot, WorldSettlements};
use crate::terrain::{TerrainColumn, derive_seed, noise::lattice_at};

/// Label for the stream that picks the building every lot raises.
const LOT_LABEL: &str = "settlements-lot-building";
/// Step between the lattice rows one lot reads its retries from.
const RETRY_STRIDE: i64 = 7_919;

/// What the lots pass reads besides the terrain.
#[derive(Clone, Copy)]
pub struct LotsContent<'a> {
    /// The settlements whose block grid lays the lots out.
    pub settlements: &'a WorldSettlements,
    /// The seed the picks draw from.
    pub seed: u64,
}

/// The rectangle `columns` cover, or `None` when there are none.
fn area_of(columns: &[TerrainColumn]) -> Option<WorldRect> {
    let first = columns.first()?.coord;
    Some(columns.iter().fold(
        WorldRect {
            min_x: first.x,
            min_y: first.y,
            max_x: first.x,
            max_y: first.y,
        },
        |area, column| WorldRect {
            min_x: area.min_x.min(column.coord.x),
            min_y: area.min_y.min(column.coord.y),
            max_x: area.max_x.max(column.coord.x),
            max_y: area.max_y.max(column.coord.y),
        },
    ))
}

/// The blueprint every shop is: the market stall.
const SHOP: &str = "market_stall";
/// Most shops a block raises, however many of its lots a market zone offers them.
pub const MAX_SHOPS_PER_BLOCK: usize = 2;
/// Label for the stream that dresses the free columns of a plot.
const DRESS_LABEL: &str = "settlements-plot-dressing";
/// Label for the stream that picks which lots of a block may be shops.
const SHOP_LABEL: &str = "settlements-shop-lots";
/// Share of the free columns of a plot that get something.
const DRESS_CHANCE: f64 = 0.85;

/// Every lot of `lot`'s block and zone, whichever chunk the block straddles.
fn lots_of_block(lot: &Lot, settlements: &WorldSettlements) -> Vec<Lot> {
    let reach = 3 * settlements.catalog().layout.block + 2;
    let area = WorldRect {
        min_x: lot.block.x,
        min_y: lot.block.y,
        max_x: lot.block.x + reach,
        max_y: lot.block.y + reach,
    };
    settlements
        .lots_in(area)
        .into_iter()
        .filter(|other| other.block == lot.block && other.zone == lot.zone)
        .collect()
}

/// Whether `lot` is one of the (at most) [`MAX_SHOPS_PER_BLOCK`] lots of its block that may raise a
/// shop: the ones whose anchors hash lowest, so the cap holds the same whichever chunk asks.
fn may_be_shop(lot: &Lot, settlements: &WorldSettlements, stream: u64) -> bool {
    let rank = |other: &Lot| {
        lattice_at(stream, i64::from(other.anchor.x), i64::from(other.anchor.y)).to_bits()
    };
    let mine = rank(lot);
    lots_of_block(lot, settlements)
        .iter()
        .filter(|other| rank(other) < mine)
        .count()
        < MAX_SHOPS_PER_BLOCK
}

/// Dresses the columns of a 2×2 plot its building leaves free: a roll per column, the front one
/// kept low so nothing hides the building behind it.
fn dress_plot(
    lot: &Lot,
    taken: &[WorldCoord],
    catalog: &EntityCatalog,
    columns_map: &CellMap<TerrainColumn>,
    placed: &mut SpatialIndex<Entity>,
    content: LotsContent<'_>,
) -> Vec<Entity> {
    let pool: Vec<(usize, f64)> = catalog
        .entities
        .iter()
        .enumerate()
        .map(|(index, _)| (index, content.settlements.catalog().plot(index)))
        .filter(|(_, weight)| *weight > 0.0)
        .collect();
    let stream = derive_seed(content.seed, DRESS_LABEL);
    let inside = |cell: &WorldCoord| {
        cell.x >= lot.anchor.x
            && cell.x < lot.anchor.x + lot.span
            && cell.y >= lot.anchor.y
            && cell.y < lot.anchor.y + lot.span
    };
    let mut cells: Vec<WorldCoord> = (0..lot.span)
        .flat_map(|dy| {
            (0..lot.span).map(move |dx| WorldCoord {
                x: lot.anchor.x + dx,
                y: lot.anchor.y + dy,
            })
        })
        .filter(|cell| !taken.contains(cell))
        .collect();
    cells.sort_by_key(|cell| (cell.x + cell.y, cell.x));
    let mut dressed = Vec::new();
    for cell in cells {
        let (x, y) = (i64::from(cell.x), i64::from(cell.y));
        if lattice_at(stream, x, y + 3 * RETRY_STRIDE) >= DRESS_CHANCE {
            continue;
        }
        let front = cell == lot.anchor;
        let mut options = pool.clone();
        let mut attempt = 0;
        while !options.is_empty() {
            let total: f64 = options.iter().map(|(_, weight)| weight).sum();
            let mut roll = lattice_at(stream, x, y + attempt * RETRY_STRIDE) * total;
            let mut pick = options.len() - 1;
            for (slot, (_, weight)) in options.iter().enumerate() {
                if roll < *weight {
                    pick = slot;
                    break;
                }
                roll -= weight;
            }
            let (index, _) = options.remove(pick);
            attempt += 1;
            let blueprint = &catalog.entities[index];
            if front && blueprint.shape.height > 1 {
                continue;
            }
            let footprint = get_shape_footprint(cell, &blueprint.shape);
            if !footprint
                .iter()
                .all(|covered| inside(covered) && !taken.contains(covered))
            {
                continue;
            }
            let mut context = PlacementContext::new(columns_map, placed);
            let Some(placement) = find_placement(cell, blueprint, &mut context, 0) else {
                continue;
            };
            let entity = Entity::new(cell.x, cell.y, blueprint, placement.elevation);
            if placed.insert(entity.clone(), &footprint).is_err() {
                continue;
            }
            dressed.push(entity);
            break;
        }
    }
    dressed
}

/// Raises one building on every lot whose anchor lies in `columns`, picked by its zone's lot
/// weights; a pick that does not fit gives way to the next one until none is left. A 2×2 plot puts
/// its building at the back and dresses the columns that remain.
pub fn raise_lots(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    placed: &mut SpatialIndex<Entity>,
    content: LotsContent<'_>,
) -> Vec<Entity> {
    let Some(area) = area_of(columns) else {
        return Vec::new();
    };
    let mut columns_map = CellMap::new();
    for column in columns {
        let _ = columns_map.insert(column.coord, *column);
    }
    let stream = derive_seed(content.seed, LOT_LABEL);
    let shop_stream = derive_seed(content.seed, SHOP_LABEL);
    // A plot belongs to the chunk of its back column, where its building stands: a plot straddling
    // two chunks is raised by the one that holds the building, not lost to both.
    let reaching = WorldRect {
        min_x: area.min_x - 1,
        min_y: area.min_y - 1,
        ..area
    };
    let mut lots = content.settlements.lots_in(reaching);
    lots.retain(|lot| {
        let (x, y) = (lot.anchor.x + lot.span - 1, lot.anchor.y + lot.span - 1);
        (area.min_x..=area.max_x).contains(&x) && (area.min_y..=area.max_y).contains(&y)
    });
    lots.sort_by_key(|lot| (lot.anchor.y, lot.anchor.x));
    let mut raised = Vec::new();
    for lot in lots {
        let profile = content.settlements.profile_of(Some(lot.zone));
        let shop_allowed = may_be_shop(&lot, content.settlements, shop_stream);
        let mut candidates: Vec<(usize, f64)> = catalog
            .entities
            .iter()
            .enumerate()
            .filter(|(index, blueprint)| {
                blueprint.npc.is_none()
                    && profile.lot(*index) > 0.0
                    && (blueprint.id != SHOP || shop_allowed)
            })
            .map(|(index, _)| (index, profile.lot(index)))
            .collect();
        let key = if content.settlements.catalog().zones[lot.zone].uniform {
            lot.block
        } else {
            lot.anchor
        };
        let mut attempt = 0;
        while !candidates.is_empty() {
            let total: f64 = candidates.iter().map(|(_, weight)| weight).sum();
            let mut roll = lattice_at(
                stream,
                i64::from(key.x),
                i64::from(key.y) + attempt * RETRY_STRIDE,
            ) * total;
            let mut pick = candidates.len() - 1;
            for (slot, (_, weight)) in candidates.iter().enumerate() {
                if roll < *weight {
                    pick = slot;
                    break;
                }
                roll -= weight;
            }
            let (index, _) = candidates.remove(pick);
            attempt += 1;
            let blueprint = &catalog.entities[index];
            let (nx, ny) = blueprint.shape.size();
            if nx > lot.span || ny > lot.span {
                continue;
            }
            let anchor = WorldCoord {
                x: lot.anchor.x + lot.span - nx,
                y: lot.anchor.y + lot.span - ny,
            };
            let mut context = PlacementContext::new(&columns_map, placed);
            let Some(placement) = find_placement(anchor, blueprint, &mut context, 0) else {
                continue;
            };
            let entity = Entity::new(anchor.x, anchor.y, blueprint, placement.elevation);
            let footprint = get_shape_footprint(anchor, &blueprint.shape);
            if placed.insert(entity.clone(), &footprint).is_err() {
                continue;
            }
            raised.push(entity);
            if lot.span > 1 {
                raised.extend(dress_plot(
                    &lot,
                    &footprint,
                    catalog,
                    &columns_map,
                    placed,
                    content,
                ));
            }
            break;
        }
    }
    raised
}

#[cfg(test)]
#[path = "lots.test.rs"]
mod tests;
