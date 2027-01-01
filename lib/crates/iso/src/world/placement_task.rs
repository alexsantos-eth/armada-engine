use std::sync::Arc;

use iso_engine_core::world::{PlacedChunk, PlacementTask as StepTask};

use super::content::Growth;
use crate::biomes::field::WorldBiomes;
use crate::entities::decor::place_decor;
use crate::entities::eviction::evict_unsupported;
use crate::entities::{
    Entity, EntityCatalog, PlacementContent, PlacementPass, PlacementResult, PlacementRules,
    get_entity_footprint_for,
};
use crate::grid::WorldCoord;
use crate::paths::{PATH_STEPS, RoadConnector, connect_roads_with, pave_with};
use crate::settlements::WorldSettlements;
use crate::terrain::{ROADS, TerrainColumn, TerrainMaterial, WORLD_SEED};

/// Grows grass on the bare ground of every column `blocks` marks.
fn turf(columns: &mut [TerrainColumn], blocks: &[bool]) -> usize {
    let mut turfed = 0;
    for (column, &block) in columns.iter_mut().zip(blocks) {
        if block && column.surface == TerrainMaterial::Ground {
            column.surface = TerrainMaterial::Grass;
            turfed += 1;
        }
    }
    turfed
}

/// Freezes the grass of the snowy biomes that lies in one of their lakes, outside the settlements.
fn freeze(columns: &mut [TerrainColumn], biomes: &WorldBiomes, settled: &[bool]) {
    for (column, &built) in columns.iter_mut().zip(settled) {
        if !built
            && column.surface == TerrainMaterial::Grass
            && biomes.frozen(column.coord.x, column.coord.y)
        {
            column.surface = TerrainMaterial::Ice;
        }
    }
}

/// Where a [`PlacementTask`] is.
enum TaskStage {
    /// Nothing done yet: the settlement turf and streets come first.
    Start,
    /// The biome, lot, wfc and greenery passes, a unit at a time.
    Pass(Box<PlacementPass>),
    /// The roads, the eviction of what lost its footing and the decor remain.
    Finish(Box<PlacementResult>),
    /// The chunk has been handed over.
    Done,
}

/// One chunk's placement as steps: every step is a bounded unit of work.
pub(super) struct PlacementTask {
    columns: Vec<TerrainColumn>,
    catalog: Arc<EntityCatalog>,
    growth: Growth,
    stage: TaskStage,
}

impl PlacementTask {
    pub(super) fn new(
        columns: Vec<TerrainColumn>,
        catalog: Arc<EntityCatalog>,
        growth: Growth,
    ) -> Self {
        Self {
            columns,
            catalog,
            growth,
            stage: TaskStage::Start,
        }
    }

    /// Freezes the lakes and lays the turf and the streets of the settlements.
    fn prepare(&mut self) {
        let coords: Vec<_> = self.columns.iter().map(|column| column.coord).collect();
        let settlements = self.growth.settlements.as_ref();
        if let Some(biomes) = self.growth.biomes.as_ref() {
            let settled = match settlements {
                Some(settlements) => settlements
                    .zones_over(&coords)
                    .iter()
                    .map(Option::is_some)
                    .collect(),
                None => vec![false; coords.len()],
            };
            freeze(&mut self.columns, biomes, &settled);
        }
        if let Some(settlements) = settlements {
            let _ = turf(&mut self.columns, &settlements.blocks_over(&coords));
            let streets = streets(&self.columns, settlements, &coords);
            let _ = pave_with(ROADS, &mut self.columns, &streets);
        }
    }

    /// Lays the roads, evicts what lost its footing and scatters the decor.
    fn finish(&mut self, result: PlacementResult) -> PlacedChunk<Entity, TerrainMaterial> {
        let PlacementResult {
            mut entities,
            mut index,
        } = result;
        let _ = connect_roads_into(&mut self.columns, &entities);
        let _ = evict_unsupported(&self.columns, &mut entities, &mut index);
        entities.append(&mut place_decor(&self.columns, &self.catalog, &mut index));
        PlacedChunk {
            columns: std::mem::take(&mut self.columns),
            entities,
        }
    }
}

impl StepTask<Entity, TerrainMaterial> for PlacementTask {
    fn step(&mut self) -> Option<PlacedChunk<Entity, TerrainMaterial>> {
        self.stage = match std::mem::replace(&mut self.stage, TaskStage::Done) {
            TaskStage::Start => {
                self.prepare();
                let content = content_of(&self.growth);
                TaskStage::Pass(Box::new(PlacementPass::new(&self.columns, content)))
            }
            TaskStage::Pass(mut pass) => {
                let rules = PlacementRules::default();
                let content = content_of(&self.growth);
                if pass.advance(&self.columns, &self.catalog, rules, content) {
                    TaskStage::Finish(Box::new(pass.finish()))
                } else {
                    TaskStage::Pass(pass)
                }
            }
            TaskStage::Finish(result) => return Some(self.finish(*result)),
            TaskStage::Done => TaskStage::Done,
        };
        None
    }
}

/// The content the placement passes read.
fn content_of(growth: &Growth) -> PlacementContent<'_> {
    PlacementContent {
        biomes: growth.biomes.as_ref(),
        wfc: growth.wfc.as_ref(),
        settlements: growth.settlements.as_ref(),
        seed: WORLD_SEED,
    }
}

/// The columns a street or a road between settlements runs over, widened where both sides are level.
fn streets(
    columns: &[TerrainColumn],
    settlements: &WorldSettlements,
    coords: &[WorldCoord],
) -> Vec<bool> {
    let roads = settlements.roads_over(coords);
    let streets: Vec<bool> = settlements
        .streets_over(coords)
        .into_iter()
        .zip(roads)
        .zip(columns)
        .map(|((street, road), column)| {
            street || (road && column.surface != TerrainMaterial::Ground)
        })
        .collect();
    let widenings =
        crate::paths::level_widenings(columns, &streets, &settlements.widenings_over(coords));
    streets
        .into_iter()
        .zip(widenings)
        .map(|(street, widening)| street || widening)
        .collect()
}

/// Materializes road blocks for every road-enabled entity in `columns`.
fn connect_roads_into(columns: &mut [TerrainColumn], entities: &[Entity]) -> usize {
    let occupied: Vec<_> = entities
        .iter()
        .flat_map(|entity| {
            get_entity_footprint_for(entity)
                .into_iter()
                .filter(move |&cell| entity.collision_at(cell.x, cell.y) > 0.0)
        })
        .collect();
    let connectors: Vec<_> = entities
        .iter()
        .filter(|entity| entity.road_access())
        .map(|entity| {
            let footprint = get_entity_footprint_for(entity);
            let access = footprint.iter().flat_map(|cell| {
                PATH_STEPS.into_iter().map(move |step| WorldCoord {
                    x: cell.x.saturating_add(step.x),
                    y: cell.y.saturating_add(step.y),
                })
            });
            RoadConnector::new(
                WorldCoord {
                    x: entity.x(),
                    y: entity.y(),
                },
                access,
            )
        })
        .collect();
    connect_roads_with(ROADS, columns, &connectors, &occupied)
}

#[cfg(test)]
#[path = "placement_task.test.rs"]
mod tests;
