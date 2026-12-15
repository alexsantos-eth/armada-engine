//! Tests for what the beds ask of the ground.

use super::*;
use iso::entities::EntityCatalog;
use iso::grid::ChunkCoord;
use iso::terrain::{TerrainConfig, TerrainGenerator, flat_chunk};

fn manager_of(surface: TerrainMaterial) -> ChunkManager {
    let generator =
        TerrainGenerator::new(TerrainConfig::default()).expect("the default terrain is valid");
    let catalog = EntityCatalog {
        schema_version: 1,
        entities: Vec::new(),
    };
    let mut manager = ChunkManager::new(generator, catalog);
    let origin = ChunkCoord { cx: 0, cy: 0 };
    manager.load_columns(origin, flat_chunk(origin, 0, surface));
    manager
}

fn at(x: f64, y: f64) -> GridPoint {
    GridPoint { x, y }
}

#[test]
fn dry_land_has_no_water_near() {
    assert_eq!(
        nearest_water(&manager_of(TerrainMaterial::Grass), at(16.5, 16.5)),
        None
    );
}

#[test]
fn standing_on_water_the_nearest_is_close() {
    let near = nearest_water(&manager_of(TerrainMaterial::Water), at(16.5, 16.5))
        .expect("water all around");
    assert!(
        near < 2.0,
        "the nearest sampled column is within a step: {near}"
    );
}

#[test]
fn crickets_sing_on_grass_but_not_on_sand_or_unloaded_ground() {
    assert!(on_cricket_ground(
        &manager_of(TerrainMaterial::Grass),
        at(16.5, 16.5)
    ));
    assert!(!on_cricket_ground(
        &manager_of(TerrainMaterial::Sand),
        at(16.5, 16.5)
    ));
    assert!(!on_cricket_ground(
        &manager_of(TerrainMaterial::Grass),
        at(500.5, 500.5)
    ));
}
