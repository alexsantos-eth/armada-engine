mod generator;
mod material;

pub use generator::{TerrainGenerator, WORLD_SEED, terrain_generator};
pub use iso_engine_core::terrain::*;
pub use material::{LAND, ROADS, TerrainBlock, TerrainColumn, TerrainMaterial};
