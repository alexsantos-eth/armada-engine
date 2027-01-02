use crate::entities::{Entity, get_entity_footprint_for};
use crate::grid::WorldCoord;
use crate::harvest::{HARVEST_CONTACT_SLACK, HarvestTarget};
use crate::items::ItemCatalog;
use crate::projection::GridPoint;

/// Most entities one explosion breaks.
pub const BLAST_MAX_FELLED: usize = 5;

/// Most blocks the base of an entity may be over or under an explosion that breaks it.
pub const BLAST_LEVEL_REACH: f64 = 1.5;

/// Columns a second an explosion drives the pieces away from it, in its middle and at its edge.
pub const BLAST_PUSH: (f64, f64) = (3.4, 1.6);

/// Something an explosion breaks and the way it drives its pieces, in columns a second.
#[derive(Clone, Debug, PartialEq)]
pub struct Blasted {
    pub target: HarvestTarget,
    pub push: GridPoint,
}

/// What an explosion at `at` of `radius` columns breaks, nearest first; never what a player built.
pub fn blast_targets<'a>(
    (at, level): (GridPoint, f64),
    radius: f64,
    entities: impl IntoIterator<Item = &'a Entity>,
    items: &ItemCatalog,
) -> Vec<Blasted> {
    let mut found: Vec<(f64, Blasted)> = entities
        .into_iter()
        .filter(|entity| {
            items
                .harvest_rule(entity.type_())
                .is_some_and(|rule| !rule.built)
        })
        .filter(|entity| (f64::from(entity.elevation()) - level).abs() <= BLAST_LEVEL_REACH)
        .filter_map(|entity| {
            let (apart, nearest) = get_entity_footprint_for(entity)
                .into_iter()
                .map(|cell| (from_cell(cell, at), cell))
                .reduce(|a, b| if b.0 < a.0 { b } else { a })?;
            (apart <= radius).then(|| {
                let target = HarvestTarget {
                    id: entity.id().to_owned(),
                    anchor: WorldCoord {
                        x: entity.x(),
                        y: entity.y(),
                    },
                    blueprint: entity.type_().to_owned(),
                    elevation: entity.elevation(),
                    nearest,
                    gap: HARVEST_CONTACT_SLACK,
                    in_reach: true,
                };
                let push = push_from(at, nearest, apart / radius.max(1e-6));
                (apart, Blasted { target, push })
            })
        })
        .collect();
    found.sort_by(|(a, one), (b, other)| {
        a.total_cmp(b)
            .then_with(|| one.target.id.cmp(&other.target.id))
    });
    found.truncate(BLAST_MAX_FELLED);
    found.into_iter().map(|(_, one)| one).collect()
}

/// Columns from the middle of `cell` to `at`.
fn from_cell(cell: WorldCoord, at: GridPoint) -> f64 {
    (f64::from(cell.x) - at.x).hypot(f64::from(cell.y) - at.y)
}

/// The way out of `at` through `cell`, weaker as `share` nears the edge; nothing for what stands right on it.
fn push_from(at: GridPoint, cell: WorldCoord, share: f64) -> GridPoint {
    let (x, y) = (f64::from(cell.x) - at.x, f64::from(cell.y) - at.y);
    let long = x.hypot(y);
    if long < 0.05 {
        return GridPoint { x: 0.0, y: 0.0 };
    }
    let speed = BLAST_PUSH.0 + (BLAST_PUSH.1 - BLAST_PUSH.0) * share.clamp(0.0, 1.0);
    GridPoint {
        x: x / long * speed,
        y: y / long * speed,
    }
}

#[cfg(test)]
#[path = "blast.test.rs"]
mod tests;
