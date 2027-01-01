use super::*;
use crate::entities::blueprint::{
    EntityAsset, EntityBlueprint, EntityLengthAxis, EntityPlacement, EntityShape,
};
use crate::entities::validation::CATALOG_SCHEMA_VERSION;
use crate::terrain::TerrainConfig;
use crate::terrain::terrain_generator;
use iso_engine_core::world::PlacementTask as _;

const ORIGIN: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

/// A log of two columns along `y`.
fn log() -> EntityBlueprint {
    EntityBlueprint {
        npc: None,
        id: "log".to_owned(),
        asset: EntityAsset {
            sprite: "/assets/log/block.svg".to_owned(),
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
            length: 2,
            width: 1,
            axis: EntityLengthAxis::Y,
            collision: vec![0.5, 0.5],
        },
        placement: EntityPlacement {
            surfaces: vec![TerrainMaterial::Grass, TerrainMaterial::Grass],
            additional_surfaces: vec![],
            road_access: false,
            excluded_surfaces: vec![],
            by_hand: false,
        },
    }
}

fn world() -> ArmadaWorld {
    let generator = terrain_generator(TerrainConfig::default()).expect("the defaults");
    let catalog = EntityCatalog {
        schema_version: CATALOG_SCHEMA_VERSION,
        entities: vec![log()],
    };
    ArmadaWorld::new(generator, catalog)
}

#[test]
fn an_entity_covers_its_whole_footprint() {
    let entity = Entity::new(3, 4, &log(), 0);
    assert_eq!(entity.cell(), WorldCoord { x: 3, y: 4 });
    assert!(entity.covers(WorldCoord { x: 3, y: 5 }));
    assert!(!entity.covers(WorldCoord { x: 4, y: 4 }));
}

/// An entity's colour variation and metadata have to survive a save, because the restore path reads
/// them back out of the saved state.
#[test]
fn an_entity_survives_a_save() {
    let metadata = serde_json::json!({ "planted": true });
    let entity = Entity::restore(3, 4, &log(), 1, "log@3,4".to_owned(), Some(2), metadata);
    let saved = world().save_entity(&entity);
    assert_eq!(saved.state[COLOR_VARIANT], 2);
    assert_eq!(saved.state["planted"], true);

    let restored = world()
        .restore_entity(&saved)
        .expect("still in the catalog");
    assert_eq!((restored.id(), restored.elevation()), ("log@3,4", 1));
    assert_eq!(restored.color_variant(), Some(2));
    assert_eq!(restored.metadata()["planted"], true);
    assert_eq!(world().save_entity(&restored), saved);
}

#[test]
fn what_the_catalog_no_longer_has_is_not_restored() {
    let mut saved = world().save_entity(&Entity::new(0, 0, &log(), 0));
    saved.blueprint_id = "ghost".to_owned();
    assert!(world().restore_entity(&saved).is_none());
}

#[test]
fn placing_starts_from_the_terrain_of_the_chunk() {
    let world = world();
    let terrain = world.terrain(ChunkGrid::DEFAULT, ORIGIN);
    let mut task = world.place(ORIGIN, terrain.clone());
    let placed = std::iter::repeat_with(|| task.step()).flatten().next();
    let placed = placed.expect("a placement ends");
    assert_eq!(placed.columns, terrain, "without roads nothing is laid");
}
