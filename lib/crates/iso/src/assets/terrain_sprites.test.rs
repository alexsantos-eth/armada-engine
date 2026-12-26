use super::*;
use crate::assets::{AssetManifest, artwork_key};

#[test]
fn every_material_has_artwork_in_the_shipped_atlas() {
    let json = include_str!("../../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    for material in [
        TerrainMaterial::Water,
        TerrainMaterial::Sand,
        TerrainMaterial::Ground,
        TerrainMaterial::Grass,
        TerrainMaterial::Path,
        TerrainMaterial::Stairs,
    ] {
        let source = terrain_sprite_source(material);
        assert_asset_has_measured_artwork(&manifest, source);
    }
}

#[test]
fn every_path_connection_mask_has_artwork_in_the_shipped_atlas() {
    let json = include_str!("../../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    for mask in 0..16u8 {
        assert_asset_has_measured_artwork(&manifest, path_sprite_source(mask));
    }
}

#[test]
fn every_ground_edge_mask_has_artwork_in_the_shipped_atlas() {
    let json = include_str!("../../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    assert_eq!(ground_edge_sprite_source(0), None);
    for mask in 1..16u8 {
        let source = ground_edge_sprite_source(mask).expect("a mask with a corner has artwork");
        assert_asset_has_measured_artwork(&manifest, source);
    }
}

#[test]
fn every_ground_edge_layer_mask_has_artwork_in_the_shipped_atlas() {
    let json = include_str!("../../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    assert_eq!(ground_edge_layer_sprite_source(0), None);
    for mask in 1..16u8 {
        let source =
            ground_edge_layer_sprite_source(mask).expect("a mask with a corner has artwork");
        let entry = manifest
            .entries
            .iter()
            .find(|entry| artwork_key(&entry.source) == artwork_key(source))
            .unwrap_or_else(|| panic!("{source} has no asset in the atlas"));
        assert!(entry.primary_frame().is_some(), "{source} has no frame");
        let ink = entry
            .ink
            .unwrap_or_else(|| panic!("{source} was never measured"));
        assert!(ink.width > 0.0 && ink.height > 0.0, "{source} is empty");
    }
}

#[test]
fn every_sand_edge_mask_has_artwork_in_the_shipped_atlas() {
    let json = include_str!("../../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    assert_eq!(sand_edge_sprite_source(0), None);
    assert_eq!(ground_sand_edge_sprite_source(0), None);
    for mask in 1..16u8 {
        for source in [
            sand_edge_sprite_source(mask),
            ground_sand_edge_sprite_source(mask),
        ] {
            assert_asset_has_measured_artwork(&manifest, source.expect("a corner has artwork"));
        }
    }
}

fn assert_asset_has_measured_artwork(manifest: &AssetManifest, source: &str) {
    let entry = manifest
        .entries
        .iter()
        .find(|entry| artwork_key(&entry.source) == artwork_key(source))
        .unwrap_or_else(|| panic!("{source} has no asset in the atlas"));
    assert!(
        entry.primary_frame().is_some(),
        "{source} has no frame in the atlas"
    );
    let ink = entry
        .ink
        .unwrap_or_else(|| panic!("{source} was never measured; re-run remeasure_atlas"));
    assert!(
        ink.width > 0.5,
        "{source} is narrower than half a tile: {ink:?}"
    );
    assert!(
        ink.y < 0.0 && ink.y + ink.height > 0.0,
        "{source} does not straddle the ground it stands on: {ink:?}"
    );
}

#[test]
fn every_side_a_flight_climbs_toward_has_artwork_in_the_shipped_atlas() {
    let json = include_str!("../../../../content/json/assets.manifest.json");
    let manifest: AssetManifest = serde_json::from_str(json).expect("manifest deserializes");
    for (_, source) in STAIRS_BLOCK_SOURCES {
        assert_asset_has_measured_artwork(&manifest, source);
    }
}

#[test]
fn every_side_a_flight_climbs_toward_has_its_own_artwork() {
    let mut sources: Vec<_> = STAIRS_BLOCK_SOURCES.iter().map(|(_, src)| *src).collect();
    sources.sort_unstable();
    sources.dedup();
    assert_eq!(sources.len(), STAIRS_BLOCK_SOURCES.len());
}

#[test]
fn a_direction_that_is_not_a_side_has_no_stairs_artwork() {
    for direction in [
        WorldCoord { x: 0, y: 0 },
        WorldCoord { x: 1, y: 1 },
        WorldCoord { x: 2, y: 0 },
    ] {
        assert_eq!(stairs_sprite_source(direction), None);
    }
}

#[test]
fn a_buried_flight_falls_back_to_the_plain_road_block() {
    assert_eq!(
        terrain_sprite_source(TerrainMaterial::Stairs),
        PATH_BLOCK_SOURCES[0]
    );
}
