use super::*;

/// The shader branches on `normal.z`, so the two kinds have to fall either side of its cut.
#[test]
fn the_two_kinds_of_vertex_fall_either_side_of_the_shaders_cut() {
    const { assert!(SPRITE < 0.5) };
    const { assert!(SHADOW > 0.5) };
}

#[test]
fn a_sprite_vertex_carries_no_shadow_coordinate_and_the_sprite_kind() {
    let v = vertex((10.0, 20.0), (0.25, 0.5), WHITE, (0.0, 0.0), SPRITE);

    assert_eq!(v.position, vec3(10.0, 20.0, 0.0));
    assert_eq!(v.uv, vec2(0.25, 0.5));
    assert_eq!(v.color, [255, 255, 255, 255]);
    assert_eq!(v.normal, vec4(0.0, 0.0, SPRITE, 0.0));
}

#[test]
fn a_shadow_vertex_carries_where_to_read_the_map() {
    let v = vertex(
        (1.0, 2.0),
        (0.5, 0.5),
        Color::new(0.0, 0.0, 0.0, 0.5),
        (0.125, 0.75),
        SHADOW,
    );

    assert_eq!(v.normal, vec4(0.125, 0.75, SHADOW, 0.0));
    assert_eq!(v.color[3], 127);
}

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

#[test]
fn an_opaque_sprite_wears_no_veil() {
    let none = Veil {
        alpha: 1.0,
        dither: 0.0,
    };
    assert_eq!(Veil::of(1.0, true), none);
    assert_eq!(Veil::of(1.0, false), none);
    assert_eq!(Veil::of(f32::NAN, true), none);

    let plain = vertex((1.0, 2.0), (0.5, 0.5), WHITE, (0.0, 0.0), SPRITE);
    let veiled = none.over(plain);
    assert_eq!(veiled.normal, plain.normal);
    assert_eq!(veiled.color, plain.color);
}

#[test]
fn under_the_scene_material_the_veil_drops_pixels_and_keeps_the_rest_solid() {
    let veil = Veil::of(0.25, true);
    assert_eq!(veil.alpha, 1.0);
    assert_eq!(veil.dither, 0.75);

    let v = veil.over(vertex((0.0, 0.0), (0.0, 0.0), WHITE, (0.0, 0.0), SPRITE));
    assert_eq!(v.normal, vec4(0.0, 0.0, SPRITE, 0.75));
    assert_eq!(v.color[3], 255);
}

#[test]
fn without_the_scene_material_the_veil_is_plain_transparency() {
    let veil = Veil::of(0.5, false);
    assert_eq!(veil.dither, 0.0);

    let v = veil.over(vertex((0.0, 0.0), (0.0, 0.0), WHITE, (0.0, 0.0), SPRITE));
    assert_eq!(v.normal.w, 0.0);
    assert_eq!(v.color[3], 128);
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

/// The shader tests `normal.x` against one half to skip the normal map, and an atlas sprite carries
/// 0 there.
#[test]
fn the_unlit_flag_falls_above_the_shaders_cut_and_a_sprite_default_below() {
    const { assert!(UNLIT > 0.5) };
    let v = vertex((0.0, 0.0), (0.0, 0.0), WHITE, (0.0, 0.0), SPRITE);
    assert!(v.normal.x < 0.5);
}

/// The shader branches on `normal.x` above 7.5 for a lit blob, which must not read as water, foam
/// (4.5 to 7.5), the terrain, a sheet's map or the unlit flag.
#[test]
fn the_blob_flag_is_above_every_other_map_flag() {
    const { assert!(BLOB > 7.5 && WALL_FOAM < 7.5 && TERRAIN < 3.5) };
    const { assert!(BLOB > SHEET_NORMALS && BLOB > UNLIT) };
}

#[test]
fn a_blob_flag_carries_an_eighth_of_its_strength_and_never_reaches_the_next_flag() {
    assert_eq!(blob_flag(0.0), 8.0);
    assert_eq!(blob_flag(4.0), 8.5);
    assert!(blob_flag(100.0) < 9.0);
    assert_eq!(blob_flag(-3.0), 8.0);
}

#[test]
fn a_blobs_weights_keep_normal_z_below_the_shadow_cut() {
    assert_eq!(blob_weights(0.25, 0.0), (0.25, 0.0));
    let (_, z) = blob_weights(0.0, 1.0);
    assert!(z > 0.0 && z < 0.5);
}
