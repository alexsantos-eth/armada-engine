//! Integration test for the wfc catalogue.

fn entities() -> iso::entities::EntityCatalog {
    serde_json::from_str(include_str!("../../../data/entities.json"))
        .expect("the entity catalog is valid JSON")
}

fn grass_columns(side: i32) -> Vec<iso::terrain::TerrainColumn> {
    use iso::grid::WorldCoord;
    use iso::terrain::{TerrainColumn, TerrainMaterial};
    (0..side)
        .flat_map(|x| {
            (0..side).map(move |y| TerrainColumn {
                coord: WorldCoord { x, y },
                elevation: 0,
                surface: TerrainMaterial::Grass,
                walkable: true,
            })
        })
        .collect()
}

#[test]
fn shipped_wfc_content_validates_against_entities_and_biomes() {
    let entities = entities();
    let biomes = iso::biomes::parse_biomes(include_str!("../../../data/biomes.json"), &entities)
        .expect("the shipped biomes content validates");
    let wfc = iso::entities::wfc::parse_wfc(
        include_str!("../../../data/wfc.json"),
        &entities,
        Some(&biomes),
    )
    .expect("the shipped wfc content validates");
    assert_eq!(wfc.schema_version, 2);
    assert_eq!(
        wfc.weights.len(),
        130,
        "every blueprint no biome claims has a weight"
    );
    assert_eq!(wfc.max_per_chunk["mead_hall"], 1.0);
    assert_eq!(wfc.max_per_chunk["stave_temple"], 1.0);
    assert_eq!(wfc.max_per_chunk["watchtower"], 2.0);
    assert_eq!(wfc.max_per_chunk["grove"], 12.0);
    assert_eq!(wfc.max_per_chunk["campfire"], 2.0);
    assert_eq!(wfc.max_per_chunk["wreck"], 1.0);
    assert_eq!(wfc.max_per_chunk["barrow"], 1.0);
    assert_eq!(wfc.max_per_chunk["cart"], 1.0);
    assert_eq!(wfc.max_per_chunk["barrow_entrance"], 1.0);
}

#[test]
fn shipped_wfc_content_grows_deterministically_on_a_grass_chunk() {
    let entities = entities();
    let biomes = iso::biomes::parse_biomes(include_str!("../../../data/biomes.json"), &entities)
        .expect("the shipped biomes content validates");
    let wfc = iso::entities::wfc::parse_wfc(
        include_str!("../../../data/wfc.json"),
        &entities,
        Some(&biomes),
    )
    .expect("the shipped wfc content validates");
    let columns = grass_columns(24);
    let claimed = iso::entities::wfc::claimed_by_biomes(&entities, None);
    let first = iso::entities::wfc::solve_chunk(
        &columns,
        &entities,
        iso::entities::wfc::WfcContent::new(&wfc, iso::terrain::WORLD_SEED),
        &claimed,
        &mut iso::grid::SpatialIndex::new(),
    );
    let second = iso::entities::wfc::solve_chunk(
        &columns,
        &entities,
        iso::entities::wfc::WfcContent::new(&wfc, iso::terrain::WORLD_SEED),
        &claimed,
        &mut iso::grid::SpatialIndex::new(),
    );
    let ids: Vec<_> = first.iter().map(|e| e.id()).collect();
    let ids_again: Vec<_> = second.iter().map(|e| e.id()).collect();
    assert_eq!(ids, ids_again);
    assert!(
        !first.is_empty(),
        "the shipped content must grow something on a grass chunk"
    );
    for entity in &first {
        let blueprint = entities
            .entities
            .iter()
            .find(|candidate| candidate.id == entity.type_())
            .expect("the grown entity exists in the catalog");
        let anchor = columns
            .iter()
            .find(|column| column.coord.x == entity.x() && column.coord.y == entity.y())
            .expect("the anchor is inside the chunk");
        assert!(
            anchor.surface == blueprint.placement.surfaces[0]
                || blueprint
                    .placement
                    .additional_surfaces
                    .contains(&anchor.surface),
            "{} anchors on its admitted surface",
            entity.type_()
        );
    }
}

#[test]
fn tundra_props_stay_in_their_biome_and_medium_rocks_collide() {
    let entities = entities();
    for blueprint in entities
        .entities
        .iter()
        .filter(|blueprint| blueprint.id.starts_with("tundra_"))
    {
        let zero = blueprint.shape.collision.iter().all(|&size| size <= 0.0);
        assert!(
            !(zero && !blueprint.placement.additional_surfaces.is_empty()),
            "{} would be scattered by the decor pass outside the tundra",
            blueprint.id
        );
    }
    for id in ["tundra_rock", "tundra_rock_2", "tundra_drift"] {
        let blueprint = entities.entities.iter().find(|b| b.id == id).unwrap();
        assert!(
            blueprint.shape.collision.iter().any(|&size| size > 0.0),
            "{id}"
        );
    }
}
