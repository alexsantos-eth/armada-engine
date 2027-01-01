use std::collections::HashMap;
use std::sync::Arc;

use iso_engine_core::world::{SavedEntity, WorldContent, WorldEntity};

use super::placement_task::PlacementTask;
use crate::biomes::field::WorldBiomes;
use crate::entities::wfc::WfcCatalog;
use crate::entities::{Entity, EntityCatalog, get_entity_footprint_for};
use crate::grid::{ChunkCoord, ChunkGrid, WorldCoord};
use crate::settlements::WorldSettlements;
use crate::terrain::{TerrainColumn, TerrainGenerator, TerrainMaterial};

/// Key of an entity's colour variation in its saved state.
const COLOR_VARIANT: &str = "colorVariant";

/// What Armada's world is made of: its landscape and everything that decides what grows on it.
pub(super) struct ArmadaWorld {
    generator: TerrainGenerator,
    pub(super) catalog: Arc<EntityCatalog>,
    /// Place of each blueprint in the catalog.
    by_id: HashMap<String, usize>,
    pub(super) growth: Growth,
}

/// What decides where each thing grows; without any of it, a chunk falls back to the density roll.
#[derive(Clone, Default)]
pub(super) struct Growth {
    /// The biomes of the world; `None` grows biome-agnostic chunks.
    pub(super) biomes: Option<WorldBiomes>,
    /// The rules for everything that is not a tree.
    pub(super) wfc: Option<WfcCatalog>,
    /// The settlements whose zones reshape what grows where; `None` grows a zoneless world.
    pub(super) settlements: Option<WorldSettlements>,
}

impl ArmadaWorld {
    pub(super) fn new(generator: TerrainGenerator, catalog: EntityCatalog) -> Self {
        let ids = catalog.entities.iter().enumerate();
        Self {
            generator,
            by_id: ids.map(|(at, kind)| (kind.id.clone(), at)).collect(),
            catalog: Arc::new(catalog),
            growth: Growth::default(),
        }
    }
}

impl WorldEntity for Entity {
    fn cell(&self) -> WorldCoord {
        WorldCoord {
            x: self.x(),
            y: self.y(),
        }
    }

    fn covers(&self, cell: WorldCoord) -> bool {
        get_entity_footprint_for(self).contains(&cell)
    }
}

impl WorldContent for ArmadaWorld {
    type Material = TerrainMaterial;
    type Entity = Entity;
    type Task = PlacementTask;

    fn terrain(&self, grid: ChunkGrid, chunk: ChunkCoord) -> Vec<TerrainColumn> {
        self.generator.generate_chunk_with(grid, chunk)
    }

    fn place(&self, _: ChunkCoord, columns: Vec<TerrainColumn>) -> PlacementTask {
        PlacementTask::new(columns, Arc::clone(&self.catalog), self.growth.clone())
    }

    fn save_entity(&self, entity: &Entity) -> SavedEntity {
        SavedEntity {
            instance_id: entity.id().to_owned(),
            blueprint_id: entity.type_().to_owned(),
            x: entity.x(),
            y: entity.y(),
            elevation: entity.elevation(),
            state: saved_state(entity),
        }
    }

    fn restore_entity(&self, saved: &SavedEntity) -> Option<Entity> {
        let blueprint = &self.catalog.entities[*self.by_id.get(&saved.blueprint_id)?];
        let variant = saved.state.get(COLOR_VARIANT);
        Some(Entity::restore(
            saved.x,
            saved.y,
            blueprint,
            saved.elevation,
            saved.instance_id.clone(),
            variant
                .and_then(serde_json::Value::as_u64)
                .map(|variant| variant as u32),
            saved.state.clone(),
        ))
    }
}

/// The per-instance state a save has to carry: everything `Entity::restore` cannot rebuild from the blueprint.
fn saved_state(entity: &Entity) -> serde_json::Value {
    let mut state = match entity.metadata().clone() {
        serde_json::Value::Object(map) => map,
        _ => serde_json::Map::new(),
    };
    if let Some(variant) = entity.color_variant() {
        state.insert(COLOR_VARIANT.to_owned(), variant.into());
    }
    serde_json::Value::Object(state)
}

#[cfg(test)]
#[path = "content.test.rs"]
mod tests;
