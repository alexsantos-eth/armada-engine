use iso::entities::{CATALOG_SCHEMA_VERSION, Entity, validate_catalog};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("../../../data/entities.json"))
        .expect("catalog fixture is valid JSON")
}

/// The side of the player's body on the ground.
const BODY: f64 = 2.0 * iso::player::physics::PLAYER_RADIUS;

#[test]
fn a_fence_blocks_along_the_sides_it_joins_and_leaves_no_gap_to_squeeze_through() {
    let catalog: iso::entities::EntityCatalog = serde_json::from_value(fixture()).unwrap();
    for base in ["fence_1", "fence_2"] {
        for joins in 1..16_u8 {
            let id = format!("{base}_{joins}");
            let blueprint = catalog.entities.iter().find(|one| one.id == id).unwrap();
            let squares = Entity::new(0, 0, blueprint, 0).collision_squares(0, 0);
            assert!((0.25..0.5).contains(&squares[0].side), "{id} is no block");
            for (bit, (dx, dy)) in iso::combat::JOINS.into_iter().enumerate() {
                let reaches = squares.iter().any(|one| {
                    let far = one.centre.x * f64::from(dx) + one.centre.y * f64::from(dy);
                    let gap = far - one.side;
                    far + one.side / 2.0 > 0.499 && gap < BODY
                });
                assert_eq!(reaches, joins >> bit & 1 == 1, "{id} towards {dx},{dy}");
            }
        }
    }
}

#[test]
fn entity_catalog_matches_contract_fixture() {
    let root = fixture();
    let catalog: iso::entities::EntityCatalog =
        serde_json::from_value(root).expect("fixture deserializes to the catalog");

    assert_eq!(catalog.schema_version, CATALOG_SCHEMA_VERSION);
    assert!(!catalog.entities.is_empty());

    let mut ids = std::collections::HashSet::new();
    for blueprint in &catalog.entities {
        assert!(
            ids.insert(blueprint.id.clone()),
            "duplicate id: {}",
            blueprint.id
        );
        assert!(!blueprint.id.is_empty(), "empty id");
        assert!(
            blueprint.shape.height >= 1,
            "height >= 1 for {}",
            blueprint.id
        );
        assert!(
            blueprint.shape.length >= 1,
            "length >= 1 for {}",
            blueprint.id
        );
        assert!(
            blueprint.shape.width >= 1,
            "width >= 1 for {}",
            blueprint.id
        );
        assert!(
            if blueprint.shape.whole_collision {
                blueprint.shape.collision.len() == 1
            } else {
                [
                    blueprint.shape.length as usize,
                    blueprint.shape.footprint().cell_count(),
                ]
                .contains(&blueprint.shape.collision.len())
            },
            "collision per footprint cell for {}",
            blueprint.id
        );
        assert!(
            !blueprint.placement.surfaces.is_empty(),
            "surfaces for {}",
            blueprint.id
        );
        assert!(
            [
                blueprint.shape.length as usize,
                blueprint.shape.footprint().cell_count()
            ]
            .contains(&blueprint.placement.surfaces.len()),
            "one surface per footprint cell for {}",
            blueprint.id
        );
        assert!(
            !blueprint.asset.sprite.is_empty(),
            "sprite for {}",
            blueprint.id
        );
    }

    validate_catalog(&catalog).expect("the catalog fixture must validate");
}

#[test]
fn entity_catalog_blueprint_count_matches_the_catalog() {
    let root = fixture();
    let entities = root
        .get("entities")
        .and_then(|v| v.as_array())
        .expect("entities array");
    assert_eq!(entities.len(), 266, "the catalog carries 262 blueprints");
}

#[test]
fn entity_catalog_rejects_unsupported_schema() {
    let mut root = fixture();
    root.as_object_mut()
        .unwrap()
        .insert("schemaVersion".to_owned(), serde_json::Value::from(2));
    let catalog: iso::entities::EntityCatalog =
        serde_json::from_value(root).expect("serde deserializes a different schema version");
    let err = validate_catalog(&catalog).unwrap_err();
    assert!(matches!(
        err,
        iso::entities::CatalogError::UnsupportedSchema {
            found: 2,
            expected: 1
        }
    ));
}

/// Rocks never stand on stairs: a flight has to stay clear to climb.
#[test]
fn no_rock_is_placed_on_stairs() {
    let catalog: iso::entities::EntityCatalog =
        serde_json::from_value(fixture()).expect("fixture deserializes to the catalog");
    for blueprint in catalog.entities.iter().filter(|b| b.id.contains("rock")) {
        let placement = &blueprint.placement;
        assert!(
            !placement
                .surfaces
                .iter()
                .chain(&placement.additional_surfaces)
                .any(|surface| *surface == iso::terrain::TerrainMaterial::Stairs),
            "{} may be placed on stairs",
            blueprint.id
        );
    }
}

fn shipped_catalog() -> iso::entities::EntityCatalog {
    serde_json::from_value(fixture()).expect("the fixture deserializes to the catalog")
}

#[test]
fn only_the_rocks_without_collision_may_stand_on_a_road() {
    use iso::terrain::TerrainMaterial;
    for blueprint in shipped_catalog().entities {
        if !blueprint.id.starts_with("rock_") {
            continue;
        }
        let solid = blueprint.shape.collision.iter().any(|&size| size > 0.0);
        let on_road = blueprint
            .placement
            .additional_surfaces
            .contains(&TerrainMaterial::Path);
        assert!(!(solid && on_road), "{} blocks the road", blueprint.id);
    }
}

#[test]
fn the_pale_sand_rocks_stand_on_sand_and_nowhere_else() {
    use iso::terrain::TerrainMaterial;
    let catalog = shipped_catalog();
    let sand: Vec<_> = catalog
        .entities
        .iter()
        .filter(|blueprint| blueprint.id.starts_with("rock_sand"))
        .collect();
    assert_eq!(sand.len(), 3);
    for blueprint in sand {
        assert_eq!(blueprint.placement.surfaces, [TerrainMaterial::Sand]);
        assert!(blueprint.placement.additional_surfaces.is_empty());
    }
}
