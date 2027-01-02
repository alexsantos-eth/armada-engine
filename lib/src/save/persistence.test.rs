use super::*;

#[test]
fn absent_save_starts_with_an_empty_archive() {
    let archive = restore_archive(None);
    let snapshot = archive.snapshot(serde_json::json!({}), serde_json::json!({}));

    assert!(snapshot.chunks.is_empty());
    assert_eq!(snapshot.format, iso::world::SAVE_FORMAT);
    assert_eq!(snapshot.schema_version, iso::world::SAVE_SCHEMA_VERSION);
}

#[test]
fn restore_preserves_the_archive_snapshot() {
    let mut original = ChunkArchive::new();
    original.put(iso::world::SavedChunk {
        cx: 3,
        cy: -2,
        columns: vec![iso::world::SavedColumn {
            x: 1,
            y: 2,
            walkable: true,
            blocks: vec![],
        }],
        entities: vec![],
        changes: serde_json::json!({}),
    });
    let save = original.snapshot(serde_json::json!({ "health": 3 }), serde_json::json!({}));
    let restored = restore_archive(Some(save));

    assert_eq!(
        restored.get(3, -2).map(|chunk| chunk.columns.len()),
        Some(1),
        "the chunk survives the round trip"
    );
}

#[test]
fn a_saved_archive_records_the_world_seed() {
    let archive = ChunkArchive::new();
    let save = snapshot_of(&archive, 77, None);
    assert_eq!(iso::world::saved_seed(&save.systems), Some(77));
    assert!(
        save.systems
            .get(iso::inventory::INVENTORY_FORMAT.part)
            .is_none()
    );
}

#[test]
fn a_saved_archive_records_what_the_player_carries_and_the_heaps_on_the_ground() {
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../data/entities.json")).unwrap();
    let items = iso::items::parse_items(include_str!("../../data/items.json"), &entities).unwrap();
    let mut carried = iso::inventory::starting_load(4, &items);
    carried.inventory.add("wood", 3, &items);
    let mut drops = iso::drops::Drops::default();
    let parts = iso::debris::EntityParts {
        tiles: [1, 1, 1],
        parts: vec![iso::debris::Part {
            piece: "trunk".into(),
            at: [0.0, 0.0, 0.0],
            sprite: "debris/p_test".into(),
            shift: [0.0, 0.0],
            collect: true,
        }],
    };
    drops.spawn_pieces(
        iso::drops::Felled {
            id: "tree@0,0",
            anchor: iso::grid::WorldCoord { x: 0, y: 0 },
            elevation: 0,
            push: iso::projection::GridPoint::default(),
        },
        &parts,
        1,
        &[iso::drops::PiecePick {
            part: 0,
            item: "wood".into(),
            amount: 3,
        }],
        &|_, _| {
            Some(iso::debris::Floor {
                top: 0.0,
                water: false,
            })
        },
    );
    let combat = crate::combat::catalog_of_the_game();
    let mut fight = iso::combat::Combat::new(77);
    fight.raids = iso::combat::Raids::before(4);
    let _ = fight.hero.learn(9);
    let save = snapshot_of(
        &ChunkArchive::new(),
        77,
        Some(SavedSystems {
            carried: &carried,
            wallet: &iso::economy::Wallet::with(31),
            drops: &drops,
            combat: (&fight, &combat),
            guide: &iso::guide::Guide::landing(),
        }),
    );
    let restored = iso::inventory::saved_load(&save.systems, 4, &items).unwrap();
    assert_eq!(restored.carried, carried);
    assert_eq!(
        iso::economy::saved_wallet(&save.systems),
        Some(iso::economy::Wallet::with(31))
    );
    assert_eq!(iso::drops::saved_drops(&save.systems, &items), Some(drops));
    assert_eq!(iso::world::saved_seed(&save.systems), Some(77));
    assert_eq!(
        iso::guide::saved_guide(&save.systems),
        Some(iso::guide::Guide::landing())
    );
    let kept = iso::combat::saved_combat(&save.systems, &combat, 77).unwrap();
    assert_eq!((kept.raids.wave, kept.hero.level), (4, fight.hero.level));
}

#[test]
fn a_fresh_seed_note_reads_as_a_number_and_an_empty_note_as_none() {
    assert_eq!(parse_fresh_seed("12345"), Some(12345));
    assert_eq!(parse_fresh_seed(" 18446744073709551615 \n"), Some(u64::MAX));
    assert_eq!(parse_fresh_seed(""), None);
    assert_eq!(parse_fresh_seed("soon"), None);
}

#[test]
fn a_native_run_asks_for_a_fresh_world_with_its_flag() {
    let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    assert!(asks_for_fresh(args(&["iso-core", "--fresh"]).iter()));
    assert!(asks_for_fresh(
        args(&["iso-core", "--maker", "--fresh"]).iter()
    ));
    assert!(!asks_for_fresh(args(&["iso-core", "--maker"]).iter()));
}

#[test]
fn the_seed_a_world_boots_with_prefers_a_scene_then_a_fresh_draw_then_the_save() {
    assert_eq!(boot_seed(Some(5), Some(6), Some(7), 9), 5);
    assert_eq!(boot_seed(None, Some(6), Some(7), 9), 6);
    assert_eq!(boot_seed(None, None, Some(7), 9), 7);
    assert_eq!(boot_seed(None, None, None, 9), 9);
}

#[test]
fn fresh_mode_is_off_unless_a_setting_turns_it_on() {
    assert!(!flush_setting(None));
    assert!(!flush_setting(Some("")));
    assert!(!flush_setting(Some("0")));
    for on in ["1", "true", "ON", " yes "] {
        assert!(flush_setting(Some(on)));
    }
}

#[test]
fn a_native_run_keeps_the_save_by_default_and_flush_one_is_fresh() {
    unsafe { std::env::remove_var(FLUSH_VAR) };
    assert!(!flush_requested());
    unsafe { std::env::set_var(FLUSH_VAR, "1") };
    assert!(flush_requested());
    unsafe { std::env::remove_var(FLUSH_VAR) };
}

#[test]
fn a_seed_from_the_clock_changes_with_the_time_and_the_process() {
    assert_ne!(seed_from_clock(1, 7), seed_from_clock(2, 7));
    assert_ne!(seed_from_clock(1, 7), seed_from_clock(1, 8));
}

fn explored_manager() -> (ChunkManager, Vec<iso::grid::ChunkCoord>) {
    let generator = iso::terrain::terrain_generator(iso::terrain::TerrainConfig::default())
        .expect("valid terrain");
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../data/entities.json")).unwrap();
    let mut manager = ChunkManager::new(generator, entities);
    let shown = vec![iso::grid::ChunkCoord { cx: 0, cy: 0 }];
    manager.set_focus(shown.clone());
    manager.tick();
    manager.settle();
    (manager, shown)
}

#[test]
fn the_discovered_chunks_are_copied_into_the_archive() {
    let (mut manager, shown) = explored_manager();
    let mut archive = ChunkArchive::new();
    sync_manager_to_archive(&mut manager, &mut archive);
    assert!(archive.get(shown[0].cx, shown[0].cy).is_some());
}

#[test]
fn an_archived_chunk_replaces_a_freshly_generated_one() {
    let (mut manager, shown) = explored_manager();
    let mut archive = ChunkArchive::new();
    sync_manager_to_archive(&mut manager, &mut archive);
    let (mut fresh, _) = explored_manager();
    assert!(restore_discovered_from_archive(&mut fresh, &archive, &shown).is_empty());
    assert!(fresh.entities_chunk(shown[0]).is_some());
    assert!(load_archive_into_manager(&mut fresh, &archive).is_empty());
}

#[test]
fn with_nothing_archived_nothing_is_restored() {
    let (mut manager, shown) = explored_manager();
    let archive = ChunkArchive::new();
    assert!(restore_discovered_from_archive(&mut manager, &archive, &shown).is_empty());
}

#[test]
fn a_note_is_read_back_and_a_missing_one_is_nothing() {
    let file = "test_note.json";
    store_note(file, "kept");
    assert_eq!(load_note(file).as_deref(), Some("kept"));
    let path = crate::app::save_path().with_file_name(file);
    std::fs::remove_file(path).expect("it was written");
    assert_eq!(load_note(file), None);
}
