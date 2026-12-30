use super::*;

fn manifest() -> AssetManifest {
    AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: "content/images/atlas.png".to_owned(),
        atlas_size: SpriteFrame {
            x: 0,
            y: 0,
            width: 256,
            height: 256,
        },
        entries: vec![
            AssetEntry {
                id: "block".to_owned(),
                kind: AssetKind::Block,
                source: "/assets/house/block.svg".to_owned(),
                data_tiles: Some("1x1x1".to_owned()),
                frame: Some(SpriteFrame {
                    x: 0,
                    y: 0,
                    width: 64,
                    height: 64,
                }),
                frames: None,
                anchor: SpriteAnchor { x: 0.5, y: 1.0 },
                texture: None,
                texture_size: None,
                sheet: None,
                ink: None,
                color_variants: 1,
                sway: None,
            },
            AssetEntry {
                id: "tree".to_owned(),
                kind: AssetKind::Entity,
                source: "/assets/tree/block.svg".to_owned(),
                data_tiles: Some("1x1x2".to_owned()),
                frame: Some(SpriteFrame {
                    x: 64,
                    y: 0,
                    width: 64,
                    height: 64,
                }),
                frames: None,
                anchor: SpriteAnchor { x: 0.5, y: 1.0 },
                texture: None,
                texture_size: None,
                sheet: None,
                ink: Some(InkBox {
                    x: -0.3085,
                    y: -0.7127,
                    width: 0.617,
                    height: 0.7313,
                }),
                color_variants: 4,
                sway: Some(SwayParams {
                    cut: 0.58,
                    amplitude: 1.5,
                    period: 3400.0,
                }),
            },
            AssetEntry {
                id: "player".to_owned(),
                kind: AssetKind::Player,
                source: "/assets/player/block.svg".to_owned(),
                data_tiles: Some("1x1x1".to_owned()),
                frame: None,
                frames: Some(vec![SpriteFrame {
                    x: 128,
                    y: 0,
                    width: 64,
                    height: 64,
                }]),
                anchor: SpriteAnchor { x: 0.5, y: 1.0 },
                texture: None,
                texture_size: None,
                sheet: None,
                ink: None,
                color_variants: 1,
                sway: None,
            },
        ],
    }
}

#[test]
fn validates_manifest() {
    let m = manifest();
    assert!(validate_manifest(&m).is_ok());
}

#[test]
fn deserializes_the_manifest_fixture() {
    let json = include_str!("../../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    assert_eq!(manifest.schema_version, MANIFEST_SCHEMA_VERSION);
    validate_manifest(&manifest).expect("the manifest validates");
    assert_eq!(manifest.entries.len(), 1805);
    assert_eq!(manifest.atlas_size.width, ATLAS_PAGE_WIDTH);
    for entry in &manifest.entries {
        assert!(
            entry.primary_frame().is_some(),
            "entry {} has no frame",
            entry.id
        );
    }
    assert!(
        manifest
            .entries
            .iter()
            .any(|e| e.id.contains("player") || e.id.contains("car"))
    );
}

#[test]
fn primary_frame_returns_first() {
    let m = manifest();
    let player = m.entries.iter().find(|e| e.id == "player").unwrap();
    assert_eq!(
        player.primary_frame(),
        Some(SpriteFrame {
            x: 128,
            y: 0,
            width: 64,
            height: 64
        })
    );
    assert_eq!(player.frame_count(), 1);
}

#[test]
fn rejects_frame_outside_atlas() {
    let mut m = manifest();
    m.entries[0].frame = Some(SpriteFrame {
        x: 200,
        y: 200,
        width: 64,
        height: 64,
    });
    let err = validate_manifest(&m).unwrap_err();
    assert!(matches!(err, ManifestError::InvalidFrame { .. }));
}

#[test]
fn rejects_duplicate_id() {
    let mut m = manifest();
    m.entries[1].id = "block".to_owned();
    let err = validate_manifest(&m).unwrap_err();
    assert!(matches!(err, ManifestError::DuplicateId { .. }));
}

/// Version 1 held every sprite in the one atlas and gave the player's sheets no grid, so a manifest
/// of that version cannot say where a pose is and is refused rather than guessed at.
#[test]
fn rejects_unsupported_schema() {
    let mut m = manifest();
    m.schema_version = 1;
    let err = validate_manifest(&m).unwrap_err();
    assert!(matches!(
        err,
        ManifestError::UnsupportedSchema {
            found: 1,
            expected: 2
        }
    ));
}

/// A sheet of poses with a texture of its own: the frames are checked against that texture, not
/// against the atlas, and its grid has to describe them.
fn sheet_entry() -> AssetEntry {
    AssetEntry {
        id: "player_jump".to_owned(),
        kind: AssetKind::Player,
        source: "/assets/player/jump.svg".to_owned(),
        data_tiles: None,
        frame: None,
        frames: Some(vec![
            SpriteFrame {
                x: 0,
                y: 0,
                width: 200,
                height: 200,
            },
            SpriteFrame {
                x: 200,
                y: 0,
                width: 200,
                height: 200,
            },
            SpriteFrame {
                x: 0,
                y: 200,
                width: 200,
                height: 200,
            },
            SpriteFrame {
                x: 200,
                y: 200,
                width: 200,
                height: 200,
            },
        ]),
        texture: Some("content/player_jump.png".to_owned()),
        texture_size: Some(SpriteFrame {
            x: 0,
            y: 0,
            width: 400,
            height: 400,
        }),
        sheet: Some(SheetLayout {
            columns: 2,
            rows: 2,
            facings: vec!["east".to_owned(), "west".to_owned()],
            poses: vec!["takeoff".to_owned(), "landing".to_owned()],
        }),
        anchor: SpriteAnchor { x: 0.5, y: 1.0 },
        ink: None,
        color_variants: 1,
        sway: None,
    }
}

#[test]
fn validates_a_sheet_against_its_own_texture() {
    let mut m = manifest();
    m.entries.push(sheet_entry());
    let last = m.entries.last().unwrap().frames.as_ref().unwrap()[3];
    assert!(
        last.x + last.width > m.atlas_size.width,
        "outside the atlas"
    );
    validate_manifest(&m).expect("a sheet is measured against its texture");
}

#[test]
fn rejects_a_frame_outside_its_sheet_texture() {
    let mut m = manifest();
    let mut entry = sheet_entry();
    entry.texture_size = Some(SpriteFrame {
        x: 0,
        y: 0,
        width: 300,
        height: 400,
    });
    m.entries.push(entry);
    assert!(matches!(
        validate_manifest(&m).unwrap_err(),
        ManifestError::InvalidFrame { .. }
    ));
}

#[test]
fn rejects_a_grid_that_does_not_describe_its_frames() {
    let mut m = manifest();
    let mut entry = sheet_entry();
    entry.sheet.as_mut().unwrap().columns = 3;
    m.entries.push(entry);
    let err = validate_manifest(&m).unwrap_err();
    assert!(
        matches!(&err, ManifestError::InvalidFrame { reason, .. } if reason.contains("6 frames")),
        "{err}"
    );
}

#[test]
fn rejects_a_grid_without_a_facing_for_every_row() {
    let mut m = manifest();
    let mut entry = sheet_entry();
    entry.sheet.as_mut().unwrap().facings.pop();
    m.entries.push(entry);
    let err = validate_manifest(&m).unwrap_err();
    assert!(
        matches!(&err, ManifestError::InvalidFrame { reason, .. } if reason.contains("facing")),
        "{err}"
    );
}

#[test]
fn finds_the_frame_of_a_pose() {
    let entry = sheet_entry();
    assert_eq!(
        entry.sheet_frame(1, 0),
        Some(SpriteFrame {
            x: 0,
            y: 200,
            width: 200,
            height: 200
        }),
        "the first pose of the second facing"
    );
    assert_eq!(entry.sheet_frame(2, 0), None, "past the last row");
    assert_eq!(entry.sheet_frame(0, 2), None, "past the last column");
    assert_eq!(manifest().entries[0].sheet_frame(0, 0), None, "not a sheet");
    assert_eq!(entry.frame_count(), 4);
}

#[test]
fn falls_back_to_the_atlas_for_an_entry_without_a_texture() {
    let atlas = SpriteFrame {
        x: 0,
        y: 0,
        width: 256,
        height: 256,
    };
    assert_eq!(manifest().entries[0].texture_size(atlas), atlas);
    assert_eq!(
        sheet_entry().texture_size(atlas),
        SpriteFrame {
            x: 0,
            y: 0,
            width: 400,
            height: 400
        }
    );
}

#[test]
fn rejects_missing_frame() {
    let mut m = manifest();
    m.entries[0].frame = None;
    m.entries[0].frames = None;
    let err = validate_manifest(&m).unwrap_err();
    assert!(matches!(err, ManifestError::MissingFrame { .. }));
}

#[test]
fn artwork_key_drops_the_file_the_artwork_was_drawn_in() {
    // A repainted asset is a PNG beside the drawing it overrides, while `entities.json` goes
    // on naming the drawing. Both have to land on the same key or the entity draws nothing.
    assert_eq!(
        artwork_key("/assets/tree/block.png"),
        artwork_key("/assets/tree/block.svg")
    );
    assert_eq!(artwork_key("/assets/tree/block.svg"), "/assets/tree/block");
    // Names with their own dots keep everything but the last extension.
    assert_eq!(
        artwork_key("/assets/cloud/cloud-shadow.svg"),
        "/assets/cloud/cloud-shadow"
    );
    assert_eq!(artwork_key("/assets/a/b.c.png"), "/assets/a/b.c");
    // Nothing to drop: no extension at all, and a dotfile is a name, not an extension.
    assert_eq!(artwork_key("/assets/tree/block"), "/assets/tree/block");
    assert_eq!(artwork_key("/assets/.hidden"), "/assets/.hidden");
    assert_eq!(artwork_key("block.svg"), "block");
}

#[test]
fn rejects_an_empty_atlas_path() {
    let mut m = manifest();
    m.atlas = String::new();
    let err = validate_manifest(&m).unwrap_err();
    assert!(matches!(err, ManifestError::EmptyAtlas));
}

#[test]
fn rejects_an_empty_asset_id() {
    let mut m = manifest();
    m.entries[0].id = String::new();
    let err = validate_manifest(&m).unwrap_err();
    assert!(matches!(err, ManifestError::EmptyId));
}

#[test]
fn rejects_a_zero_sized_frame() {
    let mut m = manifest();
    m.entries[0].frame = Some(SpriteFrame {
        x: 0,
        y: 0,
        width: 0,
        height: 64,
    });
    let err = validate_manifest(&m).unwrap_err();
    assert!(matches!(err, ManifestError::InvalidFrame { id, .. } if id == "block"));
}

#[test]
fn every_manifest_error_prints_what_was_found() {
    let errors = [
        ManifestError::UnsupportedSchema {
            found: 3,
            expected: 1,
        },
        ManifestError::EmptyId,
        ManifestError::DuplicateId {
            id: "tree".to_owned(),
        },
        ManifestError::MissingFrame {
            id: "tree".to_owned(),
        },
        ManifestError::InvalidFrame {
            id: "tree".to_owned(),
            reason: "frame must have positive width and height".to_owned(),
        },
        ManifestError::EmptyAtlas,
    ];
    for error in errors {
        let message = error.to_string();
        assert!(!message.is_empty(), "{error:?} prints something");
        assert!(!message.contains('{'), "{message} interpolates every value");
    }
    assert!(
        ManifestError::UnsupportedSchema {
            found: 3,
            expected: 1
        }
        .to_string()
        .contains('3')
    );
    assert!(
        ManifestError::MissingFrame {
            id: "tree".to_owned()
        }
        .to_string()
        .contains("tree")
    );
}

#[test]
fn an_atlas_is_cut_into_pages_of_equal_size() {
    assert_eq!(atlas_page_count(1), 1);
    assert_eq!(atlas_page_count(ATLAS_PAGE_ROWS), 1);
    assert_eq!(atlas_page_count(ATLAS_PAGE_ROWS + 1), 2);
    assert_eq!(
        atlas_page_used_rows(ATLAS_PAGE_ROWS + 101, 0),
        ATLAS_PAGE_ROWS
    );
    assert_eq!(atlas_page_used_rows(ATLAS_PAGE_ROWS + 101, 1), 101);
    assert_eq!(ATLAS_PAGE_HEIGHT, 4095);
    const { assert!(ATLAS_PAGE_HEIGHT <= 4096 && ATLAS_PAGE_WIDTH <= 4096) };
    assert_eq!(ATLAS_PAGE_HEIGHT * 2, ATLAS_PAGE_ROWS * 3);
}

#[test]
fn pages_share_one_texture_where_the_gpu_allows_it() {
    assert_eq!(atlas_grid(1, 16384), None);
    assert_eq!(atlas_grid(4, 4096), None);
    assert_eq!(atlas_grid(4, 8192), Some((2, 2)));
    assert_eq!(atlas_grid(2, 8192), Some((1, 2)));
    assert_eq!(atlas_grid(4, 16384), Some((1, 4)));
    assert_eq!(atlas_grid(5, 8192), None);
}

#[test]
fn a_page_sits_at_its_cell_of_the_shared_texture() {
    assert_eq!(atlas_page_origin(0, 2), (0, 0));
    assert_eq!(atlas_page_origin(1, 2), (ATLAS_PAGE_WIDTH, 0));
    assert_eq!(
        atlas_page_origin(3, 2),
        (ATLAS_PAGE_WIDTH, ATLAS_PAGE_HEIGHT)
    );
    assert_eq!(atlas_page_origin(2, 1), (0, 2 * ATLAS_PAGE_HEIGHT));
}

#[test]
fn the_pages_of_an_atlas_sit_beside_it() {
    assert_eq!(
        atlas_page_path("content/images/atlas.png", 0),
        "content/images/atlas.png"
    );
    assert_eq!(
        atlas_page_path("content/images/atlas.png", 2),
        "content/images/atlas-2.png"
    );
    assert_eq!(atlas_page_path("atlas", 1), "atlas-1");
}

#[test]
fn rejects_a_frame_that_crosses_two_atlas_pages() {
    let mut m = manifest();
    m.atlas_size.height = 2 * ATLAS_PAGE_ROWS;
    m.entries[0].frame = Some(SpriteFrame {
        x: 0,
        y: ATLAS_PAGE_ROWS - 10,
        width: 16,
        height: 20,
    });
    let err = validate_manifest(&m).unwrap_err();
    assert!(matches!(err, ManifestError::InvalidFrame { .. }));
}

#[test]
fn the_packed_manifest_keeps_every_frame_inside_one_page() {
    let json = include_str!("../../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    assert!(
        manifest.atlas_size.height > ATLAS_PAGE_ROWS,
        "the atlas is paged"
    );
    validate_manifest(&manifest).expect("the manifest validates");
}
