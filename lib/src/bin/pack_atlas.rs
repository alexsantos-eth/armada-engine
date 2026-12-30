use image::RgbaImage;
use iso::assets::{
    ATLAS_PAGE_ROWS, ATLAS_PAGE_WIDTH, AssetEntry, AssetKind, AssetManifest, InkBox,
    MANIFEST_SCHEMA_VERSION, SheetLayout, SpriteAnchor, SpriteFrame, atlas_page_count,
    atlas_page_height, atlas_page_path, atlas_page_rows, measure_ink, parse_sheet,
};
use std::fs;
use std::path::{Path, PathBuf};

/// Width of the atlas, in pixels.
const ATLAS_WIDTH: u32 = ATLAS_PAGE_WIDTH;

/// Transparent border left around every sprite in the atlas.
const PADDING: u32 = 1;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 4 {
        eprintln!(
            "Usage: {} <input_dir> <output_atlas> <output_manifest> [asset_root ...]",
            args[0]
        );
        std::process::exit(1);
    }
    let input_dir = Path::new(&args[1]);
    let output_atlas = Path::new(&args[2]);
    let output_manifest = &args[3];
    let asset_roots: Vec<&str> = if args.len() > 4 {
        args[4..].iter().map(String::as_str).collect()
    } else {
        vec!["public"]
    };

    let mut entries = Vec::new();
    let (atlas, atlas_size) = pack_assets(input_dir, &asset_roots, &mut entries);
    save_pages(&atlas, atlas_size.height, output_atlas);
    pack_sheets(input_dir, output_atlas, &asset_roots, &mut entries);

    entries.sort_by(|a, b| a.id.cmp(&b.id));
    let manifest = AssetManifest {
        schema_version: MANIFEST_SCHEMA_VERSION,
        atlas: path_for_manifest(output_atlas),
        atlas_size,
        entries,
    };
    let json = serde_json::to_string_pretty(&manifest).expect("serialize manifest");
    fs::write(output_manifest, json).expect("write manifest");
    println!(
        "Manifest saved: {} ({} entries)",
        output_manifest,
        manifest.entries.len()
    );
}

/// Packs every single-asset PNG into one atlas and appends an entry for each.
fn pack_assets(
    input_dir: &Path,
    asset_roots: &[&str],
    entries: &mut Vec<AssetEntry>,
) -> (RgbaImage, SpriteFrame) {
    let mut sprites: Vec<(String, RgbaImage, Option<InkBox>)> = read_pngs(input_dir)
        .into_iter()
        .map(|(name, image)| {
            let canvas = (image.width(), image.height());
            let source = source_path(asset_roots, &name);
            let tiles = raster_tiles(asset_roots, &source);
            let ink = opaque_bounds(&image)
                .and_then(|bounds| measure_ink(canvas, bounds, tiles.as_deref()))
                .map(|ink| hang_below(ink, &source, tiles.as_deref()));
            (name, trim(&image), ink.map(InkBox::rounded))
        })
        .collect();
    sprites.sort_by(|a, b| b.1.height().cmp(&a.1.height()).then(a.0.cmp(&b.0)));

    let places = shelve(
        sprites
            .iter()
            .map(|(_, image, _)| (image.width(), image.height())),
    );
    let height = places
        .iter()
        .zip(&sprites)
        .map(|(&(_, y), (_, image, _))| y + image.height() + PADDING)
        .max()
        .unwrap_or(1);
    let mut atlas = RgbaImage::new(ATLAS_WIDTH, height);
    for ((name, image, ink), (x, y)) in sprites.iter().zip(places) {
        image::imageops::replace(&mut atlas, image, i64::from(x), i64::from(y));
        let source = source_path(asset_roots, name);
        let tiles = raster_tiles(asset_roots, &source);
        entries.push(AssetEntry {
            id: name.clone(),
            kind: AssetKind::Entity,
            source,
            data_tiles: tiles,
            frame: Some(SpriteFrame {
                x,
                y,
                width: image.width(),
                height: image.height(),
            }),
            frames: None,
            texture: None,
            texture_size: None,
            sheet: None,
            anchor: SpriteAnchor { x: 0.5, y: 1.0 },
            ink: *ink,
            color_variants: 1,
            sway: None,
        });
    }
    let unmeasured: Vec<&str> = entries
        .iter()
        .filter(|entry| entry.ink.is_none())
        .map(|entry| entry.id.as_str())
        .collect();
    if !unmeasured.is_empty() {
        println!(
            "  placed by anchor (no measurable geometry): {}",
            unmeasured.join(", ")
        );
    }
    (
        atlas,
        SpriteFrame {
            x: 0,
            y: 0,
            width: ATLAS_WIDTH,
            height,
        },
    )
}

/// Packs each sheet of player poses into a texture of its own and appends its entry.
fn pack_sheets(
    input_dir: &Path,
    output_atlas: &Path,
    asset_roots: &[&str],
    entries: &mut Vec<AssetEntry>,
) {
    let sheets_dir = input_dir.join("sheets");
    let Ok(dirs) = fs::read_dir(&sheets_dir) else {
        println!("no sheets in {}", sheets_dir.display());
        return;
    };
    let mut dirs: Vec<PathBuf> = dirs
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    dirs.sort();

    for dir in dirs {
        let name = dir.file_name().unwrap().to_string_lossy().to_string();
        let source = source_path(asset_roots, &name);
        let sidecar = find_in_roots(asset_roots, &source);
        let Some(grid) = sidecar.as_deref().and_then(parse_sheet) else {
            eprintln!("warning: {source} is not a sprite sheet; its cells are skipped");
            continue;
        };
        let cells = read_pngs(&dir);
        let (Some(cell_width), Some(cell_height)) = (
            cells.iter().map(|(_, image)| image.width()).max(),
            cells.iter().map(|(_, image)| image.height()).max(),
        ) else {
            eprintln!("warning: no cells were rasterized for {source}");
            continue;
        };
        let (columns, rows) = (grid.columns as u32, grid.rows() as u32);
        let mut texture = RgbaImage::new(columns * cell_width, rows * cell_height);
        let mut frames = vec![
            SpriteFrame {
                x: 0,
                y: 0,
                width: cell_width,
                height: cell_height
            };
            (columns * rows) as usize
        ];
        let mut drawn = 0;
        for (cell, image) in &cells {
            let Some((row, column)) = cell
                .split_once('-')
                .and_then(|(row, column)| {
                    Some((row.parse::<u32>().ok()?, column.parse::<u32>().ok()?))
                })
                .filter(|&(row, column)| row < rows && column < columns)
            else {
                eprintln!(
                    "warning: {name} has a cell named {cell}, which is not a row and column of its grid"
                );
                continue;
            };
            let (x, y) = (column * cell_width, row * cell_height);
            image::imageops::replace(&mut texture, image, i64::from(x), i64::from(y));
            frames[(row * columns + column) as usize] = SpriteFrame {
                x,
                y,
                width: image.width(),
                height: image.height(),
            };
            drawn += 1;
        }
        let path = output_atlas.with_file_name(format!("{name}.png"));
        texture.save(&path).expect("save sheet texture");
        println!(
            "Sheet saved: {} ({}x{}, {drawn} of {} cells)",
            path.display(),
            texture.width(),
            texture.height(),
            columns * rows
        );
        entries.push(AssetEntry {
            id: name,
            kind: AssetKind::Player,
            source,
            data_tiles: None,
            frame: None,
            frames: Some(frames),
            texture: Some(path_for_manifest(&path)),
            texture_size: Some(SpriteFrame {
                x: 0,
                y: 0,
                width: texture.width(),
                height: texture.height(),
            }),
            sheet: Some(SheetLayout {
                columns,
                rows,
                facings: grid
                    .facings
                    .iter()
                    .map(|facing| (*facing).clone())
                    .collect(),
                poses: grid.poses.iter().map(|pose| (*pose).clone()).collect(),
            }),
            anchor: SpriteAnchor { x: 0.5, y: 1.0 },
            ink: Some(grid.ink().rounded()),
            color_variants: 1,
            sway: None,
        });
    }
}

/// Every PNG directly inside `dir`, by file stem, in name order.
fn read_pngs(dir: &Path) -> Vec<(String, RgbaImage)> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("read {}: {err}", dir.display()))
        .filter_map(std::result::Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "png"))
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            (name, image::open(&path).expect("open png").to_rgba8())
        })
        .collect()
}

/// The box of the image's opaque pixels, as `(min_x, min_y, max_x, max_y)`.
fn opaque_bounds(image: &RgbaImage) -> Option<(u32, u32, u32, u32)> {
    let (mut min_x, mut min_y) = (image.width(), image.height());
    let (mut max_x, mut max_y) = (0u32, 0u32);
    for y in 0..image.height() {
        for x in 0..image.width() {
            if image.get_pixel(x, y)[3] > 0 {
                min_x = min_x.min(x);
                min_y = min_y.min(y);
                max_x = max_x.max(x);
                max_y = max_y.max(y);
            }
        }
    }
    (min_x <= max_x && min_y <= max_y).then(|| (min_x, min_y, max_x + 1, max_y + 1))
}

/// The image with its fully transparent border cut off, or the image itself if it is empty.
fn trim(image: &RgbaImage) -> RgbaImage {
    let Some((min_x, min_y, max_x, max_y)) = opaque_bounds(image) else {
        return image.clone();
    };
    image::imageops::crop_imm(image, min_x, min_y, max_x - min_x, max_y - min_y).to_image()
}

/// Cuts the stacked `atlas` into its pages and saves them beside `output`, each with room for its normals.
fn save_pages(atlas: &RgbaImage, height: u32, output: &Path) {
    let name = path_for_manifest(output);
    for page in 0..atlas_page_count(height) {
        let rows = atlas_page_rows(height, page);
        let mut image = RgbaImage::new(ATLAS_WIDTH, atlas_page_height(rows));
        let from = page * ATLAS_PAGE_ROWS;
        let kept = rows.min(atlas.height().saturating_sub(from));
        let colour = image::imageops::crop_imm(atlas, 0, from, ATLAS_WIDTH, kept).to_image();
        image::imageops::replace(&mut image, &colour, 0, 0);
        let path = output.with_file_name(
            Path::new(&atlas_page_path(&name, page))
                .file_name()
                .expect("page file name"),
        );
        image.save(&path).expect("save atlas page");
        println!(
            "Atlas page saved: {} ({}x{})",
            path.display(),
            image.width(),
            image.height()
        );
    }
}

/// Where each sprite goes in an atlas [`ATLAS_WIDTH`] wide: along a shelf, and never across a page.
fn shelve(sizes: impl Iterator<Item = (u32, u32)>) -> Vec<(u32, u32)> {
    let (mut x, mut y, mut shelf, mut page_end) = (PADDING, PADDING, 0, ATLAS_PAGE_ROWS);
    sizes
        .map(|(width, height)| {
            if x + width + PADDING > ATLAS_WIDTH {
                x = PADDING;
                y += shelf + PADDING;
                shelf = 0;
            }
            if y + shelf.max(height) + PADDING > page_end {
                assert!(
                    height + 2 * PADDING <= ATLAS_PAGE_ROWS,
                    "a {width}x{height} sprite does not fit an atlas page"
                );
                x = PADDING;
                y = page_end + PADDING;
                shelf = 0;
                page_end += ATLAS_PAGE_ROWS;
            }
            let place = (x, y);
            x += width + PADDING;
            shelf = shelf.max(height);
            place
        })
        .collect()
}

/// What `rasterize.py` appends to the name of an asset's `reflection.png`: what the water shows.
const REFLECTION_SUFFIX: &str = "-reflection";

/// A reflection is rendered on its asset's canvas, the model turned over and standing on the same footing.
fn hang_below(ink: InkBox, source: &str, tiles: Option<&str>) -> InkBox {
    if !source.ends_with(&format!("{REFLECTION_SUFFIX}.png")) {
        return ink;
    }
    let (_, _, high) = iso::assets::tile_counts(tiles);
    InkBox {
        y: ink.y
            + f64::from(high) * iso::assets::TEMPLATE_BLOCK_HEIGHT
                / iso::assets::TEMPLATE_TILE_WIDTH,
        ..ink
    }
}

/// The asset source path a rasterized file's name came.
fn source_path(asset_roots: &[&str], name: &str) -> String {
    let mut parts = name.splitn(2, '_');
    let directory = parts.next().unwrap_or(name);
    let stem = match parts.next() {
        Some(file) if !file.is_empty() => format!("/assets/{directory}/{file}"),
        _ => format!("/assets/{directory}"),
    };
    let png = format!("{stem}.png");
    let (folder, file) = match stem.strip_suffix(REFLECTION_SUFFIX) {
        Some(folder) => (folder, "reflection"),
        None => (stem.as_str(), "sprite"),
    };
    if asset_roots
        .iter()
        .any(|root| Path::new(&format!("{root}{folder}/{file}.png")).exists())
    {
        png
    } else {
        format!("{stem}.json")
    }
}

/// The `data-tiles` of a raster asset: from the `data.json` in its folder, or `None` for a plain 1x1x1 asset.
fn raster_tiles(asset_roots: &[&str], source: &str) -> Option<String> {
    let stem = source.strip_suffix(".png")?;
    let stem = stem.strip_suffix(REFLECTION_SUFFIX).unwrap_or(stem);
    for root in asset_roots {
        if let Ok(json) = fs::read_to_string(format!("{root}{stem}/data.json"))
            && let Some(tiles) = iso::assets::sidecar_tiles(&json)
        {
            return Some(tiles.to_owned());
        }
    }
    None
}

/// The sheet declaration for a sprite sheet, from the first root that holds it, if any.
fn find_in_roots(asset_roots: &[&str], source: &str) -> Option<String> {
    asset_roots
        .iter()
        .map(|root| fs::read_to_string(format!("{root}{source}")))
        .find_map(Result::ok)
}

/// A written file's path as the manifest records it: relative to the client root, with forward slashes.
fn path_for_manifest(path: &Path) -> String {
    path.components()
        .map(|component| component.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
#[path = "pack_atlas.test.rs"]
mod tests;
