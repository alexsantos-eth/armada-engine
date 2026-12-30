use image::RgbaImage;
use iso::assets::{AssetManifest, SpriteFrame, measure_ink, sidecar_tiles};

/// Bounding box of everything that is not fully transparent inside `frame`.
fn opaque_bounds(atlas: &RgbaImage, frame: SpriteFrame) -> Option<SpriteFrame> {
    let (mut min_x, mut min_y) = (u32::MAX, u32::MAX);
    let (mut max_x, mut max_y) = (0u32, 0u32);
    for y in frame.y..(frame.y + frame.height).min(atlas.height()) {
        for x in frame.x..(frame.x + frame.width).min(atlas.width()) {
            if atlas.get_pixel(x, y)[3] > 0 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    (min_x <= max_x).then(|| SpriteFrame {
        x: min_x,
        y: min_y,
        width: max_x - min_x + 1,
        height: max_y - min_y + 1,
    })
}

/// The colour of every page of the atlas at `path`, stacked end to end into the one image the frames address.
fn stacked_pages(path: &str, height: u32) -> RgbaImage {
    let mut stacked = RgbaImage::new(iso::assets::ATLAS_PAGE_WIDTH, height);
    for page in 0..iso::assets::atlas_page_count(height) {
        let file = iso::assets::atlas_page_path(path, page);
        let image = image::open(&file).expect("open atlas page").to_rgba8();
        let from = page * iso::assets::ATLAS_PAGE_ROWS;
        let rows = iso::assets::atlas_page_rows(height, page).min(height - from);
        let colour = image::imageops::crop_imm(&image, 0, 0, image.width(), rows).to_image();
        image::imageops::replace(&mut stacked, &colour, 0, i64::from(from));
    }
    stacked
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: {} <manifest> <atlas> [asset_root]", args[0]);
        std::process::exit(1);
    }
    let (manifest_path, atlas_path) = (&args[1], &args[2]);
    let asset_root = args.get(3).map(String::as_str).unwrap_or(".");

    let json = std::fs::read_to_string(manifest_path).expect("read manifest");
    let mut manifest: AssetManifest = serde_json::from_str(&json).expect("parse manifest");
    let atlas = stacked_pages(atlas_path, manifest.atlas_size.height);

    let (mut measured, mut unmeasured, mut sheets) = (0, Vec::new(), Vec::new());
    for entry in &mut manifest.entries {
        if entry.sheet.is_some() {
            sheets.push(entry.id.clone());
            continue;
        }
        if let Some(frame) = entry.frame.and_then(|frame| opaque_bounds(&atlas, frame)) {
            entry.frame = Some(frame);
        }
        let measurement = if entry.source.ends_with(".png") {
            let stem = entry.source.trim_end_matches(".png");
            let tiles = std::fs::read_to_string(format!("{asset_root}{stem}/data.json"))
                .ok()
                .and_then(|json| sidecar_tiles(&json).map(str::to_owned));
            entry.data_tiles = tiles.clone();
            image::open(format!("{asset_root}{stem}/sprite.png"))
                .ok()
                .map(|source| source.to_rgba8())
                .and_then(|source| {
                    let canvas = (source.width(), source.height());
                    let whole = SpriteFrame {
                        x: 0,
                        y: 0,
                        width: canvas.0,
                        height: canvas.1,
                    };
                    let box_ = opaque_bounds(&source, whole)?;
                    let bounds = (box_.x, box_.y, box_.x + box_.width, box_.y + box_.height);
                    measure_ink(canvas, bounds, tiles.as_deref())
                })
        } else {
            eprintln!(
                "warning: {} is not backed by a raster; ink not remeasured",
                entry.id
            );
            unmeasured.push(entry.id.clone());
            continue;
        };
        match measurement {
            Some(ink) => {
                entry.ink = Some(ink.rounded());
                measured += 1;
            }
            None => {
                entry.ink = None;
                unmeasured.push(entry.id.clone());
            }
        }
    }

    std::fs::write(
        manifest_path,
        serde_json::to_string_pretty(&manifest).expect("serialize manifest"),
    )
    .expect("write manifest");
    println!(
        "{manifest_path}: {measured} of {} measured",
        manifest.entries.len()
    );
    if !sheets.is_empty() {
        println!("left as packed (sheets of poses): {}", sheets.join(", "));
    }
    if !unmeasured.is_empty() {
        println!("placed by anchor: {}", unmeasured.join(", "));
    }
}

#[cfg(test)]
#[path = "remeasure_atlas.test.rs"]
mod tests;
