//! `Game::new` itself is exercised by booting the game; the pure rules here pin the build
//! difference in manifest paths.

use super::*;

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn native_builds_fetch_manifest_paths_as_is() {
    assert_eq!(
        client_path("content/images/atlas.png"),
        "content/images/atlas.png"
    );
}

#[cfg(target_arch = "wasm32")]
#[test]
fn wasm_builds_fetch_manifest_paths_relative_to_root() {
    assert_eq!(
        client_path("content/images/atlas.png"),
        "./content/images/atlas.png"
    );
}

fn full_manifest() -> AssetManifest {
    serde_json::from_str(include_str!("../../content/json/assets.manifest.json")).unwrap()
}

#[test]
fn a_phone_loads_the_half_size_artwork_and_a_desktop_the_full_one() {
    let phone = fitting_manifest(full_manifest(), true, 16384);
    let desktop = fitting_manifest(full_manifest(), false, 16384);

    assert_eq!(phone.atlas, "content/images/lite/atlas.png");
    assert_eq!(desktop.atlas, "content/images/atlas.png");
    assert!(phone.atlas_size.height < desktop.atlas_size.height);
}

#[test]
fn a_desktop_whose_gpu_cannot_join_the_pages_loads_the_half_size_artwork() {
    let modest = fitting_manifest(full_manifest(), false, 4096);

    assert_eq!(modest.atlas, "content/images/lite/atlas.png");
}
