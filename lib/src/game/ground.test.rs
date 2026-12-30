use super::*;
use iso::grid::WorldCoord;

fn column(surface: TerrainMaterial, elevation: i32) -> TerrainColumn {
    TerrainColumn {
        coord: WorldCoord { x: 3, y: 7 },
        elevation,
        surface,
        walkable: surface != TerrainMaterial::Water,
    }
}

#[test]
fn open_water_answers_with_its_own_level_and_elevation() {
    let cell = water_cell_of(Some(column(TerrainMaterial::Water, 2))).expect("water cell");

    assert_eq!(
        (cell.level, cell.elevation),
        (2.0, 2.0),
        "a reflection mirrors in the surface plane of the column it stands on",
    );
}

#[test]
fn whatever_is_not_water_mirrors_nothing() {
    for surface in [
        TerrainMaterial::Sand,
        TerrainMaterial::Ground,
        TerrainMaterial::Grass,
        TerrainMaterial::Path,
    ] {
        assert_eq!(
            water_cell_of(Some(column(surface, 0))),
            None,
            "{surface:?} is not water"
        );
    }
}

#[test]
fn an_undiscovered_column_mirrors_nothing() {
    assert_eq!(water_cell_of(None), None);
}

fn cell(x: i32, y: i32, surface: TerrainMaterial, elevation: i32) -> TerrainColumn {
    TerrainColumn {
        coord: WorldCoord { x, y },
        elevation,
        surface,
        walkable: surface != TerrainMaterial::Water,
    }
}

#[test]
fn the_water_field_keeps_only_the_water_of_every_chunk() {
    let first = vec![
        cell(1, 2, TerrainMaterial::Water, -1),
        cell(1, 3, TerrainMaterial::Grass, 1),
        cell(1, 4, TerrainMaterial::Water, -2),
    ];
    let second = vec![cell(40, 2, TerrainMaterial::Water, -3)];

    let field = WaterField::from_chunks([first.as_slice(), second.as_slice()].into_iter(), []);

    assert_eq!(
        field.at(1, 2).map(|water| (water.level, water.elevation)),
        Some((-1.0, -1.0))
    );
    assert_eq!(field.at(1, 3), None, "dry ground mirrors nothing");
    assert_eq!(
        field.at(40, 2).map(|water| (water.level, water.elevation)),
        Some((-3.0, -3.0)),
        "the field spans every chunk it was built from"
    );
    assert_eq!(field.at(1, 4).map(|water| water.level), Some(-2.0));
}

#[test]
fn a_frame_without_water_holds_an_empty_field() {
    let land = vec![
        cell(1, 2, TerrainMaterial::Grass, 1),
        cell(1, 3, TerrainMaterial::Sand, 0),
    ];

    let field = WaterField::from_chunks([land.as_slice()].into_iter(), []);

    assert!(field.is_empty());
    assert_eq!(field.at(1, 2), None);
}

#[test]
fn the_shore_lies_where_the_water_meets_land() {
    let columns: Vec<_> = (0..6)
        .flat_map(|x| {
            (0..9).map(move |y| match y {
                0 => cell(x, y, TerrainMaterial::Sand, 0),
                _ => cell(x, y, TerrainMaterial::Water, -1),
            })
        })
        .collect();

    let field = WaterField::from_chunks([columns.as_slice()].into_iter(), []);

    let beside = field.at(2, 1).expect("water").shore;
    let far = field.at(2, 8).expect("water").shore;
    assert_eq!(
        beside[0], 0.0,
        "the corner on the waterline is on the shore"
    );
    assert!(beside[3] > 0.0, "and the one across the cell is not");
    assert!(far[3] > beside[3], "the shore recedes into the water");
}

#[test]
fn an_obstacle_in_the_water_is_shore_for_the_water_around_it() {
    let columns: Vec<_> = (0..9)
        .flat_map(|x| (0..9).map(move |y| cell(x, y, TerrainMaterial::Water, -1)))
        .collect();
    let open = WaterField::from_chunks([columns.as_slice()].into_iter(), []);
    let blocked = WaterField::from_chunks([columns.as_slice()].into_iter(), [(4, 4)]);

    let next_to = |field: &WaterField| field.at(5, 4).expect("water").shore;
    assert!(next_to(&blocked).iter().sum::<f32>() < next_to(&open).iter().sum::<f32>());
}

#[test]
fn an_obstacle_on_dry_ground_leaves_the_water_alone() {
    let mut columns = vec![cell(0, 0, TerrainMaterial::Sand, 0)];
    columns.extend((1..=3).map(|y| cell(0, y, TerrainMaterial::Water, -1)));
    let plain = WaterField::from_chunks([columns.as_slice()].into_iter(), []);
    let with = WaterField::from_chunks([columns.as_slice()].into_iter(), [(0, 0), (9, 9)]);

    assert_eq!(plain.at(0, 2), with.at(0, 2));
}

#[test]
fn a_lake_reaching_an_unshown_chunk_keeps_its_open_shore() {
    let size = iso::grid::CHUNK_SIZE;
    let columns: Vec<TerrainColumn> = (0..size)
        .flat_map(|y| (0..size).map(move |x| (x, y)))
        .map(|(x, y)| {
            let surface = if x < 4 {
                TerrainMaterial::Water
            } else {
                TerrainMaterial::Grass
            };
            cell(x, y, surface, 0)
        })
        .collect();
    let field = WaterField::from_chunks(std::iter::once(columns.as_slice()), []);
    let open = field.at(0, 5).expect("water").shore;
    let land = field.at(3, 5).expect("water").shore;
    assert!(
        open.iter().zip(land).any(|(open, land)| *open != land),
        "the west edge borders the unknown, the east edge borders land"
    );
}

#[test]
fn the_water_stamp_holds_until_the_chunks_are_edited() {
    use iso::grid::ChunkCoord;
    let mut manager = iso::world::ChunkManager::new(
        iso::terrain::TerrainGenerator::new(iso::terrain::TerrainConfig {
            seed: 1,
            min_elevation: -2,
            max_elevation: 2,
            height_scale: 48.0,
            detail_scale: 16.0,
            ground_threshold: 0.5,
        })
        .expect("valid config"),
        iso::entities::EntityCatalog {
            schema_version: iso::entities::validation::CATALOG_SCHEMA_VERSION,
            entities: Vec::new(),
        },
    );
    let shown = [ChunkCoord { cx: 0, cy: 0 }];
    manager.set_focus(shown.to_vec());
    manager.tick();
    manager.settle();
    let before = WaterStamp::of(&manager, &shown);
    assert_eq!(before, WaterStamp::of(&manager, &shown));
    manager
        .edit_column(WorldCoord { x: 2, y: 2 }, 0, TerrainMaterial::Grass)
        .expect("a discovered column");
    assert_ne!(before, WaterStamp::of(&manager, &shown));
}

#[test]
fn the_village_map_answers_as_the_settlements_do() {
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../data/entities.json")).expect("entities");
    let biomes = iso::biomes::parse_biomes(include_str!("../../data/biomes.json"), &entities)
        .expect("biomes");
    let wfc = iso::entities::wfc::parse_wfc(
        include_str!("../../data/wfc.json"),
        &entities,
        Some(&biomes),
    )
    .expect("wfc");
    let catalog = iso::settlements::parse_settlements(
        include_str!("../../data/settlements.json"),
        &entities,
        &wfc,
    )
    .expect("settlements");
    let settlements = iso::settlements::WorldSettlements::new(7919, &catalog);
    let centre = iso::entities::spawn_centre(Some(&settlements));
    let map = VillageMap::new(Some(&settlements));
    let mut inside = 0;
    for x in (centre.x - 60..centre.x + 60).step_by(5) {
        for y in (centre.y - 60..centre.y + 60).step_by(5) {
            let held = map.holds(x, y);
            assert_eq!(
                held,
                settlements.settlement_at(x, y).is_some(),
                "({x}, {y})"
            );
            inside += usize::from(held);
        }
    }
    assert!(inside > 0, "the spawn stands by a village");
    assert!(!VillageMap::new(None).holds(centre.x, centre.y));
}
