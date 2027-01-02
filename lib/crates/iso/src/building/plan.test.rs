use super::*;
use crate::building::catalog::tests::{content, world_entities};
use crate::terrain::{TerrainColumn, TerrainConfig, terrain_generator};

const CHUNK: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

/// One flat chunk of grass with nothing on it.
fn meadow() -> ChunkManager {
    let generator = terrain_generator(TerrainConfig::default()).unwrap();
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
    assert_eq!(grove.raises.looks(), 2);
    assert_eq!(grove.raises.look(0), grove.raises.look(2));
    assert_ne!(grove.raises.look(0), grove.raises.look(1));
    let (_, road) = catalog.entry("road").unwrap();
    assert_eq!((road.raises.looks(), road.raises.look(0)), (1, None));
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

#[test]
fn the_player_walks_off_towards_the_viewer() {
    let from = crate::projection::GridPoint { x: 10.0, y: 10.0 };
    let at = cell(10, 10);
    let open = PLACING.way_out(from, at, (1, 1), |_| Some(0)).unwrap();
    assert_eq!(
        open.x + open.y,
        19,
        "what is nearer to the viewer has a smaller sum"
    );
    let flat = PLACING.way_out(from, at, (1, 1), |to| Some(i32::from(to.x + to.y < 20)));
    assert_eq!(flat.map(|to| to.x + to.y), Some(21), "rather than climbing");
}

#[test]
fn a_house_fits_where_nothing_stands_and_the_ground_is_known() {
    let catalog = world_entities();
    let find = |id: &str| catalog.entities.iter().find(|one| one.id == id).unwrap();
    let wide = catalog
        .entities
        .iter()
        .find(|one| one.shape.size().0 > 1)
        .unwrap();
    let mut manager = meadow();
    assert_eq!(fits_by_hand(&manager, cell(4, 4), find("smithy")), Some(0));
    let edge = cell(crate::grid::CHUNK_SIZE - 1, 4);
    assert_eq!(fits_by_hand(&manager, edge, wide), None);
    put(&mut manager, "smithy", cell(4, 4));
    assert_eq!(fits_by_hand(&manager, cell(4, 4), find("tree")), None);
    assert_eq!(fits_by_hand(&manager, cell(3, 4), wide), None);
}

#[test]
fn what_stands_on_the_cells_is_in_the_way() {
    let catalog = world_entities();
    let tree = catalog
        .entities
        .iter()
        .find(|one| one.id == "tree")
        .unwrap();
    let mut manager = meadow();
    assert!(in_the_way(&manager, cell(4, 4), tree).is_empty());
    put(&mut manager, "smithy", cell(4, 4));
    assert_eq!(in_the_way(&manager, cell(4, 4), tree).len(), 1);
    assert!(in_the_way(&manager, cell(10, 10), tree).is_empty());
}
