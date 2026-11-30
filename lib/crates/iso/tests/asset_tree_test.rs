//! Integration test for the asset tree, `lib/assets/<category>/<name>/`.
//! Every sprite is a folder with its `sprite.png` and the `data.json` that names it, and the game
//! finds it by `/assets/<category>/<name>.png`: this checks that the folders, the manifest the
//! packer made from them and the files an entity comes from (`block.vox`, `parts.json`) still
//! agree.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")
}

fn json(path: &Path) -> Value {
    let text = fs::read_to_string(path).unwrap_or_else(|_| panic!("{} is there", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|_| panic!("{} is valid JSON", path.display()))
}

/// The `<category>/<name>` of every folder that holds a `sprite.png`.
fn sprite_folders() -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for category in fs::read_dir(assets())
        .expect("the asset tree is there")
        .flatten()
    {
        let Ok(entries) = fs::read_dir(category.path()) else {
            continue;
        };
        for asset in entries.flatten() {
            if asset.path().join("sprite.png").exists() {
                found.insert(format!(
                    "{}/{}",
                    category.file_name().to_string_lossy(),
                    asset.file_name().to_string_lossy()
                ));
            }
        }
    }
    found
}

#[test]
fn every_sprite_folder_has_a_data_file_that_names_it() {
    let folders = sprite_folders();
    assert!(
        folders.len() > 400,
        "the sprites are folders: {}",
        folders.len()
    );
    for key in &folders {
        let data = json(&assets().join(key).join("data.json"));
        assert_eq!(
            data["id"],
            key.replacen('/', "_", 1),
            "{key}: the id is the manifest's"
        );
        assert!(
            data["name"].as_str().is_some_and(|name| !name.is_empty()),
            "{key}: the maker needs a name"
        );
        assert!(
            data["tiles"]
                .as_str()
                .is_some_and(|tiles| !tiles.is_empty()),
            "{key}: the footprint is written down"
        );
    }
}

#[test]
fn the_manifest_names_every_sprite_folder_by_its_path_without_the_folder_file() {
    let manifest = json(&assets().join("../content/json/assets.manifest.json"));
    let sources: BTreeSet<String> = manifest["entries"]
        .as_array()
        .expect("entries")
        .iter()
        .filter_map(|entry| entry["source"].as_str())
        .filter(|source| source.ends_with(".png"))
        .map(str::to_owned)
        .collect();
    for key in sprite_folders() {
        assert!(
            sources.contains(&format!("/assets/{key}.png")),
            "{key} is a folder the packer did not list: run lib/scripts/build-atlas.sh"
        );
    }
}

#[test]
fn every_still_sprite_of_the_entity_catalog_is_a_folder() {
    let folders = sprite_folders();
    let entities = json(&assets().join("../data/entities.json"));
    for entity in entities["entities"].as_array().expect("entities") {
        let sprite = entity["asset"]["sprite"].as_str().expect("a sprite");
        if sprite.ends_with(".json") {
            continue; // an animal: its sheet has no folder, only the grid beside it
        }
        let key = sprite
            .trim_start_matches("/assets/")
            .trim_end_matches(".png");
        assert!(
            folders.contains(key),
            "{}: {sprite} is not a folder under assets/",
            entity["id"]
        );
    }
}

#[test]
fn an_entity_that_blows_apart_keeps_its_model_and_its_parts_in_its_folder() {
    let parts = json(&assets().join("../content/json/entity-parts.json"));
    for key in parts["entities"].as_object().expect("entities").keys() {
        let folder = assets().join(key);
        assert!(folder.join("block.vox").exists(), "{key}: block.vox");
        assert_eq!(
            json(&folder.join("parts.json"))["asset"],
            key.as_str(),
            "{key}: its parts say which asset they are"
        );
    }
}

/// Every `.vox` under `dir`, as paths.
fn vox_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            vox_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "vox") {
            found.push(path);
        }
    }
}

#[test]
fn no_model_is_left_outside_the_asset_tree() {
    let artifacts = assets().join("../../artifacts/vox");
    let mut found = Vec::new();
    vox_files(&artifacts, &mut found);
    assert!(found.is_empty(), "models outside lib/assets: {found:?}");
    assert!(
        assets().join("prefabs").is_dir(),
        "the kit pieces live in lib/assets/prefabs"
    );
}

#[test]
fn a_terrain_block_keeps_its_top_face_beside_its_model() {
    for category in ["grass", "ground", "sand", "path"] {
        let mut checked = 0;
        for block in fs::read_dir(assets().join(category)).unwrap().flatten() {
            let folder = block.path();
            let name = block.file_name().to_string_lossy().into_owned();
            let plain = name == "block"
                || name.strip_prefix("block_").is_some_and(|rest| {
                    rest.chars().all(|c| c.is_ascii_digit())
                        || ["damp", "dark", "stones"].contains(&rest)
                });
            // The grass decor (flowers, leaves…) is a model of its own, with no top face.
            if plain && folder.join("block.vox").exists() {
                assert!(folder.join("top.vox").exists(), "{}", folder.display());
                checked += 1;
            }
        }
        assert!(checked > 0, "{category} has terrain models");
    }
}

#[test]
fn every_sheet_has_its_grid_beside_it_and_the_other_way_round() {
    let mut sheets = 0;
    for category in fs::read_dir(assets()).unwrap().flatten() {
        let Ok(entries) = fs::read_dir(category.path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(sheet) = name.strip_suffix(".png") {
                let sheet = sheet.strip_suffix(".normal").unwrap_or(sheet);
                assert!(
                    path.with_file_name(format!("{sheet}.json")).exists(),
                    "{} is a sheet with no grid",
                    path.display()
                );
                sheets += 1;
            } else if let Some(sheet) = name.strip_suffix(".json") {
                assert!(
                    path.with_file_name(format!("{sheet}.png")).exists(),
                    "{} is a grid with no sheet",
                    path.display()
                );
            }
        }
    }
    assert!(sheets >= 24, "the sheets are beside their grids: {sheets}");
}

#[test]
fn every_loose_piece_carries_its_normal_map() {
    // A piece with no normal map is drawn as it was baked, so its light would not follow the sun.
    let mut pieces = 0;
    for entry in fs::read_dir(assets().join("debris")).unwrap().flatten() {
        let folder = entry.path();
        for file in ["sprite.png", "normal.png"] {
            assert!(
                folder.join(file).exists(),
                "{} has no {file}",
                folder.display()
            );
        }
        pieces += 1;
    }
    assert!(
        pieces >= 250,
        "the loose pieces are in lib/assets/debris: {pieces}"
    );
}
