mod chunk_manager;
mod content;
mod placement_task;

use crate::terrain::TerrainMaterial;
use iso_engine_core::world as engine;

pub use chunk_manager::*;
pub use iso_engine_core::world::{
    ChunkRadii, EditError, PlacementBudget, SAVE_FORMAT, SAVE_SCHEMA_VERSION, SaveError,
    SavedEntity, fresh_seed, parse_world_save, saved_seed, seed_systems,
};

/// The saved chunks of the world.
pub type ChunkArchive = engine::ChunkArchive<TerrainMaterial>;

/// A block of a saved column.
pub type SavedBlock = engine::SavedBlock<TerrainMaterial>;

/// A column of a saved chunk.
pub type SavedColumn = engine::SavedColumn<TerrainMaterial>;

/// A chunk as it is saved.
pub type SavedChunk = engine::SavedChunk<TerrainMaterial>;

/// A saved game.
pub type WorldSave = engine::WorldSave<TerrainMaterial>;
