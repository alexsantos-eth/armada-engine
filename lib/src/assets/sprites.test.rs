use super::*;

#[test]
fn what_hides_a_light_is_on_the_layer_of_the_entities() {
    assert_eq!(
        SpriteConfig::DEFAULT.standing_layer,
        crate::game::config::ENTITY_LAYER
    );
}

/// `pack-normals.py` puts each page's normals under its colour at half the size, which is what lets the
/// shader find them from the sprite's own UVs: the colour takes two thirds of the page.
#[test]
fn every_atlas_page_holds_its_colour_in_the_top_two_thirds() {
    let root = env!("CARGO_MANIFEST_DIR");
    let json = include_str!("../../content/json/assets.manifest.json");
    let manifest: iso::assets::AssetManifest = serde_json::from_str(json).expect("the manifest");

    for page in 0..iso::assets::atlas_page_count(manifest.atlas_size.height) {
        let path = iso::assets::atlas_page_path(&manifest.atlas, page);
        let size = image::image_dimensions(format!("{root}/{path}"))
            .expect("an atlas page: run scripts/build-atlas.sh");
        assert_eq!(
            size,
            (
                iso::assets::ATLAS_PAGE_WIDTH,
                iso::assets::ATLAS_PAGE_HEIGHT
            )
        );
        assert_eq!(size.1 * 2, iso::assets::ATLAS_PAGE_ROWS * 3);
        assert!(
            size.0.max(size.1) <= 4096,
            "{path} is over the smallest GPU texture limit"
        );
    }
}

/// The shades the sprites were once baked with: 1.0 on top, 0.93 on the right and 0.64 on the left.
#[test]
fn the_midday_shade_reproduces_what_the_baked_sprites_showed() {
    let light = iso_engine::scene::SceneConfig::DEFAULT.light;
    let sun = light.sun(vec3(0.475, -0.05, 0.625));
    let face = |normal: Vec3| {
        let lit = light.ambient + sun.w * normal.dot(sun.truncate()).max(0.0);
        lit.powf(1.0 / 2.2)
    };

    assert!((face(Vec3::Z) - 1.0).abs() < 0.02);
    assert!((face(Vec3::X) - 0.93).abs() < 0.03);
    assert!((face(-Vec3::Y) - 0.64).abs() < 0.06);
}
