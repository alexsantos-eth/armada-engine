use crate::entities::Entity;
use crate::grid::WorldCoord;
use crate::harvest::{HARVEST_CONTACT_SLACK, HarvestTarget};
use crate::inventory::Carried;
use crate::items::{HarvestYield, ItemCatalog, ToolPerk};

/// Farthest, in columns, a neighbour may stand from the felled anchor to fall with it.
pub const AREA_RADIUS: f64 = 2.5;

/// Most neighbours one blow of an area tool fells besides the target.
pub const AREA_MAX_EXTRA: usize = 4;

/// How many times farther the magnet of a tool reaches than the bare one.
pub const MAGNET_FACTOR: f64 = 2.0;

/// The yields of gathering `blueprint`, doubled when a carried tool of its family has the double perk.
pub fn perk_yields(blueprint: &str, carried: &Carried, items: &ItemCatalog) -> Vec<HarvestYield> {
    let Some(rule) = items.harvest_rule(blueprint) else {
        return Vec::new();
    };
    let doubled = rule.tool.is_some_and(|kind| {
        carried
            .toolbelt
            .has_perk(ToolPerk::Double, Some(kind), items)
    });
    let factor = if doubled { 2 } else { 1 };
    rule.yields
        .iter()
        .map(|each| HarvestYield {
            item: each.item.clone(),
            amount: each.amount.saturating_mul(factor),
        })
        .collect()
}

/// The reach multiplier of the drop magnet: [`MAGNET_FACTOR`] with a magnet tool carried, else one.
pub fn magnet_factor(carried: &Carried, items: &ItemCatalog) -> f64 {
    if carried.toolbelt.has_perk(ToolPerk::Magnet, None, items) {
        MAGNET_FACTOR
    } else {
        1.0
    }
}

/// The neighbours of `primary` an area tool fells with it, nearest first, at most [`AREA_MAX_EXTRA`].
pub fn area_targets<'a>(
    primary: &HarvestTarget,
    entities: impl IntoIterator<Item = &'a Entity>,
    carried: &Carried,
    items: &ItemCatalog,
) -> Vec<HarvestTarget> {
    let Some(rule) = items.harvest_rule(&primary.blueprint) else {
        return Vec::new();
    };
    let Some(kind) = rule.tool else {
        return Vec::new();
    };
    if !carried.toolbelt.has_perk(ToolPerk::Area, Some(kind), items) {
        return Vec::new();
    }
    let best = carried.toolbelt.best_tier(kind, items).unwrap_or(0);
    let mut found: Vec<(f64, HarvestTarget)> = entities
        .into_iter()
        .filter(|entity| entity.id() != primary.id)
        .filter(|entity| {
            items
                .harvest_rule(entity.type_())
                .is_some_and(|other| other.tool == Some(kind) && other.tier <= best)
        })
        .filter(|entity| (entity.elevation() - primary.elevation).abs() <= 1)
        .filter_map(|entity| {
            let apart = f64::from(entity.x() - primary.anchor.x)
                .hypot(f64::from(entity.y() - primary.anchor.y));
            (apart <= AREA_RADIUS).then(|| {
                let anchor = WorldCoord {
                    x: entity.x(),
                    y: entity.y(),
                };
                (
                    apart,
                    HarvestTarget {
                        id: entity.id().to_owned(),
                        anchor,
                        blueprint: entity.type_().to_owned(),
                        elevation: entity.elevation(),
                        nearest: anchor,
                        gap: HARVEST_CONTACT_SLACK,
                        in_reach: true,
                    },
                )
            })
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.id.cmp(&b.1.id)));
    found
        .into_iter()
        .take(AREA_MAX_EXTRA)
        .map(|(_, target)| target)
        .collect()
}

#[cfg(test)]
#[path = "perks.test.rs"]
mod tests;
