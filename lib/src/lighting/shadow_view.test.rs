use super::*;

#[test]
fn the_atlas_carries_the_white_patch_the_shadows_are_drawn_from() {
    use iso::assets::AssetManifest;

    let manifest: AssetManifest =
        serde_json::from_str(include_str!("../../content/json/assets.manifest.json"))
            .expect("the asset manifest is valid JSON");
    let patch = manifest
        .entries
        .iter()
        .find(|entry| entry.source == crate::assets::sprites::WHITE_PATCH)
        .unwrap_or_else(|| panic!("the atlas has no {}", crate::assets::sprites::WHITE_PATCH));

    assert!(
        patch.primary_frame().is_some(),
        "the white patch was packed with no frame"
    );
    assert!(
        patch.texture.is_none(),
        "the white patch belongs in the shared atlas, not a sheet"
    );
}

#[test]
fn the_ground_shadow_lies_over_the_terrain_and_under_what_stands_on_it() {
    use crate::terrain::terrain_view_blocks::TERRAIN_LAYER;

    const { assert!(GROUND_SHADOW_LAYER > TERRAIN_LAYER) };
    const { assert!(GROUND_SHADOW_LAYER < crate::game::config::ENTITY_LAYER) };
    const { assert!(GROUND_SHADOW_LAYER < crate::game::config::PLAYER_BEHIND_LAYER) };
}

#[test]
fn every_terrain_block_is_drawn_at_least_a_whole_cell_wide() {
    use iso::assets::{AssetManifest, terrain_sprite_source};
    use iso::terrain::TerrainMaterial;

    let manifest: AssetManifest =
        serde_json::from_str(include_str!("../../content/json/assets.manifest.json"))
            .expect("the asset manifest is valid JSON");

    for material in [
        TerrainMaterial::Water,
        TerrainMaterial::Sand,
        TerrainMaterial::Ground,
        TerrainMaterial::Grass,
        TerrainMaterial::Path,
    ] {
        let source = terrain_sprite_source(material);
        let entry = manifest
            .entries
            .iter()
            .find(|entry| {
                iso::assets::artwork_key(&entry.source) == iso::assets::artwork_key(source)
            })
            .unwrap_or_else(|| panic!("the atlas has no {source}"));
        let ink = entry
            .ink
            .unwrap_or_else(|| panic!("{source} was never measured"));
        assert!(
            ink.width >= 1.0,
            "{source} is drawn {} of a cell wide, so a field of it has gaps",
            ink.width
        );
    }
}
