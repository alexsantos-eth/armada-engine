use std::collections::HashSet;

use crate::entities::blueprint::{EntityBlueprint, EntityCatalog};
use crate::entities::entity::{Entity, get_shape_footprint};
use crate::grid::SpatialIndex;
use crate::settlements::WorldSettlements;
use crate::terrain::{TerrainColumn, TerrainMaterial};
use iso_engine_core::footprint::Footprint;
use iso_engine_core::wfc::{Blueprint, Grown, WfcConfig, WfcInput};

pub use iso_engine_core::wfc::{WfcError, WfcRules as WfcCatalog, WfcSolve};

impl Blueprint<TerrainMaterial> for EntityBlueprint {
    fn id(&self) -> &str {
        &self.id
    }

    fn footprint(&self) -> Footprint {
        self.shape.footprint()
    }

    fn stands_on(&self, surface: TerrainMaterial, along: i32, across: i32) -> bool {
        let rule = &self.placement;
        let entry = self
            .shape
            .footprint()
            .entry_of(rule.surfaces.len(), along, across);
        let required = rule.surfaces.get(entry).or(rule.surfaces.first());
        let on_anchor = (along, across) == (0, 0) && rule.additional_surfaces.contains(&surface);
        rule.allows_on(surface) && (required == Some(&surface) || on_anchor)
    }

    fn grows(&self) -> bool {
        self.npc.is_none()
    }
}

/// Reads `data/wfc.json` and checks it against the entities; what no biome grows must have a weight.
pub fn parse_wfc(
    json: &str,
    entities: &EntityCatalog,
    biomes: Option<&crate::biomes::catalog::BiomeCatalog>,
) -> Result<WfcCatalog, WfcError> {
    let ids: Vec<&str> = entities
        .entities
        .iter()
        .map(|blueprint| blueprint.id.as_str())
        .collect();
    let Some(biomes) = biomes else {
        return WfcCatalog::parse(json, &ids, &[]);
    };
    let claimed: HashSet<&str> = biomes
        .biomes
        .iter()
        .flat_map(|biome| biome.trees.iter().map(|tree| tree.blueprint.as_str()))
        .collect();
    let required: Vec<&str> = entities
        .entities
        .iter()
        .filter(|blueprint| blueprint.npc.is_none())
        .map(|blueprint| blueprint.id.as_str())
        .filter(|id| !claimed.contains(id))
        .collect();
    WfcCatalog::parse(json, &ids, &required)
}

/// Which blueprints the biomes already claim, in catalog order.
pub fn claimed_by_biomes(
    entities: &EntityCatalog,
    biomes: Option<&crate::biomes::field::WorldBiomes>,
) -> Vec<bool> {
    entities
        .entities
        .iter()
        .map(|blueprint| {
            biomes
                .map(|world| !world.species_of(&blueprint.id).is_empty())
                .unwrap_or(false)
        })
        .collect()
}

/// What the solver reads besides the terrain: the weights, the settlement zones that reshape them per column.
#[derive(Clone, Copy)]
pub struct WfcContent<'a> {
    /// The weight of every blueprint and of nothing growing.
    pub wfc: &'a WfcCatalog,
    /// The settlements whose zones multiply those weights; `None` grows a zoneless world.
    pub settlements: Option<&'a WorldSettlements>,
    /// The seed the solver's rolls draw from.
    pub seed: u64,
}

impl<'a> WfcContent<'a> {
    /// The content of a world without settlements: the catalogue's weights, as written.
    pub fn new(wfc: &'a WfcCatalog, seed: u64) -> Self {
        Self {
            wfc,
            settlements: None,
            seed,
        }
    }

    /// The same content, with the settlement field whose zones reshape the weights.
    pub fn in_settlements(mut self, settlements: Option<&'a WorldSettlements>) -> Self {
        self.settlements = settlements;
        self
    }

    /// What the engine's solver reads to fill `columns` with `catalog`.
    pub fn input<'b>(
        self,
        columns: &'b [TerrainColumn],
        catalog: &'b EntityCatalog,
    ) -> WfcInput<'b, EntityBlueprint, TerrainMaterial>
    where
        'a: 'b,
    {
        WfcInput {
            columns,
            blueprints: &catalog.entities,
            rules: self.wfc,
            seed: self.seed,
            config: WfcConfig::DEFAULT,
        }
    }
}

/// The solve of `columns` around what is `placed`, without the blueprints the biomes have `claimed`.
pub fn begin_wfc(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    content: WfcContent<'_>,
    claimed: &[bool],
    placed: &SpatialIndex<Entity>,
) -> WfcSolve {
    let input = content.input(columns, catalog);
    let solve = WfcSolve::new(input)
        .with_occupied(input, |coord| placed.at(coord).next().is_some())
        .with_excluded(claimed);
    let Some(settlements) = content.settlements else {
        return solve;
    };
    let coords: Vec<_> = columns.iter().map(|column| column.coord).collect();
    let profiles: Vec<_> = settlements
        .zones_over(&coords)
        .into_iter()
        .map(|zone| settlements.profile_of(zone))
        .collect();
    solve.with_multipliers(|cell, blueprint| profiles[cell].multiplier(blueprint))
}

/// Turns what a solve grew into entities standing in `placed`, in the same order.
pub fn raise_grown(
    grown: &[Grown],
    catalog: &EntityCatalog,
    placed: &mut SpatialIndex<Entity>,
) -> Vec<Entity> {
    grown
        .iter()
        .map(|one| {
            let blueprint = &catalog.entities[one.blueprint];
            let entity = Entity::new(one.anchor.x, one.anchor.y, blueprint, one.elevation);
            let footprint = get_shape_footprint(one.anchor, &blueprint.shape);
            let _ = placed.insert(entity.clone(), &footprint);
            entity
        })
        .collect()
}

/// Solves one chunk and returns the entities it grows, in column order.
pub fn solve_chunk(
    columns: &[TerrainColumn],
    catalog: &EntityCatalog,
    content: WfcContent<'_>,
    claimed: &[bool],
    placed: &mut SpatialIndex<Entity>,
) -> Vec<Entity> {
    let input = content.input(columns, catalog);
    let mut solve = begin_wfc(columns, catalog, content, claimed, placed);
    while !solve.advance(input) {}
    raise_grown(&solve.finish(), catalog, placed)
}

#[cfg(test)]
#[path = "wfc.test.rs"]
mod tests;
