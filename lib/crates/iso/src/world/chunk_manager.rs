use iso_engine_core::world::{ChunkManager as EngineManager, StreamConfig};

use super::content::ArmadaWorld;
use super::{ChunkRadii, EditError, PlacementBudget, SavedChunk, WorldSave};
use crate::biomes::field::WorldBiomes;
use crate::entities::wfc::WfcCatalog;
use crate::entities::{Entity, EntityCatalog};
use crate::grid::{ChunkCoord, WorldCoord};
use crate::settlements::WorldSettlements;
use crate::terrain::{TerrainColumn, TerrainGenerator, TerrainMaterial, terrain_generator};

/// Armada's world in memory: the engine streams it, and [`ArmadaWorld`] says what it is made of.
pub struct ChunkManager {
    world: EngineManager<ArmadaWorld>,
    /// Whether placement runs on the frame's thread, which must never wait for it.
    budgeted: bool,
}

impl ChunkManager {
    pub fn new(generator: TerrainGenerator, catalog: EntityCatalog) -> Self {
        Self::with_radii(generator, catalog, ChunkRadii::DEFAULT)
    }

    /// Same as [`Self::new`] with streaming radii of the client's choosing.
    pub fn with_radii(
        generator: TerrainGenerator,
        catalog: EntityCatalog,
        radii: ChunkRadii,
    ) -> Self {
        let config = StreamConfig {
            radii,
            ..StreamConfig::DEFAULT
        };
        Self {
            world: EngineManager::with_config(ArmadaWorld::new(generator, catalog), config),
            budgeted: false,
        }
    }

    /// How many edits the world has had from outside the stream: it changes whenever a column or an entity is put.
    pub fn revision(&self) -> u64 {
        self.world.revision()
    }

    /// The radii this streamer is using, already normalized.
    pub fn radii(&self) -> ChunkRadii {
        self.world.radii()
    }

    /// Hands the manager the world's biomes.
    pub fn set_biomes(&mut self, biomes: WorldBiomes) {
        self.world.content_mut().growth.biomes = Some(biomes);
    }

    /// Hands the manager the world's wfc catalogue.
    pub fn set_wfc(&mut self, wfc: WfcCatalog) {
        self.world.content_mut().growth.wfc = Some(wfc);
    }

    /// Hands the manager the world's settlements.
    pub fn set_settlements(&mut self, settlements: WorldSettlements) {
        self.world.content_mut().growth.settlements = Some(settlements);
    }

    /// The world's settlements, when the content shipped them.
    pub fn settlements(&self) -> Option<&WorldSettlements> {
        self.world.content().growth.settlements.as_ref()
    }

    /// The world's biomes, when the content shipped them: views read them to dress or move what grows there.
    pub fn biomes(&self) -> Option<&WorldBiomes> {
        self.world.content().growth.biomes.as_ref()
    }

    /// The catalog this manager places from: what a maker offers to put down by hand.
    pub fn catalog(&self) -> &EntityCatalog {
        &self.world.content().catalog
    }

    /// Runs placement as steps on this thread, within `budget` of each `tick`, instead of on a thread.
    pub fn set_placement_budget(&mut self, budget: PlacementBudget) {
        self.world.set_placement_budget(Some(budget));
        self.budgeted = true;
    }

    /// Sets the focus chunks (typically around the camera/player).
    pub fn set_focus(&mut self, focus: Vec<ChunkCoord>) {
        self.world.set_focus(&focus);
    }

    /// Sets a single focus without allocating a new vector every rendered frame.
    pub fn set_single_focus(&mut self, focus: ChunkCoord) {
        self.world.set_focus(&[focus]);
    }

    /// Focus chunks in the order they were given.
    pub fn focus(&self) -> &[ChunkCoord] {
        self.world.focus()
    }

    /// Advances one frame: loads, shows and hides chunks respecting per-frame budgets.
    pub fn tick(&mut self) -> Vec<ChunkCoord> {
        self.world.tick()
    }

    /// Waits for every in-flight placement and applies them in the order they started.
    pub fn settle(&mut self) {
        self.world.settle();
    }

    /// Makes sure the entities of a discovered `coord` are placed, waiting, unless placement has a budget.
    pub fn ensure_entities(&mut self, coord: ChunkCoord) {
        if !self.budgeted {
            self.world.settle_chunk(coord);
        }
    }

    /// Terrain columns of a discovered chunk, or `None` when it was never discovered.
    pub fn terrain_chunk(&self, coord: ChunkCoord) -> Option<&[TerrainColumn]> {
        self.world.terrain().chunk(coord)
    }

    /// Terrain column at an absolute world coordinate, or `None` when its chunk was never discovered.
    pub fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        self.world.column_at(WorldCoord { x, y })
    }

    /// Whether a chunk has been discovered.
    pub fn is_discovered(&self, coord: ChunkCoord) -> bool {
        self.world.terrain().is_discovered(coord)
    }

    /// Whether a chunk is part of the stream currently shown by the client.
    pub fn is_visible(&self, coord: ChunkCoord) -> bool {
        self.world.terrain().is_visible(coord)
    }

    /// Visible chunk coordinates in stable order.
    pub fn visible_chunks(&self) -> Vec<ChunkCoord> {
        self.world.terrain().visible_chunks()
    }

    /// Discovered chunk count (visible or not).
    pub fn discovered_count(&self) -> usize {
        self.world.terrain().discovered_count()
    }

    /// Placed entities of a discovered chunk, or `None` while they are not placed.
    pub fn entities_chunk(&self, coord: ChunkCoord) -> Option<&[Entity]> {
        self.world.entities(coord)
    }

    /// Converts a discovered chunk into its saved form, storing terrain and entities.
    pub fn save_chunk(&self, coord: ChunkCoord) -> Option<SavedChunk> {
        self.world.save_chunk(coord)
    }

    /// Converts every discovered chunk into saved form.
    pub fn save_all(&mut self) -> Vec<SavedChunk> {
        self.world.save_all()
    }

    /// Restores chunks from a save, bypassing generation; returns the blueprints the catalog does not define.
    pub fn load_from_save(&mut self, save: &WorldSave) -> Vec<String> {
        self.world.load_from_save(save).unknown_blueprints
    }

    /// Discovered chunks further than the keep radius from every focus, farthest first.
    pub fn unload_candidates(&self) -> Vec<ChunkCoord> {
        self.world.unload_candidates()
    }

    /// The one chunk [`Self::unload_candidates`] would hand back first, without building the list.
    pub fn next_unload_candidate(&self) -> Option<ChunkCoord> {
        self.world.next_unload_candidate()
    }

    /// Drops a chunk's terrain and entities from memory, returning its saved form.
    #[must_use = "the returned chunk is the only copy left; store it or its edits are lost"]
    pub fn unload_chunk(&mut self, coord: ChunkCoord) -> Option<SavedChunk> {
        self.world.unload_chunk(coord)
    }

    /// Injects a chunk's terrain, bypassing generation, with no entities on it.
    pub fn load_columns(&mut self, coord: ChunkCoord, columns: Vec<TerrainColumn>) {
        self.world.load_columns(coord, columns);
    }

    /// Edits one discovered column; whether it can be walked follows from its surface.
    pub fn edit_column(
        &mut self,
        coord: WorldCoord,
        elevation: i32,
        surface: TerrainMaterial,
    ) -> Result<(), EditError> {
        self.world.edit_column(coord, elevation, surface)
    }

    /// Puts `entity` on its own chunk, and says whether that chunk was there to take it.
    pub fn put_entity(&mut self, entity: Entity) -> bool {
        self.world.put_entity(entity)
    }

    /// Replaces the entities of a discovered chunk, and says whether that chunk was there.
    pub fn set_entities(&mut self, coord: ChunkCoord, entities: Vec<Entity>) -> bool {
        self.world.set_entities(coord, entities)
    }

    /// Takes away the entity whose footprint covers `(x, y)`, if one does.
    pub fn remove_entity_at(&mut self, x: i32, y: i32) -> Option<Entity> {
        self.world.remove_entity_at(WorldCoord { x, y })
    }
}

impl Default for ChunkManager {
    fn default() -> Self {
        Self::new(
            terrain_generator(Default::default()).expect("default terrain config is valid"),
            EntityCatalog {
                schema_version: crate::entities::validation::CATALOG_SCHEMA_VERSION,
                entities: Vec::new(),
            },
        )
    }
}

#[cfg(test)]
#[path = "chunk_manager.test.rs"]
mod tests;
