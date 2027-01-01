use iso_engine_core::terrain::{self as engine, InvalidTerrainConfig, TerrainConfig};

use super::material::{LAND, TerrainMaterial};

/// The seed of the world the game starts.
pub const WORLD_SEED: u64 = engine::DEFAULT_SEED;

/// The generator of the land.
pub type TerrainGenerator = engine::TerrainGenerator<TerrainMaterial>;

/// A generator for a valid `config`, laying the materials of the game.
pub fn terrain_generator(config: TerrainConfig) -> Result<TerrainGenerator, InvalidTerrainConfig> {
    TerrainGenerator::with_surfaces(config, LAND)
}

#[cfg(test)]
#[path = "generator.test.rs"]
mod tests;
