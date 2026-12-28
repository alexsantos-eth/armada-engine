use super::*;
use crate::building::catalog::tests::{content, world_entities};
use crate::terrain::{TerrainColumn, TerrainConfig, TerrainGenerator};

const CHUNK: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

/// One flat chunk of grass with nothing on it.
fn meadow() -> ChunkManager {
    let generator = TerrainGenerator::new(TerrainConfig::default()).unwrap();
    let mut manager = ChunkManager::new(generator, world_entities());
    let side = crate::grid::CHUNK_SIZE;
    let columns = (0..side * side)
        .map(|at| TerrainColumn {
            coord: cell(at / side, at % side),
            elevation: 0,
            surface: TerrainMaterial::Grass,
            walkable: true,
        })
        .collect();
    manager.load_columns(CHUNK, columns);
    manager
}

fn put(manager: &mut ChunkManager, id: &str, at: WorldCoord) {
    let catalog = world_entities();
    let blueprint = catalog.entities.iter().find(|one| one.id == id).unwrap();
    assert!(manager.put_entity(Entity::new(at.x, at.y, blueprint, 0)));
}

#[test]
fn a_look_goes_round_and_a_surface_has_none() {
    let catalog = content();
    let (_, grove) = catalog.entry("mead_hall").unwrap();
    assert_eq!(grove.looks(), 2);
    assert_eq!(grove.look(0), grove.look(2));
    assert_ne!(grove.look(0), grove.look(1));
    let (_, road) = catalog.entry("road").unwrap();
    assert_eq!((road.looks(), road.look(0)), (1, None));
    assert!(catalog.entry("castle").is_none());
}

#[test]
fn houses_wait_for_a_smithy_nearby() {
    let catalog = content();
    let (houses, _) = catalog.entry("hut").unwrap();
    let (plants, _) = catalog.entry("palm").unwrap();
    let mut manager = meadow();
    assert!(has_needs(&manager, plants, cell(1, 1)));
    assert!(!has_needs(&manager, houses, cell(1, 1)));
    put(&mut manager, "smithy", cell(1, 1));
    assert!(has_needs(&manager, houses, cell(1, 1 + NEEDS_REACH)));
    assert!(!has_needs(&manager, houses, cell(1, 2 + NEEDS_REACH)));
}

#[test]
fn a_road_goes_over_bare_dry_ground_only() {
    let mut manager = meadow();
    let road = TerrainMaterial::Path;
    assert!(takes_surface(&manager, cell(3, 3), road));
    assert!(!takes_surface(&manager, cell(3, 3), TerrainMaterial::Grass));
    assert!(!takes_surface(&manager, cell(-3, 3), road));
    put(&mut manager, "tree", cell(3, 3));
    assert!(!takes_surface(&manager, cell(3, 3), road));
    manager
        .edit_column(cell(5, 5), -1, TerrainMaterial::Water)
        .unwrap();
    assert!(!takes_surface(&manager, cell(5, 5), road));
}
