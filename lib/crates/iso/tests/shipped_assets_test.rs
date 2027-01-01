use iso::assets::{
    ATLAS_PAGE_ROWS, ATLAS_PAGE_WIDTH, AssetManifest, LiteAtlas, MANIFEST_SCHEMA_VERSION,
    atlas_grid, atlas_page_count, lighten_manifest, parse_sheet, validate_manifest,
};
use iso::lighting::parse_shadow_volumes;

#[test]
fn deserializes_the_manifest_fixture() {
    let json = include_str!("../../../content/json/assets.manifest.json");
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
fn the_packed_manifest_keeps_every_frame_inside_one_page() {
    let json = include_str!("../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    assert!(
        manifest.atlas_size.height > ATLAS_PAGE_ROWS,
        "the atlas is paged"
    );
    validate_manifest(&manifest).expect("the manifest validates");
}

/// The sheets as they are drawn: the sixteen-facing ones.
#[test]
fn reads_the_real_sheets() {
    let mut window = None;
    for (file, columns, poses) in [
        ("walk", 9, 0),
        ("idle", 8, 0),
        ("climb", 9, 0),
        ("jump", 5, 5),
        ("jetpack", 1, 0),
    ] {
        let path = format!(
            "{}/../../assets/player-16/{file}.json",
            env!("CARGO_MANIFEST_DIR")
        );
        let json = std::fs::read_to_string(&path).unwrap_or_else(|err| panic!("{path}: {err}"));
        let grid = parse_sheet(&json).expect("a generated player sheet");
        assert_eq!(grid.columns, columns, "player-16/{file}");
        assert_eq!(grid.poses.len(), poses, "player-16/{file}");
        assert_eq!(grid.rows(), 16, "player-16/{file}");
        let shared = *window.get_or_insert(grid.ink());
        assert_eq!(grid.ink(), shared, "player-16/{file} shows the same window");
        assert_eq!(grid.facings[0], "east", "counter-clockwise from east");
    }
}

#[test]
fn the_shipped_volumes_read_and_cover_the_trees() {
    let bytes = include_bytes!("../../../content/volumes/shadow-volumes.bin");
    let volumes = parse_shadow_volumes(bytes).expect("the shipped file reads");
    let tree = volumes
        .iter()
        .find(|(source, _)| source == "/assets/tree/block_4.png")
        .map(|(_, volume)| volume)
        .expect("the acacia has a volume");

    assert!(
        tree.top > 1.5 && tree.top <= 2.0,
        "a two-block tree, top {}",
        tree.top
    );
    let (x0, y0, x1, y1) = tree.bounds;
    assert!(
        x0 >= -0.5 && y0 >= -0.5 && x1 <= 0.5 && y1 <= 0.5,
        "inside its own cell"
    );
}

fn committed() -> (AssetManifest, LiteAtlas) {
    let full = include_str!("../../../content/json/assets.manifest.json");
    let lite = include_str!("../../../content/json/assets.lite.json");
    (
        serde_json::from_str(full).expect("the manifest is valid JSON"),
        serde_json::from_str(lite).expect("the lite atlas is valid JSON"),
    )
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
