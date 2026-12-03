use super::{
    InkBox, elevation_step, measure_ink, reflection_asset, sidecar_tiles, template_canvas,
};

/// A footprint of more than one cell is moved back onto the cells it covers, whichever axis it runs
/// along, and only moved: never resized.
#[test]
fn a_footprint_is_moved_onto_the_cells_it_covers() {
    let measure = |tiles: &str| {
        let (_, _, width, height) = template_canvas(Some(tiles));
        measure_ink(
            (width as u32, height as u32),
            (0, 0, width as u32, height as u32),
            Some(tiles),
        )
        .expect("measured")
    };
    let (along_x, along_y) = (measure("3x1x5"), measure("1x3x5"));

    assert_eq!(along_x.y, along_y.y, "away from the viewer on either axis");
    assert_eq!(
        (along_x.x, along_y.x),
        (-1.5, -0.5),
        "each starts at its own anchor cell"
    );
    assert_eq!(along_x.width, along_y.width);
    assert_eq!(along_x.height, along_y.height);
}

/// The step has to match the body the blocks are drawn with, or a stack of them does not meet.
#[test]
fn the_elevation_step_matches_the_block_body() {
    assert!((elevation_step(1024.0) - 341.0).abs() < 1e-9);
    assert!((elevation_step(80.0) - 26.640625).abs() < 1e-9);
}

/// The manifest keeps six decimals of a tile width, which is a thousandth of a pixel on screen and
/// the same whether the box came from the packer or from a later measurement.
#[test]
fn rounds_for_the_manifest() {
    let box_ = InkBox {
        x: -0.83564453125,
        y: -0.5279296875,
        width: 1.080859375,
        height: 0.64501953125,
    };
    assert_eq!(
        box_.rounded(),
        InkBox {
            x: -0.835645,
            y: -0.52793,
            width: 1.080859,
            height: 0.64502
        }
    );
    assert_eq!(
        box_.rounded().rounded(),
        box_.rounded(),
        "rounding again changes nothing"
    );
}

#[test]
fn template_canvas_matches_the_generator_view_box() {
    // `artifacts/vox/clay/vox_render.py` draws the shipped assets on these canvases.
    assert_eq!(template_canvas(None), (0.0, -341.0, 1024.0, 853.0));
    assert_eq!(
        template_canvas(Some("1x1x2")),
        (0.0, -682.0, 1024.0, 1194.0)
    );
    assert_eq!(
        template_canvas(Some("2x1x2")),
        (0.0, -682.0, 1536.0, 1450.0)
    );
    assert_eq!(
        template_canvas(Some("1x2x3")),
        (-512.0, -1023.0, 1536.0, 1791.0)
    );
    assert_eq!(
        template_canvas(Some("2x1x3")),
        (0.0, -1023.0, 1536.0, 1791.0)
    );
}

#[test]
fn measure_ink_maps_opaque_pixels_back_to_the_template() {
    // A box from (256, 128) to (768, 384) of a one-tile asset, whose canvas is 1024 x 853,
    // rasterized at a quarter of the template's own size: 256 x 213 pixels.
    let ink = measure_ink((256, 213), (64, 117, 192, 181), None).expect("measured");
    assert!((ink.x - -0.25).abs() < 0.01, "{ink:?}");
    assert!((ink.width - 0.5).abs() < 0.01, "{ink:?}");
    assert!((ink.height - 0.25).abs() < 0.01, "{ink:?}");
}

#[test]
fn measure_ink_shifts_a_multi_cell_asset_back_to_its_anchor() {
    // A two-cell asset filling its whole canvas: the ink starts half a tile left of the anchor
    // and a quarter of a tile above it.
    let ink = measure_ink((1536, 1450), (0, 0, 1536, 1450), Some("2x1x2")).expect("measured");
    assert_eq!(ink.x, (0.0 - 512.0) / 1024.0 - 0.5);
    assert_eq!(ink.y, (-682.0 - 256.0) / 1024.0 - 0.25);
    assert_eq!(ink.width, 1536.0 / 1024.0);
}

#[test]
fn measure_ink_rejects_an_empty_image() {
    assert_eq!(measure_ink((0, 0), (0, 0, 1, 1), None), None);
    assert_eq!(measure_ink((64, 64), (10, 10, 10, 20), None), None);
}

#[test]
fn sidecar_tiles_reads_the_json_beside_a_raster_asset() {
    assert_eq!(sidecar_tiles(r#"{"tiles": "2x1x2"}"#), Some("2x1x2"));
    assert_eq!(sidecar_tiles(r#"{"note":"x","tiles":"1x3"}"#), Some("1x3"));
    assert_eq!(sidecar_tiles(r#"{"tiles": ""}"#), None);
    assert_eq!(sidecar_tiles("{}"), None);
    assert_eq!(sidecar_tiles(""), None);
}

#[test]
fn the_reflection_of_an_asset_is_named_after_it() {
    assert_eq!(
        reflection_asset("/assets/tree/block_10.png"),
        "/assets/tree/block_10-reflection.png"
    );
    assert_eq!(
        reflection_asset("/assets/tree/block_10"),
        "/assets/tree/block_10-reflection.png"
    );
}
