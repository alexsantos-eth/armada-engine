//! The bounding box of an asset's artwork, measured from its opaque pixels, and the template units
//! every asset is drawn in.

/// Width of one tile in the template's own units.
pub const TEMPLATE_TILE_WIDTH: f64 = 1024.0;

/// Screen position of the anchor cell's ground centre in the template's own units.
pub const TEMPLATE_ANCHOR: (f64, f64) = (512.0, 256.0);

/// Height of one block's body in the template's own units: how far one elevation step rises.
pub const TEMPLATE_BLOCK_HEIGHT: f64 = 341.0;

/// How far one cell along either axis moves *down* the screen, in tile widths: a quarter.
const ROW: f64 = 0.25;

/// How far one cell along either axis moves *across* the screen, in tile widths.
const HALF_TILE: f64 = 0.5;

/// How far one elevation step rises on screen, for artwork drawn to this template.
pub fn elevation_step(tile_width: f64) -> f64 {
    tile_width * TEMPLATE_BLOCK_HEIGHT / TEMPLATE_TILE_WIDTH
}

/// The artwork's bounding box, in tile widths, relative to the anchor cell's ground centre.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct InkBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl InkBox {
    /// The box rounded to six decimals of a tile width, for writing into the manifest.
    pub fn rounded(self) -> Self {
        let place = |value: f64| (value * 1e6).round() / 1e6;
        Self {
            x: place(self.x),
            y: place(self.y),
            width: place(self.width),
            height: place(self.height),
        }
    }

    /// The same drawing scaled about the ground it stands on, so that it stays on its spot.
    pub fn scaled(self, by: f64) -> Self {
        Self {
            x: self.x * by,
            y: self.y * by,
            width: self.width * by,
            height: self.height * by,
        }
    }
}

/// One measured box, in the template's own units, as the manifest records it: relative to the
/// anchor cell's ground centre, and shifted back along the footprint so that a multi-cell
/// asset is placed from the cell it is anchored to.
fn ink_box(left: f64, top: f64, width: f64, height: f64, footprint: (i32, bool)) -> InkBox {
    let (run, along_drawing_x) = footprint;
    let steps = f64::from(run - 1);
    let sideways = if along_drawing_x { -steps } else { steps } * HALF_TILE;
    InkBox {
        x: (left - TEMPLATE_ANCHOR.0) / TEMPLATE_TILE_WIDTH + sideways,
        y: (top - TEMPLATE_ANCHOR.1) / TEMPLATE_TILE_WIDTH - steps * ROW,
        width: width / TEMPLATE_TILE_WIDTH,
        height: height / TEMPLATE_TILE_WIDTH,
    }
}

/// The footprint declared by an asset's `data.json`, `"3x1x5"`: cells along x, cells along y
/// and blocks tall. A PNG has no room for it, so it sits in the sidecar beside the image.
pub fn sidecar_tiles(json: &str) -> Option<&str> {
    let tiles = json.split("\"tiles\"").nth(1)?.split('"').nth(1)?;
    (!tiles.is_empty()).then_some(tiles)
}

/// The template canvas `tiles` implies, as `(x, y, width, height)` in the template's own units: the
/// canvas `artifacts/vox/clay/vox_render.py` draws an asset of that footprint on, so that its
/// pixels map back to the template by it.
/// Assets that reach below the ground plane (the pier) are not described by it.
pub fn template_canvas(tiles: Option<&str>) -> (f64, f64, f64, f64) {
    let (along, across, high) = tile_counts(tiles);
    let half_tile = TEMPLATE_TILE_WIDTH / 2.0;
    (
        TEMPLATE_ANCHOR.0 - half_tile * f64::from(across),
        -TEMPLATE_BLOCK_HEIGHT * f64::from(high),
        half_tile * f64::from(along + across),
        half_tile / 2.0 * f64::from(along + across) + TEMPLATE_BLOCK_HEIGHT * f64::from(high),
    )
}

/// The artwork's bounding box, from the opaque pixels of an asset drawn on its template canvas.
///
/// `canvas` is the size in pixels of the whole template canvas the image was drawn on, and
/// `bounds` the box of its opaque pixels as `(min_x, min_y, max_x, max_y)`, the maxima being
/// one past the last opaque row and column. The box is in tile widths, relative to the anchor.
pub fn measure_ink(
    canvas: (u32, u32),
    bounds: (u32, u32, u32, u32),
    tiles: Option<&str>,
) -> Option<InkBox> {
    let (min_x, min_y, max_x, max_y) = bounds;
    if canvas.0 == 0 || canvas.1 == 0 || min_x >= max_x || min_y >= max_y {
        return None;
    }
    // Reflections are drawn to hang from the waterline, not to fill a block: their anchor is
    // the top edge of the artwork, and they ignore the 1x1x1 template the map uses. Their
    // sidecar declares `"tiles": "reflection"`, and their ink box is measured from the raw
    // opaque bounds with the anchor at (TEMPLATE_ANCHOR.1, y) on the artwork's own view box.
    if tiles == Some("reflection") {
        let scale = f64::from(canvas.0) / TEMPLATE_TILE_WIDTH;
        let to_px = |value: f64| value / scale;
        return Some(InkBox {
            x: (to_px(f64::from(min_x)) - TEMPLATE_ANCHOR.0) / TEMPLATE_TILE_WIDTH,
            y: (to_px(f64::from(min_y)) - TEMPLATE_ANCHOR.1) / TEMPLATE_TILE_WIDTH,
            width: to_px(f64::from(max_x - min_x)) / TEMPLATE_TILE_WIDTH,
            height: to_px(f64::from(max_y - min_y)) / TEMPLATE_TILE_WIDTH,
        });
    }
    let (view_x, view_y, view_width, view_height) = template_canvas(tiles);
    let across = view_width / f64::from(canvas.0);
    let down = view_height / f64::from(canvas.1);
    let left = view_x + f64::from(min_x) * across;
    let top = view_y + f64::from(min_y) * down;
    Some(ink_box(
        left,
        top,
        f64::from(max_x - min_x) * across,
        f64::from(max_y - min_y) * down,
        footprint_of(tiles),
    ))
}

/// How far the footprint runs from its anchor, and along which of the drawing's axes.
fn footprint_of(tiles: Option<&str>) -> (i32, bool) {
    let (along, across, _) = tile_counts(tiles);
    if along >= across {
        (along, true)
    } else {
        (across, false)
    }
}

/// The three counts of a footprint string, each at least one: cells along the drawing's x
/// axis, cells along its y axis, and blocks tall.
fn tile_counts(tiles: Option<&str>) -> (i32, i32, i32) {
    let Some(tiles) = tiles else {
        return (1, 1, 1);
    };
    let mut counts = tiles.split('x').map(str::parse::<i32>);
    let mut next = || counts.next().and_then(Result::ok).unwrap_or(1).max(1);
    (next(), next(), next())
}

#[cfg(test)]
#[path = "ink.test.rs"]
mod tests;
