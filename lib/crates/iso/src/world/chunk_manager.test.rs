use super::*;
use crate::entities::blueprint::{
    EntityAsset, EntityBlueprint, EntityLengthAxis, EntityPlacement, EntityShape,
};
use crate::entities::validation::CATALOG_SCHEMA_VERSION;
use crate::terrain::{TerrainConfig, TerrainGenerator, TerrainMaterial};

fn catalog() -> EntityCatalog {
    EntityCatalog {
        schema_version: CATALOG_SCHEMA_VERSION,
        entities: vec![EntityBlueprint {
            npc: None,
            id: "tree".to_owned(),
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
        }],
    }
}

fn generator() -> TerrainGenerator {
    TerrainGenerator::new(TerrainConfig {
        seed: 1,
        min_elevation: -2,
        max_elevation: 2,
        height_scale: 48.0,
        detail_scale: 16.0,
        ground_threshold: 0.5,
        ..TerrainConfig::default()
    })
    .expect("valid config")
}

#[test]
fn discovers_and_shows_chunks_within_load_radius() {
    let mut manager = ChunkManager::new(generator(), catalog());
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    let discovered = manager.tick();
    assert!(!discovered.is_empty());
    assert!(manager.visible_chunks().contains(&discovered[0]));
    assert!(manager.is_visible(discovered[0]));
    assert!(!manager.is_visible(ChunkCoord { cx: 9, cy: 9 }));
}

#[test]
fn respects_load_budget_one_chunk_per_frame() {
    let mut manager = ChunkManager::new(generator(), catalog());
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    let first = manager.tick();
    let second = manager.tick();
    assert_eq!(first.len(), 1);
    assert_eq!(second.len(), 1);
    assert_ne!(first[0], second[0]);
}

#[test]
fn single_focus_reuses_the_existing_stream_target() {
    let mut manager = ChunkManager::new(generator(), catalog());
    let focus = ChunkCoord { cx: -2, cy: 3 };

    manager.set_single_focus(focus);
    manager.set_single_focus(focus);

    assert_eq!(manager.focus(), &[focus]);
}

#[test]
fn hides_chunks_outside_keep_radius() {
    let mut manager = ChunkManager::new(generator(), catalog());
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    manager.tick();
    manager.set_focus(vec![ChunkCoord { cx: 10, cy: 10 }]);
    for _ in 0..10 {
        manager.tick();
        if !manager
            .visible_chunks()
            .contains(&ChunkCoord { cx: 0, cy: 0 })
        {
            break;
        }
    }
    assert!(
        !manager
            .visible_chunks()
            .contains(&ChunkCoord { cx: 0, cy: 0 })
    );
    assert!(manager.discovered_count() > 0);
}

#[test]
fn save_and_restore_round_trip() {
    let mut manager = ChunkManager::new(generator(), catalog());
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    manager.tick();
    manager.tick();

    let saved = manager.save_all();
    assert!(!saved.is_empty());

    let mut archive = crate::world::save::ChunkArchive::new();
    for chunk in saved {
        archive.put(chunk);
    }
    let save = archive.snapshot(serde_json::json!({}), serde_json::json!({}));

    let mut restored = ChunkManager::new(generator(), catalog());
    assert!(restored.load_from_save(&save).is_empty());

    assert_eq!(restored.discovered_count(), manager.discovered_count());
}

/// Streaming reaches past the load radius so the ground is generated before the camera gets there,
/// which is what `CHUNK_PREFETCH_RADIUS` is for.
#[test]
fn loads_ahead_up_to_the_prefetch_radius() {
    let mut manager = ChunkManager::new(generator(), catalog());
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    let wanted = (2 * CHUNK_PREFETCH_RADIUS + 1).pow(2);
    for _ in 0..wanted {
        manager.tick();
    }
    assert_eq!(manager.discovered_count(), wanted as usize);
    let ahead = ChunkCoord {
        cx: CHUNK_PREFETCH_RADIUS,
        cy: 0,
    };
    assert!(manager.is_discovered(ahead));
    assert!(!manager.visible_chunks().contains(&ahead));
}

/// The nearest missing chunk is always generated first, so the ground under the camera never waits
/// behind one loaded ahead of it.
#[test]
fn loads_the_nearest_missing_chunk_first() {
    let mut manager = ChunkManager::new(generator(), catalog());
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    let mut order = Vec::new();
    for _ in 0..(2 * CHUNK_PREFETCH_RADIUS + 1).pow(2) {
        order.extend(manager.tick());
    }
    let distances: Vec<i32> = order.iter().map(|c| c.cx.abs().max(c.cy.abs())).collect();
    assert!(
        distances.windows(2).all(|pair| pair[0] <= pair[1]),
        "chunks were not generated nearest first: {distances:?}"
    );
}

/// Hiding a chunk keeps it in memory; unloading is what bounds a long session.
#[test]
fn unloading_frees_terrain_and_entities_and_returns_the_saved_chunk() {
    let mut manager = ChunkManager::new(generator(), catalog());
    let origin = ChunkCoord { cx: 0, cy: 0 };
    manager.set_focus(vec![origin]);
    manager.tick();
    assert!(manager.is_discovered(origin));

    manager.set_focus(vec![ChunkCoord { cx: 40, cy: 40 }]);
    let candidates = manager.unload_candidates();
    assert!(candidates.contains(&origin));

    let before = manager.discovered_count();
    let saved = manager.unload_chunk(origin).expect("origin was discovered");
    assert_eq!((saved.cx, saved.cy), (origin.cx, origin.cy));
    assert_eq!(manager.discovered_count(), before - 1);
    assert!(!manager.is_discovered(origin));
    assert!(manager.entities_chunk(origin).is_none());
    assert!(manager.terrain_chunk(origin).is_none());
}

#[test]
fn unloading_an_undiscovered_chunk_returns_none() {
    let mut manager = ChunkManager::new(generator(), catalog());
    assert!(manager.unload_chunk(ChunkCoord { cx: 7, cy: 7 }).is_none());
}

/// The client asks for one candidate a frame, so it uses the allocation-free form; it has to agree
/// with the list, including when a focus moves and the distances change.
#[test]
fn the_next_candidate_is_the_first_of_the_list() {
    let mut manager = ChunkManager::new(generator(), catalog());
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    for _ in 0..12 {
        manager.tick();
    }
    for focus in [
        ChunkCoord { cx: 0, cy: 0 },
        ChunkCoord { cx: 5, cy: 0 },
        ChunkCoord { cx: -4, cy: 6 },
        ChunkCoord { cx: 40, cy: 40 },
    ] {
        manager.set_focus(vec![focus]);
        assert_eq!(
            manager.next_unload_candidate(),
            manager.unload_candidates().first().copied(),
            "disagreed with the list at focus {focus:?}"
        );
    }
}

/// A chunk kept near a focus is never offered for unloading, which is the hysteresis that stops a
/// focus crossing a chunk edge from unloading and regenerating the same ground.
#[test]
fn chunks_within_the_keep_radius_are_never_unload_candidates() {
    let mut manager = ChunkManager::new(generator(), catalog());
    let origin = ChunkCoord { cx: 0, cy: 0 };
    manager.set_focus(vec![origin]);
    for _ in 0..9 {
        manager.tick();
    }
    for coord in manager.unload_candidates() {
        assert!(coord.cx.abs().max(coord.cy.abs()) > CHUNK_KEEP_RADIUS);
    }
}

/// Unloading then restoring from the archive must give back the same ground, which is the whole
/// point of persisting a chunk before dropping it.
#[test]
fn an_unloaded_chunk_comes_back_unchanged_from_its_archive() {
    let mut manager = ChunkManager::new(generator(), catalog());
    let origin = ChunkCoord { cx: 0, cy: 0 };
    manager.set_focus(vec![origin]);
    manager.tick();
    let columns_before = manager.terrain_chunk(origin).expect("discovered").to_vec();
    let entities_before = manager.entities_chunk(origin).unwrap_or_default().len();

    manager.set_focus(vec![ChunkCoord { cx: 40, cy: 40 }]);
    let mut archive = crate::world::save::ChunkArchive::new();
    archive.put(manager.unload_chunk(origin).expect("discovered"));
    let save = archive.snapshot(serde_json::json!({}), serde_json::json!({}));

    assert!(manager.load_from_save(&save).is_empty());
    assert_eq!(
        manager.terrain_chunk(origin),
        Some(columns_before.as_slice())
    );
    assert_eq!(
        manager.entities_chunk(origin).unwrap_or_default().len(),
        entities_before
    );
}

/// Saved terrain has to win over generated terrain, or restoring a save over a chunk the generator
/// already touched would silently throw the save away.
#[test]
fn a_save_replaces_terrain_the_generator_already_produced() {
    let mut manager = ChunkManager::new(generator(), catalog());
    let origin = ChunkCoord { cx: 0, cy: 0 };
    manager.set_focus(vec![origin]);
    manager.tick();

    let generated = manager.terrain_chunk(origin).expect("discovered")[0].walkable;
    let mut saved = manager.save_chunk(origin).expect("discovered");
    saved.columns[0].walkable = !generated;
    let mut archive = crate::world::save::ChunkArchive::new();
    archive.put(saved);
    let save = archive.snapshot(serde_json::json!({}), serde_json::json!({}));

    assert!(manager.load_from_save(&save).is_empty());
    assert_eq!(
        manager.terrain_chunk(origin).expect("loaded")[0].walkable,
        !generated,
        "the generated chunk was kept instead of the saved one"
    );
}

/// A save naming a blueprint the catalog no longer defines is reported, not swallowed.
#[test]
fn restoring_reports_blueprints_the_catalog_does_not_define() {
    let mut manager = ChunkManager::new(generator(), catalog());
    let save = crate::world::save::WorldSave {
        format: crate::world::save::SAVE_FORMAT.to_owned(),
        schema_version: crate::world::save::SAVE_SCHEMA_VERSION,
        chunks: vec![crate::world::save::SavedChunk {
            cx: 0,
            cy: 0,
            columns: Vec::new(),
            entities: vec![crate::world::save::SavedEntity {
                instance_id: "ghost@0,0".to_owned(),
                blueprint_id: "ghost".to_owned(),
                x: 0,
                y: 0,
                elevation: 0,
                state: serde_json::json!({}),
            }],
            changes: serde_json::json!({}),
        }],
        player: serde_json::json!({}),
        systems: serde_json::json!({}),
    };
    assert_eq!(manager.load_from_save(&save), vec!["ghost".to_owned()]);
    assert!(
        manager
            .entities_chunk(ChunkCoord { cx: 0, cy: 0 })
            .unwrap()
            .is_empty()
    );
}

/// An entity's colour variation and metadata have to survive a save, because the restore path reads
/// them back out of the saved state.
#[test]
fn entity_state_survives_a_save_round_trip() {
    let mut manager = ChunkManager::new(generator(), catalog());
    let origin = ChunkCoord { cx: 0, cy: 0 };
    manager.world.load_chunk(origin, Vec::new());
    manager.entities.insert(
        origin,
        vec![crate::entities::Entity::restore(
            3,
            4,
            &catalog().entities[0],
            1,
            "tree@3,4".to_owned(),
            Some(2),
            serde_json::json!({ "planted": true }),
        )],
    );

    let saved = manager.save_chunk(origin).expect("discovered");
    assert_eq!(saved.entities[0].state["colorVariant"], 2);
    assert_eq!(saved.entities[0].state["planted"], true);

    let mut archive = crate::world::save::ChunkArchive::new();
    archive.put(saved);
    let save = archive.snapshot(serde_json::json!({}), serde_json::json!({}));
    let mut restored = ChunkManager::new(generator(), catalog());
    assert!(restored.load_from_save(&save).is_empty());

    let entity = &restored.entities_chunk(origin).expect("restored")[0];
    assert_eq!(entity.id(), "tree@3,4");
    assert_eq!(entity.color_variant(), Some(2));
    assert_eq!(entity.metadata()["planted"], true);
}

/// A client that draws a small view can stream less than the shared defaults, and then no chunk is
/// discovered past the radius it asked for.
#[test]
fn streams_only_as_far_as_the_requested_radii() {
    let radii = ChunkRadii {
        load: 1,
        prefetch: 1,
        keep: 2,
    };
    let mut manager = ChunkManager::with_radii(generator(), catalog(), radii);
    assert_eq!(manager.radii(), radii);
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    for _ in 0..(2 * CHUNK_PREFETCH_RADIUS + 1).pow(2) {
        manager.tick();
    }
    assert_eq!(manager.discovered_count(), 9);
    assert!(!manager.is_discovered(ChunkCoord { cx: 2, cy: 0 }));
}

/// Whatever a client asks for, the radii still grow outwards: a keep radius under the prefetch
/// radius would unload a chunk the streamer is still asking for every frame.
#[test]
fn radii_are_clamped_so_they_grow_outwards() {
    assert_eq!(
        ChunkRadii {
            load: 0,
            prefetch: 0,
            keep: 0
        }
        .normalized(),
        ChunkRadii {
            load: 1,
            prefetch: 1,
            keep: 1
        }
    );
    assert_eq!(
        ChunkRadii {
            load: 2,
            prefetch: 1,
            keep: 1
        }
        .normalized(),
        ChunkRadii {
            load: 2,
            prefetch: 2,
            keep: 2
        }
    );
    assert_eq!(
        ChunkRadii::default(),
        ChunkRadii {
            load: CHUNK_LOAD_RADIUS,
            prefetch: CHUNK_PREFETCH_RADIUS,
            keep: CHUNK_KEEP_RADIUS,
        }
    );
}

#[test]
fn biomes_are_available_to_views_once_set() {
    use crate::biomes::parse_biomes;

    let mut manager = ChunkManager::new(generator(), catalog());
    assert!(manager.biomes().is_none());
    let entities = catalog();
    let biomes = parse_biomes(
        r#"{
            "schemaVersion": 1,
            "biomes": [
                { "id": "temperate_forest", "share": 1.0, "treeCoverage": 0.1,
                  "trees": [ { "blueprint": "tree", "weight": 1.0 } ],
                  "windStrength": 2.0,
                  "grassTints": ["ffffff"], "groundTints": ["ffffff"] }
            ]
        }"#,
        &entities,
    )
    .expect("valid biomes");
    manager.set_biomes(WorldBiomes::new(1, &biomes));
    let world = manager.biomes().expect("biomes are set");
    assert_eq!(world.biome(0, 0).wind_strength, 2.0);
}

#[test]
fn settling_pending_jobs_produces_the_same_world_twice() {
    let mut one = ChunkManager::new(generator(), catalog());
    let mut other = ChunkManager::new(generator(), catalog());
    for manager in [&mut one, &mut other] {
        manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
        for _ in 0..6 {
            manager.tick();
        }
        manager.settle();
    }
    let saved = one.save_all();
    assert_eq!(saved, other.save_all());
}

#[cfg(test)]
mod editing {
    use super::*;
    use crate::grid::{ChunkCoord, WorldCoord, to_chunk_coord};
    use crate::terrain::{TerrainMaterial, flat_chunk};
    use crate::world::EditError;

    const CHUNK: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

    fn maker_manager() -> ChunkManager {
        let mut manager = ChunkManager::default();
        manager.load_columns(CHUNK, flat_chunk(CHUNK, 0, TerrainMaterial::Grass));
        manager
    }

    #[test]
    fn loaded_columns_are_discovered_visible_and_empty_of_entities() {
        let manager = maker_manager();
        assert!(manager.is_discovered(CHUNK));
        assert!(manager.is_visible(CHUNK));
        assert_eq!(manager.entities_chunk(CHUNK).map(<[_]>::len), Some(0));
        assert_eq!(
            manager.column_at(3, 4).map(|column| column.elevation),
            Some(0)
        );
    }

    #[test]
    fn editing_a_column_changes_what_the_world_answers() {
        let mut manager = maker_manager();
        assert_eq!(
            manager.edit_column(WorldCoord { x: 2, y: 2 }, 3, TerrainMaterial::Path),
            Ok(())
        );
        let column = manager.column_at(2, 2).expect("the column is loaded");
        assert_eq!(column.elevation, 3);
        assert_eq!(column.surface, TerrainMaterial::Path);
    }

    #[test]
    fn editing_outside_the_loaded_chunk_is_refused() {
        let mut manager = maker_manager();
        let far = WorldCoord { x: 200, y: 200 };
        assert_eq!(
            manager.edit_column(far, 1, TerrainMaterial::Grass),
            Err(EditError::Undiscovered(to_chunk_coord(far)))
        );
    }

    #[test]
    fn an_entity_put_down_by_hand_lands_on_its_chunk_and_can_be_taken_back() {
        let mut manager = maker_manager();
        let blueprint = crate::entities::EntityBlueprint {
            npc: None,
            id: "hut".to_owned(),
            asset: crate::entities::EntityAsset {
                sprite: "/assets/hut.svg".to_owned(),
                reflection: None,
                color_replacements: None,
                sway: None,
                contact_shadow: None,
                draw_under_player: false,
                fire: false,
                effect: None,
                light: None,
            },
            shape: crate::entities::EntityShape {
                whole_collision: false,
                arms: Vec::new(),
                height: 1,
                length: 2,
                width: 1,
                axis: crate::entities::EntityLengthAxis::X,
                collision: vec![0.5, 0.5],
            },
            placement: crate::entities::EntityPlacement {
                surfaces: vec![TerrainMaterial::Grass, TerrainMaterial::Grass],
                additional_surfaces: vec![],
                road_access: false,
                excluded_surfaces: vec![],
                by_hand: false,
            },
        };
        let entity = crate::entities::Entity::new(5, 6, &blueprint, 0);
        assert!(manager.put_entity(entity));
        assert_eq!(manager.entities_chunk(CHUNK).map(<[_]>::len), Some(1));
        let taken = manager
            .remove_entity_at(6, 6)
            .expect("the footprint reaches the next cell");
        assert_eq!(taken.type_(), "hut");
        assert_eq!(manager.entities_chunk(CHUNK).map(<[_]>::len), Some(0));
        assert!(manager.remove_entity_at(6, 6).is_none());
    }

    #[test]
    fn an_entity_cannot_be_put_on_a_chunk_that_was_never_loaded() {
        let mut manager = ChunkManager::default();
        let blueprint = crate::entities::EntityBlueprint {
            npc: None,
            id: "hut".to_owned(),
            asset: crate::entities::EntityAsset {
                sprite: "/assets/hut.svg".to_owned(),
                reflection: None,
                color_replacements: None,
                sway: None,
                contact_shadow: None,
                draw_under_player: false,
                fire: false,
                effect: None,
                light: None,
            },
            shape: crate::entities::EntityShape {
                whole_collision: false,
                arms: Vec::new(),
                height: 1,
                length: 1,
                width: 1,
                axis: crate::entities::EntityLengthAxis::X,
                collision: vec![0.5],
            },
            placement: crate::entities::EntityPlacement {
                surfaces: vec![TerrainMaterial::Grass],
                additional_surfaces: vec![],
                road_access: false,
                excluded_surfaces: vec![],
                by_hand: false,
            },
        };
        assert!(!manager.put_entity(crate::entities::Entity::new(0, 0, &blueprint, 0)));
        assert!(!manager.set_entities(CHUNK, Vec::new()));
    }

    #[test]
    fn the_catalog_is_readable_for_the_panel() {
        let manager = maker_manager();
        assert!(manager.catalog().entities.is_empty());
    }
}

/// A clock that advances 1 ms every time it is read, so a 3 ms budget is a few steps.
fn ticking_ms() -> f64 {
    use std::sync::atomic::{AtomicU64, Ordering};
    static CLOCK: AtomicU64 = AtomicU64::new(0);
    CLOCK.fetch_add(1, Ordering::Relaxed) as f64
}

#[test]
fn a_budgeted_manager_places_the_same_world_a_few_frames_later() {
    let focus = ChunkCoord { cx: 0, cy: 0 };
    let mut plain = ChunkManager::new(generator(), catalog());
    plain.set_single_focus(focus);
    for _ in 0..40 {
        plain.tick();
    }

    let mut budgeted = ChunkManager::new(generator(), catalog());
    budgeted.set_placement_budget(PlacementBudget {
        now_ms: ticking_ms,
        ms_per_frame: 3.0,
    });
    budgeted.set_single_focus(focus);
    budgeted.tick();
    assert!(
        budgeted.entities_chunk(focus).is_none(),
        "the first frame does not place a whole chunk"
    );
    for _ in 0..4000 {
        budgeted.tick();
    }

    let plain = serde_json::to_value(plain.save_all()).expect("serialises");
    let budgeted = serde_json::to_value(budgeted.save_all()).expect("serialises");
    assert_eq!(plain, budgeted);
}

#[test]
fn hand_edits_count_in_the_revision_and_streaming_does_not() {
    let mut manager = ChunkManager::new(generator(), catalog());
    manager.set_focus(vec![ChunkCoord { cx: 0, cy: 0 }]);
    manager.tick();
    manager.settle();
    assert_eq!(manager.revision(), 0);
    let at = crate::grid::WorldCoord { x: 1, y: 1 };
    manager
        .edit_column(at, 0, crate::terrain::TerrainMaterial::Grass)
        .expect("a discovered column");
    assert_eq!(manager.revision(), 1);
    manager.remove_entity_at(1, 1);
    assert_eq!(manager.revision(), 2);
}
