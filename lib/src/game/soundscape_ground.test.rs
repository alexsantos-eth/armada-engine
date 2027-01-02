//! Tests for what the beds ask of the ground.

use super::*;
use iso::entities::EntityCatalog;
use iso::grid::ChunkCoord;
use iso::terrain::{TerrainConfig, flat_chunk, terrain_generator};

fn manager_of(surface: TerrainMaterial) -> ChunkManager {
    let generator =
        terrain_generator(TerrainConfig::default()).expect("the default terrain is valid");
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

fn forest_manager() -> ChunkManager {
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../data/entities.json")).unwrap();
    let generator = terrain_generator(TerrainConfig::default()).expect("valid terrain");
    let mut manager = ChunkManager::new(generator, entities);
    let shown: Vec<ChunkCoord> = (-1..=1)
        .flat_map(|cx| (-1..=1).map(move |cy| ChunkCoord { cx, cy }))
        .collect();
    manager.set_focus(shown);
    manager.tick();
    manager.settle();
    manager
}

fn real_items(manager: &ChunkManager) -> ItemCatalog {
    iso::items::parse_items(include_str!("../../data/items.json"), manager.catalog()).unwrap()
}

#[test]
fn trees_are_heard_only_within_hearing() {
    let manager = forest_manager();
    let items = real_items(&manager);
    let mut heard = 0;
    for step in 0..12 {
        let listener = at(f64::from(step) * 5.0 - 10.0, f64::from(step) * 3.0 - 6.0);
        let trees = trees_in_hearing(&manager, &items, listener);
        assert!(
            trees
                .iter()
                .all(|tree| iso::sound::columns_between(*tree, listener)
                    < HearingConfig::DEFAULT.far)
        );
        heard += trees.len();
    }
    assert!(
        heard > 0,
        "the default world has trees within earshot somewhere"
    );
}
