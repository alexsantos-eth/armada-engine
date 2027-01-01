use super::*;
use crate::biomes::parse_biomes;
use crate::entities::blueprint::{
    EntityAsset, EntityBlueprint, EntityLengthAxis, EntityPlacement, EntityShape,
};
use crate::entities::validation::CATALOG_SCHEMA_VERSION;

fn grass_columns(chunk: crate::grid::ChunkCoord) -> Vec<TerrainColumn> {
    let min_x = chunk.cx * crate::grid::CHUNK_SIZE;
    let min_y = chunk.cy * crate::grid::CHUNK_SIZE;
    (min_x..min_x + crate::grid::CHUNK_SIZE)
        .flat_map(|x| {
            (min_y..min_y + crate::grid::CHUNK_SIZE).map(move |y| TerrainColumn {
                coord: crate::grid::WorldCoord { x, y },
                elevation: 0,
                surface: TerrainMaterial::Grass,
                walkable: true,
            })
        })
        .collect()
}

fn catalog() -> EntityCatalog {
    let tree_id = "tree".to_owned();
    let house_id = "house".to_owned();
    EntityCatalog {
        schema_version: CATALOG_SCHEMA_VERSION,
        entities: vec![
            EntityBlueprint {
                npc: None,
                id: tree_id,
                asset: EntityAsset {
                    sprite: "/assets/tree/block.svg".to_owned(),
                    reflection: None,
                    color_replacements: None,
                    sway: None,
                    contact_shadow: None,
                    draw_under_player: false,
                    fire: false,
                    effect: None,
                    light: None,
                },
                shape: EntityShape {
                    whole_collision: false,
                    arms: Vec::new(),
                    height: 2,
                    length: 1,
                    width: 1,
                    axis: EntityLengthAxis::X,
                    collision: vec![0.15],
                },
                placement: EntityPlacement {
                    surfaces: vec![TerrainMaterial::Grass],
                    additional_surfaces: vec![],
                    road_access: false,
                    excluded_surfaces: vec![],
                    by_hand: false,
                },
            },
            EntityBlueprint {
                npc: None,
                id: house_id,
                asset: EntityAsset {
                    sprite: "/assets/house/block.svg".to_owned(),
                    reflection: None,
                    color_replacements: None,
                    sway: None,
                    contact_shadow: None,
                    draw_under_player: false,
                    fire: false,
                    effect: None,
                    light: None,
                },
                shape: EntityShape {
                    whole_collision: false,
                    arms: Vec::new(),
                    height: 1,
                    length: 1,
                    width: 1,
                    axis: EntityLengthAxis::X,
                    collision: vec![0.8],
                },
                placement: EntityPlacement {
                    surfaces: vec![TerrainMaterial::Grass],
                    additional_surfaces: vec![],
                    road_access: true,
                    excluded_surfaces: vec![],
                    by_hand: false,
                },
            },
        ],
    }
}

fn biomes(seed: u64, catalog: &EntityCatalog) -> WorldBiomes {
    let biomes = parse_biomes(
        r#"{
            "schemaVersion": 1,
            "biomes": [
                { "id": "meadow", "share": 1.0, "treeCoverage": 1.0,
                  "trees": [ { "blueprint": "tree", "weight": 1.0 },
                             { "blueprint": "house", "weight": 1.0 } ],
                  "grassTints": ["ffffff"], "groundTints": ["ffffff"] }
            ]
        }"#,
        catalog,
    )
    .expect("valid biomes");
    WorldBiomes::new(seed, &biomes)
}

fn growth() -> Growth {
    Growth {
        biomes: Some(biomes(1, &catalog())),
        wfc: None,
        settlements: None,
    }
}

/// Runs a placement from start to finish, and says in how many steps.
fn place(
    columns: Vec<TerrainColumn>,
    growth: Growth,
) -> (PlacedChunk<Entity, TerrainMaterial>, usize) {
    let mut task = PlacementTask::new(columns, Arc::new(catalog()), growth);
    for steps in 1.. {
        if let Some(placed) = task.step() {
            assert!(task.step().is_none(), "a chunk is handed over once");
            return (placed, steps);
        }
    }
    unreachable!("a placement ends")
}

#[test]
fn the_placement_worker_produces_entities_in_the_same_place_twice() {
    let chunk = crate::grid::ChunkCoord { cx: 0, cy: 0 };

    let first = place(grass_columns(chunk), growth()).0;
    let second = place(grass_columns(chunk), growth()).0;

    assert!(!first.entities.is_empty(), "a meadow grows something");
    assert_eq!(first.entities.len(), second.entities.len());
    for (one, other) in first.entities.iter().zip(second.entities.iter()) {
        assert_eq!(
            (one.x(), one.y(), one.type_()),
            (other.x(), other.y(), other.type_())
        );
        assert_eq!(one.elevation(), other.elevation());
    }
    assert_eq!(first.columns.len(), second.columns.len());
    for (one, other) in first.columns.iter().zip(second.columns.iter()) {
        assert_eq!(one.coord, other.coord);
        assert_eq!(one.elevation, other.elevation);
        assert_eq!(one.surface, other.surface);
        assert_eq!(one.walkable, other.walkable);
    }
}

#[test]
fn the_placement_worker_materializes_road_cells_for_road_access_blueprints() {
    let chunk = crate::grid::ChunkCoord { cx: 0, cy: 0 };

    let (outcome, steps) = place(grass_columns(chunk), growth());
    assert!(steps > 3, "the work is cut in steps");
    let roads = outcome
        .columns
        .iter()
        .filter(|column| column.surface == TerrainMaterial::Path)
        .count();

    assert_ne!(
        roads, 0,
        "road access blueprints produce at least one road cell"
    );
    assert!(
        outcome.columns.iter().all(|column| column.walkable),
        "a path cell stays walkable over grass"
    );
    assert!(
        outcome.columns.iter().all(|column| column.elevation == 0),
        "roads materialized in place keep the ground level"
    );
}

fn village(catalog: &EntityCatalog) -> crate::settlements::WorldSettlements {
    let wfc = crate::entities::wfc::parse_wfc(
        r#"{ "schemaVersion": 2, "emptyWeight": 10.0, "weights": { "house": 1.0 } }"#,
        catalog,
        None,
    )
    .expect("fixture wfc validates");
    let json = r#"{
      "schemaVersion": 2, "spacing": 32, "chance": 1.0,
      "layout": { "blocks": { "min": 2, "max": 2 }, "block": 5, "street": 1, "edge": 2,
                  "exit": 3, "trim": 0.0, "frontPark": 0.0, "lots": { "min": 1, "max": 1 } },
      "wilderness": { "default": 1.0 },
      "greens": { "spacing": 6.0, "tight": 2.0, "near": 3.0, "far": 9.0, "front": 2,
                  "patio": { "chance": 0.0, "min": 0, "max": 0, "reach": 1, "groveChance": 0.0 } },
      "zones": [
        { "id": "center", "role": "center", "lots": { "house": 1.0 } },
        { "id": "homes", "role": "residential", "share": 1.0, "lots": { "house": 1.0 } },
        { "id": "park", "role": "park", "share": 0.0 },
        { "id": "edge", "role": "edge" },
        { "id": "street", "role": "street" }
      ]
    }"#;
    crate::settlements::WorldSettlements::new(
        5,
        &crate::settlements::parse_settlements(json, catalog, &wfc)
            .expect("fixture settlements validate"),
    )
}

#[test]
fn a_settlement_chunk_paves_its_streets_and_raises_a_house_on_every_lot() {
    let chunk = crate::grid::ChunkCoord { cx: 0, cy: 0 };
    let catalog = catalog();
    let settlements = village(&catalog);
    let columns = grass_columns(chunk);
    let coords: Vec<_> = columns.iter().map(|column| column.coord).collect();
    let streets = settlements.streets_over(&coords);
    let content = Growth {
        biomes: None,
        wfc: None,
        settlements: Some(settlements.clone()),
    };
    let outcome = place(columns, content).0;

    assert!(streets.iter().any(|&street| street));
    for (column, &street) in outcome.columns.iter().zip(&streets) {
        if street {
            assert_eq!(column.surface, TerrainMaterial::Path, "{:?}", column.coord);
        }
    }
    let area = crate::grid::WorldRect {
        min_x: 0,
        min_y: 0,
        max_x: 31,
        max_y: 31,
    };
    let lots: Vec<_> = settlements
        .lots_in(area)
        .into_iter()
        .filter(|lot| lot.anchor.x < 31 && lot.anchor.y < 31)
        .collect();
    assert!(!lots.is_empty());
    for lot in lots {
        assert!(
            outcome
                .entities
                .iter()
                .any(|entity| entity.type_() == "house"
                    && (entity.x(), entity.y()) == (lot.anchor.x + 1, lot.anchor.y + 1)),
            "{lot:?}"
        );
    }
}

#[test]
fn turfing_grows_grass_on_the_bare_ground_of_marked_columns_only() {
    let mut columns: Vec<_> = (0..4)
        .map(|x| TerrainColumn {
            coord: crate::grid::WorldCoord { x, y: 0 },
            elevation: 0,
            surface: TerrainMaterial::Ground,
            walkable: true,
        })
        .collect();
    columns[2].surface = TerrainMaterial::Sand;

    let turfed = turf(&mut columns, &[true, false, true, true]);

    assert_eq!(turfed, 2);
    assert_eq!(columns[0].surface, TerrainMaterial::Grass);
    assert_eq!(columns[1].surface, TerrainMaterial::Ground);
    assert_eq!(columns[2].surface, TerrainMaterial::Sand);
    assert_eq!(columns[3].surface, TerrainMaterial::Grass);
}

#[test]
fn a_settlement_chunk_on_bare_ground_still_raises_a_house_on_every_lot() {
    let chunk = crate::grid::ChunkCoord { cx: 0, cy: 0 };
    let catalog = catalog();
    let settlements = village(&catalog);
    let columns: Vec<_> = grass_columns(chunk)
        .into_iter()
        .map(|column| TerrainColumn {
            surface: TerrainMaterial::Ground,
            ..column
        })
        .collect();
    let content = Growth {
        biomes: None,
        wfc: None,
        settlements: Some(settlements.clone()),
    };
    let outcome = place(columns, content).0;
    let area = crate::grid::WorldRect {
        min_x: 0,
        min_y: 0,
        max_x: 31,
        max_y: 31,
    };
    let lots: Vec<_> = settlements
        .lots_in(area)
        .into_iter()
        .filter(|lot| lot.anchor.x < 31 && lot.anchor.y < 31)
        .collect();
    assert!(!lots.is_empty());
    for lot in lots {
        assert!(
            outcome
                .entities
                .iter()
                .any(|entity| (entity.x(), entity.y()) == (lot.anchor.x + 1, lot.anchor.y + 1)),
            "{lot:?}"
        );
    }
}

/// A blueprint of the catalog, blocking `collision` of its cell.
fn blocking(id: &str, collision: f64) -> EntityBlueprint {
    let found = catalog().entities.into_iter().find(|kind| kind.id == id);
    let mut blueprint = found.expect("in the catalog");
    blueprint.shape.collision = vec![collision];
    blueprint
}

fn surface_at(columns: &[TerrainColumn], x: i32, y: i32) -> TerrainMaterial {
    let coord = WorldCoord { x, y };
    let column = columns.iter().find(|column| column.coord == coord);
    column.expect("in the chunk").surface
}

#[test]
fn houses_are_joined_by_a_road_that_leaves_their_own_ground_alone() {
    let mut columns = grass_columns(crate::grid::ChunkCoord { cx: 0, cy: 0 });
    let house = blocking("house", 1.0);
    let houses = [Entity::new(4, 4, &house, 0), Entity::new(12, 4, &house, 0)];

    assert_eq!(connect_roads_into(&mut columns, &houses), 2);
    assert_eq!(surface_at(&columns, 4, 4), TerrainMaterial::Grass);
    assert_eq!(surface_at(&columns, 12, 4), TerrainMaterial::Grass);
    let paved = |column: &TerrainColumn| column.surface == TerrainMaterial::Path;
    assert!(columns.iter().any(paved));
}

#[test]
fn a_road_runs_under_what_does_not_block() {
    let mut columns = grass_columns(crate::grid::ChunkCoord { cx: 0, cy: 0 });
    for column in columns.iter_mut().filter(|column| column.coord.y != 8) {
        *column = TerrainColumn::new(column.coord, -1, TerrainMaterial::Water);
    }
    let house = blocking("house", 1.0);
    let entities = [
        Entity::new(2, 7, &house, 0),
        Entity::new(13, 7, &house, 0),
        Entity::new(8, 8, &blocking("tree", 0.0), 0),
    ];

    assert_eq!(connect_roads_into(&mut columns, &entities), 2);
    assert_eq!(surface_at(&columns, 8, 8), TerrainMaterial::Path);
}
