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

/// A point of the ground.
const fn point(x: f64, y: f64) -> crate::projection::GridPoint {
    crate::projection::GridPoint { x, y }
}

const SIZES: [(i32, i32); 5] = [(1, 1), (2, 1), (1, 3), (3, 3), (4, 2)];

#[test]
fn what_is_placed_has_the_player_in_its_middle() {
    for size in SIZES {
        for step in 0..30 {
            let from = point(10.0 + f64::from(step) * 0.11, 10.0 - f64::from(step) * 0.07);
            let at = anchor_under(from, size, None);
            let under = crate::player::physics::get_player_column(from);
            assert!(
                (at.x..at.x + size.0).contains(&under.x),
                "{size:?} {from:?}"
            );
            assert!(
                (at.y..at.y + size.1).contains(&under.y),
                "{size:?} {from:?}"
            );
            assert!(!is_off(from, at, size));
        }
    }
}

#[test]
fn it_follows_only_when_the_player_is_well_off_its_cell() {
    let first = cell(10, 10);
    let mut held = first;
    let mut walked = 0.0;
    while held == first {
        walked += 0.01;
        held = anchor_under(point(10.0 + walked, 10.0), (1, 1), Some(held));
    }
    assert_eq!(held, cell(11, 10));
    assert!(walked > 0.5 + ANCHOR_HOLDS - 0.02, "{walked}");
    for back in [10.75, 10.6, 10.45, 10.35, 10.5] {
        held = anchor_under(point(back, 10.0), (1, 1), Some(held));
        assert_eq!(held, cell(11, 10), "{back}");
    }
}

#[test]
fn walking_to_the_way_out_leaves_all_its_cells_free() {
    for size in SIZES {
        let from = point(10.2, 9.9);
        let at = anchor_under(from, size, None);
        let out = way_out(from, at, size, |_| Some(0)).unwrap();
        assert!(is_off(point(f64::from(out.x), f64::from(out.y)), at, size));
    }
}

#[test]
fn the_way_out_is_the_nearest_one_the_player_can_take() {
    let (from, at) = (point(10.0, 10.0), cell(10, 10));
    let open = way_out(from, at, (1, 1), |_| Some(0)).unwrap();
    assert_eq!(
        open.x + open.y,
        21,
        "towards the viewer when all are as near"
    );
    let back = way_out(from, at, (1, 1), |to| (to.x < 10).then_some(0));
    assert_eq!(back, Some(cell(9, 10)));
    let flat = way_out(from, at, (1, 1), |to| Some(i32::from(to.x + to.y > 20)));
    assert_eq!(flat.map(|to| to.x + to.y), Some(19), "rather than climbing");
    assert_eq!(way_out(from, at, (1, 1), |_| None), None);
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
