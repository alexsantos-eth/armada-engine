use super::*;

/// The shader branches on `normal.z`, so the two kinds have to fall either side of its cut.
/// The names Macroquad reserves.
#[test]
fn the_shadow_map_does_not_use_a_reserved_texture_name() {
    assert_ne!(SHADOW_MAP, "Texture");
    assert_ne!(SHADOW_MAP, "_ScreenTexture");
}

/// Both stages have to declare the same varyings, and the fragment stage has to sample the texture
/// the material binds by the name the material gives it.
#[test]
fn the_two_stages_agree_on_what_they_pass_between_them() {
    assert!(VERTEX.contains("varying vec4 data;"));
    assert!(FRAGMENT.contains("varying vec4 data;"));
    assert!(VERTEX.contains("attribute vec4 normal;"));
    assert!(FRAGMENT.contains(&format!("uniform sampler2D {SHADOW_MAP};")));
}

#[test]
fn the_scene_preserves_the_opaque_target_alpha_while_blending_its_colours() {
    assert_eq!(
        scene_pipeline().alpha_blend,
        Some(BlendState::new(
            Equation::Add,
            BlendFactor::Zero,
            BlendFactor::One,
        ))
    );
}

/// The dither threshold is read per screen pixel and only on the sprite branch, so a shadow's map
/// coordinate in `data.xy` never meets it.
#[test]
fn the_fragment_stage_drops_pixels_by_screen_position_from_normal_w() {
    assert!(FRAGMENT.contains("bayer4(gl_FragCoord.xy) < data.w"));
    assert!(FRAGMENT.contains("discard;"));
}

#[test]
fn the_shader_ambient_is_the_one_the_sun_strength_is_balanced_against() {
    assert!(FRAGMENT.contains(&format!("const float AMBIENT = {AMBIENT};")));
}

#[test]
fn the_top_face_keeps_its_colour_under_a_high_sun() {
    let sun = sun_uniform(vec3(0.6049, 0.1562, 0.7809));
    let top = AMBIENT + sun.w * sun.z;

    assert!((top - 1.0).abs() < 1e-3, "{top}");
    assert!((sun.truncate().length() - 1.0).abs() < 1e-5);
}

#[test]
fn the_top_face_of_a_low_sun_stays_a_little_in_shade() {
    let sun = sun_uniform(vec3(0.3287, 0.7716, 0.5446));

    assert!(AMBIENT + sun.w * sun.z < 1.0);
}

/// The sprites that used to be baked with the sun at `SUN_FROM`, and the shades the old render gave
/// their faces (the header of `vox_render.py`): 1.0 on top, 0.93 right, 0.64 left.
#[test]
fn the_midday_shade_reproduces_what_the_baked_sprites_showed() {
    let sun = sun_uniform(vec3(0.475, -0.05, 0.625));
    let face = |normal: Vec3| {
        let light = AMBIENT + sun.w * normal.dot(sun.truncate()).max(0.0);
        light.powf(1.0 / 2.2)
    };

    assert!((face(Vec3::Z) - 1.0).abs() < 0.02);
    assert!((face(Vec3::X) - 0.93).abs() < 0.03);
    assert!((face(-Vec3::Y) - 0.64).abs() < 0.06);
}

#[test]
fn a_degenerate_sun_falls_back_to_overhead() {
    assert_eq!(sun_uniform(Vec3::ZERO).truncate(), Vec3::Z);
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
