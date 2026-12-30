use super::*;
use image::Rgba;

#[test]
fn trim_cuts_the_transparent_border() {
    let mut image = RgbaImage::new(5, 5);
    for y in 2..=3 {
        for x in 1..=2 {
            image.put_pixel(x, y, Rgba([9, 8, 7, 255]));
        }
    }
    let trimmed = trim(&image);
    assert_eq!((trimmed.width(), trimmed.height()), (2, 2));
    assert_eq!(trimmed.get_pixel(0, 0), &Rgba([9, 8, 7, 255]));
}

#[test]
fn trim_keeps_a_fully_transparent_image_as_it_is() {
    let image = RgbaImage::new(4, 3);
    let trimmed = trim(&image);
    assert_eq!((trimmed.width(), trimmed.height()), (4, 3));
}

#[test]
fn shelve_places_left_to_right_then_wraps_to_a_new_shelf() {
    let places = shelve([(100, 50), (4086, 10), (50, 20)].into_iter());
    assert_eq!(places, vec![(1, 1), (1, 52), (1, 63)]);
}

#[test]
fn shelve_keeps_a_sprite_that_exactly_fills_the_width() {
    let places = shelve([(4094, 33), (1, 1)].into_iter());
    assert_eq!(places, vec![(1, 1), (1, 35)]);
}

#[test]
fn shelve_starts_a_new_page_rather_than_cross_a_page_boundary() {
    let tall = ATLAS_PAGE_ROWS - 2 * PADDING - 100;
    let places = shelve([(100, tall), (4000, 200), (50, 50)].into_iter());
    assert_eq!(places[0], (1, 1));
    assert_eq!(places[1], (1, ATLAS_PAGE_ROWS + PADDING));
    assert_eq!(places[2], (4002, ATLAS_PAGE_ROWS + PADDING));
}

#[test]
fn save_pages_cuts_the_stack_into_pages_with_room_for_the_normals() {
    let dir = std::env::temp_dir().join(format!("armada-pages-{}", std::process::id()));
    fs::create_dir_all(&dir).expect("temp dir");
    let height = ATLAS_PAGE_ROWS + 101;
    let mut stacked = RgbaImage::new(ATLAS_WIDTH, height);
    stacked.put_pixel(0, ATLAS_PAGE_ROWS, Rgba([1, 2, 3, 255]));
    save_pages(&stacked, height, &dir.join("atlas.png"));
    let first = image::open(dir.join("atlas.png"))
        .expect("page 0")
        .to_rgba8();
    let second = image::open(dir.join("atlas-1.png"))
        .expect("page 1")
        .to_rgba8();
    assert_eq!(first.dimensions(), (ATLAS_WIDTH, 4095));
    assert_eq!(second.dimensions(), (ATLAS_WIDTH, ATLAS_PAGE_HEIGHT));
    assert_eq!(second.get_pixel(0, 0), &Rgba([1, 2, 3, 255]));
    fs::remove_dir_all(&dir).expect("clean up");
}

#[test]
fn shelve_never_overlaps() {
    let sizes = [
        (100, 50),
        (200, 60),
        (150, 40),
        (1000, 100),
        (3000, 30),
        (90, 90),
    ];
    let places = shelve(sizes.iter().copied());
    let rects: Vec<(u32, u32, u32, u32)> = places
        .iter()
        .zip(&sizes)
        .map(|(&(x, y), &(width, height))| (x, y, x + width, y + height))
        .collect();
    for (i, first) in rects.iter().enumerate() {
        for second in &rects[i + 1..] {
            let (ax, ay, aw, ah) = *first;
            let (bx, by, bw, bh) = *second;
            assert!(
                aw <= bx || bw <= ax || ah <= by || bh <= ay,
                "{first:?} overlaps {second:?}"
            );
        }
    }
}

#[test]
fn source_path_derives_the_json_from_the_file_name() {
    // A root with nothing in it, so this measures only how a name becomes a path: whether an
    // asset is drawn or repainted is the next test's business, and this one must not move
    // every time one of them gains a PNG.
    let root = "/nonexistent-asset-root";
    assert_eq!(
        source_path(&[root], "house_block"),
        "/assets/house/block.json"
    );
    assert_eq!(
        source_path(&[root], "cloud_cloud-shadow"),
        "/assets/cloud/cloud-shadow.json"
    );
    assert_eq!(source_path(&[root], "block"), "/assets/block.json");
    assert_eq!(source_path(&[root], "a_"), "/assets/a.json");
}

#[test]
fn a_raster_asset_beats_the_json_sibling_it_was_made_from() {
    let dir = std::env::temp_dir().join("pack_atlas_source_path");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("assets/house/block")).expect("make the asset tree");
    let root = dir.to_string_lossy().to_string();
    // With neither file there, a name is read as the JSON of the sheet it might be.
    assert_eq!(
        source_path(&[root.as_str()], "house_block"),
        "/assets/house/block.json"
    );
    fs::write(dir.join("assets/house/block.json"), "{}").expect("write the sidecar");
    assert_eq!(
        source_path(&[root.as_str()], "house_block"),
        "/assets/house/block.json"
    );
    // The raster in the asset's folder wins while it is there, and the sidecar it came from stays;
    // the source is still the asset's own path, not the file inside its folder.
    fs::write(dir.join("assets/house/block/sprite.png"), []).expect("write the png");
    assert_eq!(
        source_path(&[root.as_str()], "house_block"),
        "/assets/house/block.png"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn raster_tiles_reads_the_json_sidecar_beside_the_image() {
    let dir = std::env::temp_dir().join("pack_atlas_sidecar_tiles");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("assets/house/block_viking")).expect("make the asset tree");
    let root = dir.to_string_lossy().to_string();
    let source = "/assets/house/block_viking.png";
    assert_eq!(
        raster_tiles(&[root.as_str()], source),
        None,
        "nothing beside it yet"
    );
    // The data.json in the asset's folder states the footprint of its raster.
    fs::write(
        dir.join("assets/house/block_viking/data.json"),
        r#"{"tiles": "2x1x2"}"#,
    )
    .expect("write the sidecar");
    assert_eq!(
        raster_tiles(&[root.as_str()], source),
        Some("2x1x2".to_owned())
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn opaque_bounds_is_the_box_of_the_drawn_pixels() {
    let mut image = RgbaImage::new(8, 6);
    assert_eq!(opaque_bounds(&image), None, "nothing is drawn");
    image.put_pixel(2, 1, image::Rgba([1, 2, 3, 255]));
    image.put_pixel(5, 4, image::Rgba([1, 2, 3, 255]));
    assert_eq!(opaque_bounds(&image), Some((2, 1, 6, 5)));
    assert_eq!(trim(&image).dimensions(), (4, 4));
}

#[test]
fn path_for_manifest_joins_components_with_forward_slashes() {
    assert_eq!(
        path_for_manifest(Path::new("content/images/atlas.png")),
        "content/images/atlas.png"
    );
    assert_eq!(
        path_for_manifest(Path::new("content/images/sheets/player-16_walk.png")),
        "content/images/sheets/player-16_walk.png"
    );
}

#[test]
fn a_reflection_is_an_asset_of_its_own_with_its_assets_footprint() {
    let dir = std::env::temp_dir().join("pack_atlas_reflection");
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("assets/tree/block_10")).expect("make the asset tree");
    let root = dir.to_string_lossy().to_string();
    fs::write(dir.join("assets/tree/block_10/reflection.png"), []).expect("write the png");
    fs::write(
        dir.join("assets/tree/block_10/data.json"),
        r#"{"tiles": "1x1x2"}"#,
    )
    .expect("write the sidecar");
    let source = source_path(&[root.as_str()], "tree_block_10-reflection");
    assert_eq!(source, "/assets/tree/block_10-reflection.png");
    assert_eq!(
        raster_tiles(&[root.as_str()], &source).as_deref(),
        Some("1x1x2")
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn a_reflection_hangs_one_asset_height_below_where_its_model_stands() {
    let ink = InkBox {
        x: -0.5,
        y: -0.7,
        width: 1.0,
        height: 0.9,
    };
    let hung = hang_below(ink, "/assets/tree/block_10-reflection.png", Some("1x1x2"));
    assert!((hung.y - (-0.7 + 2.0 * 341.0 / 1024.0)).abs() < 1e-9);
    assert_eq!((hung.x, hung.width, hung.height), (-0.5, 1.0, 0.9));
    assert_eq!(
        hang_below(ink, "/assets/tree/block_10.png", Some("1x1x2")),
        ink
    );
}

fn solid(width: u32, height: u32, colour: [u8; 4]) -> RgbaImage {
    RgbaImage::from_pixel(width, height, image::Rgba(colour))
}

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("make the scratch dir");
    dir
}

#[test]
fn pack_assets_places_every_sprite_and_lists_it_in_the_manifest() {
    let dir = scratch("pack_atlas_pack_assets");
    let input = dir.join("in");
    fs::create_dir_all(&input).expect("make the input dir");
    solid(6, 9, [200, 10, 10, 255])
        .save(input.join("tree_oak.png"))
        .unwrap();
    solid(4, 4, [10, 200, 10, 255])
        .save(input.join("rock_big.png"))
        .unwrap();
    // A sprite with nothing drawn has no ink to measure and is placed by anchor.
    RgbaImage::new(3, 3)
        .save(input.join("fog_empty.png"))
        .unwrap();

    let mut entries = Vec::new();
    let (atlas, size) = pack_assets(&input, &[dir.to_str().unwrap()], &mut entries);

    assert_eq!(entries.len(), 3);
    assert_eq!(size.width, ATLAS_WIDTH);
    assert_eq!(atlas.height(), size.height);
    let oak = entries.iter().find(|e| e.id == "tree_oak").expect("oak");
    let frame = oak.frame.expect("a packed frame");
    assert_eq!((frame.width, frame.height), (6, 9));
    assert_eq!(
        atlas.get_pixel(frame.x, frame.y),
        &image::Rgba([200, 10, 10, 255])
    );
    assert!(oak.ink.is_some());
    let empty = entries.iter().find(|e| e.id == "fog_empty").unwrap();
    assert!(empty.ink.is_none());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pack_assets_with_no_sprites_still_makes_a_one_pixel_atlas() {
    let dir = scratch("pack_atlas_pack_nothing");
    let mut entries = Vec::new();
    let (atlas, size) = pack_assets(&dir, &["x"], &mut entries);
    assert!(entries.is_empty());
    assert_eq!((atlas.height(), size.height), (1, 1));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pack_sheets_builds_one_texture_per_sheet_and_skips_what_is_not_one() {
    let dir = scratch("pack_atlas_pack_sheets");
    let input = dir.join("in");
    let cells = input.join("sheets/walker");
    fs::create_dir_all(&cells).unwrap();
    fs::create_dir_all(input.join("sheets/plain")).unwrap();
    fs::create_dir_all(input.join("sheets/empty")).unwrap();
    fs::create_dir_all(dir.join("assets")).unwrap();
    // `walker` is a sheet of two facings by two columns; one cell is out of range.
    fs::write(
        dir.join("assets/walker.json"),
        r#"{"frames":2,"gap":0,"cell":[0,0,100,100],"facings":["east","west"]}"#,
    )
    .unwrap();
    // `empty` has a sidecar but no rasterized cells.
    fs::write(
        dir.join("assets/empty.json"),
        r#"{"frames":1,"cell":[0,0,10,10],"facings":["east"]}"#,
    )
    .unwrap();
    solid(8, 10, [1, 2, 3, 255])
        .save(cells.join("0-0.png"))
        .unwrap();
    solid(6, 10, [4, 5, 6, 255])
        .save(cells.join("1-1.png"))
        .unwrap();
    solid(6, 10, [7, 8, 9, 255])
        .save(cells.join("5-5.png"))
        .unwrap();
    solid(6, 10, [7, 8, 9, 255])
        .save(cells.join("odd.png"))
        .unwrap();
    solid(2, 2, [7, 8, 9, 255])
        .save(input.join("sheets/plain/0-0.png"))
        .unwrap();

    let atlas_path = dir.join("atlas.png");
    let mut entries = Vec::new();
    pack_sheets(&input, &atlas_path, &[dir.to_str().unwrap()], &mut entries);

    assert_eq!(
        entries.len(),
        1,
        "only the declared sheet with cells is packed"
    );
    let walker = &entries[0];
    assert_eq!(walker.id, "walker");
    let frames = walker.frames.as_ref().expect("frames");
    assert_eq!(frames.len(), 4);
    assert_eq!((frames[3].x, frames[3].y, frames[3].width), (8, 10, 6));
    assert_eq!((frames[0].width, frames[0].height), (8, 10));
    let texture = image::open(dir.join("walker.png"))
        .expect("sheet texture")
        .to_rgba8();
    assert_eq!((texture.width(), texture.height()), (16, 20));
    assert_eq!(texture.get_pixel(8, 10), &image::Rgba([4, 5, 6, 255]));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn pack_sheets_without_a_sheets_folder_adds_nothing() {
    let dir = scratch("pack_atlas_no_sheets");
    let mut entries = Vec::new();
    pack_sheets(&dir, &dir.join("atlas.png"), &[], &mut entries);
    assert!(entries.is_empty());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn find_in_roots_takes_the_first_root_that_holds_the_file() {
    let dir = scratch("pack_atlas_find_in_roots");
    let (a, b) = (dir.join("a"), dir.join("b"));
    fs::create_dir_all(&a).unwrap();
    fs::create_dir_all(&b).unwrap();
    fs::write(b.join("x.json"), "from b").unwrap();
    let roots = [a.to_str().unwrap(), b.to_str().unwrap()];
    assert_eq!(find_in_roots(&roots, "/x.json").as_deref(), Some("from b"));
    assert_eq!(find_in_roots(&roots, "/missing.json"), None);
    let _ = fs::remove_dir_all(&dir);
}
