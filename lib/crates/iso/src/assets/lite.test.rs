use super::*;
use crate::assets::{ATLAS_PAGE_ROWS, validate_manifest};

fn committed() -> (AssetManifest, LiteAtlas) {
    let full = include_str!("../../../../content/json/assets.manifest.json");
    let lite = include_str!("../../../../content/json/assets.lite.json");
    (
        serde_json::from_str(full).expect("the manifest is valid JSON"),
        serde_json::from_str(lite).expect("the lite atlas is valid JSON"),
    )
}

#[test]
fn a_phone_always_takes_the_lite_artwork() {
    assert!(wants_lite_atlas(true, 100, 16384));
}

#[test]
fn a_desktop_keeps_the_full_artwork_while_its_gpu_draws_it_in_one_batch() {
    let four_pages = ATLAS_PAGE_ROWS * 4;

    assert!(!wants_lite_atlas(false, 100, 4096));
    assert!(!wants_lite_atlas(false, four_pages, 8192));
    assert!(wants_lite_atlas(false, four_pages, 4096));
    assert!(wants_lite_atlas(false, four_pages + 1, 8192));
}

#[test]
fn the_committed_lite_atlas_holds_the_whole_manifest_at_half_size() {
    let (full, lite) = committed();

    let light = lighten_manifest(full.clone(), &lite).expect("run scripts/build-atlas.sh");

    validate_manifest(&light).expect("the lightened manifest validates");
    assert_eq!(
        lite.frames.len() + lite.sheets.len(),
        full.entries.len(),
        "the lite atlas holds sprites the manifest dropped: run scripts/build-atlas.sh"
    );
    for (small, large) in light.entries.iter().zip(&full.entries) {
        let (half, whole) = (
            small.primary_frame().unwrap(),
            large.primary_frame().unwrap(),
        );
        assert_eq!(half.width, whole.width.div_ceil(2), "{}", small.id);
        assert_eq!(half.height, whole.height.div_ceil(2), "{}", small.id);
        assert_eq!(small.ink, large.ink);
        assert_eq!(small.frame_count(), large.frame_count());
    }
}

#[test]
fn the_committed_lite_atlas_joins_in_one_texture_on_an_8192_gpu() {
    let pages = atlas_page_count(committed().1.height);

    assert!(pages == 1 || atlas_grid(pages, 8192).is_some());
}

#[test]
fn a_sprite_the_lite_atlas_lacks_is_named() {
    let (full, mut lite) = committed();
    lite.frames.remove("shadow_white");

    assert_eq!(
        lighten_manifest(full.clone(), &lite),
        Err("shadow_white".to_owned())
    );

    let (_, mut lite) = committed();
    lite.sheets.remove("crab_walk");

    assert_eq!(lighten_manifest(full, &lite), Err("crab_walk".to_owned()));
}
