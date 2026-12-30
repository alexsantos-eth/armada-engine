use iso::assets::SpriteFrame;
use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};
use iso::windows::Opening;

use crate::assets::sprites::{GlowQuad, SpriteDraw, ground_key};
use crate::effects::fire::{FireSpot, colour, sort_key};
use crate::lighting::fire_light::{FireLight, NIGHT_RESPONSE};
use crate::lighting::shadow_view::GROUND_SHADOW_LAYER;
use crate::rendering::fire_map::PaneLight;

/// The tone of the pane, and of the bloom round it, as `0xRRGGBB`: the bloom is the more orange.
const PANE_TONE: u32 = 0xffc25a;
const BLOOM_TONE: u32 = 0xff9a2e;
/// The tone of the light on the ground.
const SPILL_TONE: u32 = 0xff9f3c;
/// How opaque the pane is at night.
const PANE_ALPHA: f32 = 0.9;
/// The bloom round the pane is a stack of this many nested squares, each a little bigger than the last.
const BLOOM_LAYERS: usize = 16;
/// How far the biggest square reaches past the pane, as a share of the pane's size.
const BLOOM_REACH: f64 = 1.1;
/// How opaque each square is.
const BLOOM_ALPHA: f32 = 0.03;
/// Each square is cut in this many cells a side, so what covers part of it hides only that part.
const BLOOM_CELLS: usize = 2;
/// How far the patch reaches over the ground, as a share of the pane's height on screen.
const REACH_SHARE: f64 = 0.95;
/// How wide the patch is at the wall and at its far end, as multiples of the pane's width.
const SPILL_NEAR: f64 = 1.5;
const SPILL_FAR: f64 = 3.0;
/// How strong a door's patch is at the wall, and a window's.
const DOOR_STRENGTH: f32 = 0.6;
const WINDOW_STRENGTH: f32 = 0.3;
/// The patch is cut in this many strips across and rows along, so its sides fade a little.
const COLUMNS: usize = 8;
const ROWS: usize = 6;

/// How far the light of a door and of a window reaches what stands in front, in tiles.
const DOOR_REACH: f32 = 2.1;
const WINDOW_REACH: f32 = 1.6;
/// How strong that light is next to a campfire's.
const DOOR_LIGHT: f32 = 1.0;
const WINDOW_LIGHT: f32 = 0.8;

/// A lit opening of a building standing on `spot`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowGlow {
    pub spot: FireSpot,
    pub window: Opening,
    /// The frame of the building's own artwork, which never hides its own windows.
    pub own: Option<SpriteFrame>,
}

/// Where points on the wall or the ground of one opening land on screen.
struct Frame {
    projection: ProjectionConfig,
    box_height: f64,
}

impl Frame {
    fn at(&self, x: f64, y: f64, blocks: f64) -> (f64, f64) {
        let screen = project_grid_point(GridPoint { x, y }, self.projection);
        (screen.x, screen.y - blocks * self.box_height)
    }
}

/// Queues the light of every opening in `glows` for the emissive pass, `night` of the way into the night.
pub fn collect(
    glows: &[WindowGlow],
    projection: ProjectionConfig,
    emissive: &mut Vec<SpriteDraw>,
    night: f32,
) {
    let night = night.clamp(0.0, 1.0);
    if night <= 0.0 {
        return;
    }
    let frame = Frame {
        projection,
        box_height: projection.elevation_step.unwrap_or(projection.tile_height),
    };
    for glow in glows {
        let key = sort_key(&glow.spot, projection);
        let (bloom, pane) = wall_light(glow, &frame, night);
        for (quads, tone) in [(bloom, BLOOM_TONE), (pane, PANE_TONE)] {
            emissive
                .push(SpriteDraw::glow(key, quads, colour(tone, 1.0)).hidden_by_scene(glow.own));
        }
        let (key, quads) = ground_light(glow, &frame, night);
        emissive.push(
            SpriteDraw::glow(key, quads, colour(SPILL_TONE, 1.0))
                .on_surface(glow.spot.ground)
                .hidden_by_scene(glow.own),
        );
    }
}

/// The light the openings in `glows` throw on what stands in front, `night` of the way into the night.
pub fn pane_lights(
    glows: &[WindowGlow],
    projection: ProjectionConfig,
    night: f32,
) -> Vec<PaneLight> {
    let night = night.clamp(0.0, 1.0);
    if night <= 0.0 {
        return Vec::new();
    }
    let frame = Frame {
        projection,
        box_height: projection.elevation_step.unwrap_or(projection.tile_height),
    };
    glows
        .iter()
        .map(|glow| {
            let opening = &glow.window;
            let root = (glow.spot.x + opening.at.x, glow.spot.y + opening.at.y);
            let from = frame.at(root.0, root.1, glow.spot.ground + opening.tall / 2.0);
            let ahead = frame.at(
                root.0 + opening.out.x,
                root.1 + opening.out.y,
                glow.spot.ground + opening.tall / 2.0,
            );
            let out = macroquad::prelude::vec2(
                ((ahead.0 - from.0) / projection.tile_width) as f32,
                ((ahead.1 - from.1) / projection.tile_height) as f32,
            );
            let (reach, light) = if opening.door {
                (DOOR_REACH, DOOR_LIGHT)
            } else {
                (WINDOW_REACH, WINDOW_LIGHT)
            };
            PaneLight {
                lamp: FireLight {
                    x: from.0 as f32,
                    y: from.1 as f32,
                    intensity: NIGHT_RESPONSE * light * night,
                    radius: reach,
                    cold: false,
                },
                out: out.normalize_or_zero(),
            }
        })
        .collect()
}

/// The direction along the wall, on the grid, perpendicular to the way out.
fn across(out: GridPoint) -> GridPoint {
    GridPoint {
        x: out.y.abs(),
        y: out.x.abs(),
    }
}

/// The pane, grown by `grow` times its own size each way, as four corners on the wall.
fn pane(glow: &WindowGlow, frame: &Frame, grow: f64) -> [(f64, f64); 4] {
    let opening = &glow.window;
    let along = across(opening.out);
    let half_width = opening.width / 2.0 * (1.0 + 2.0 * grow);
    let half_tall = opening.tall / 2.0 * (1.0 + 2.0 * grow);
    let centre = (
        glow.spot.x + opening.at.x,
        glow.spot.y + opening.at.y,
        glow.spot.ground + opening.height,
    );
    let foot = if opening.door {
        opening.tall / 2.0
    } else {
        half_tall
    };
    let corner = |side: f64, up: f64| {
        let reach = if up > 0.0 { half_tall } else { foot };
        frame.at(
            centre.0 + along.x * half_width * side,
            centre.1 + along.y * half_width * side,
            centre.2 + reach * up,
        )
    };
    [
        corner(-1.0, 1.0),
        corner(1.0, 1.0),
        corner(1.0, -1.0),
        corner(-1.0, -1.0),
    ]
}

/// A quad cut into `cells` by `cells` cells, every corner lit `alpha`.
fn lattice(corners: [(f64, f64); 4], cells: usize, alpha: f32) -> Vec<GlowQuad> {
    let at = |across: f64, down: f64| {
        let top = (
            corners[0].0 + (corners[1].0 - corners[0].0) * across,
            corners[0].1 + (corners[1].1 - corners[0].1) * across,
        );
        let bottom = (
            corners[3].0 + (corners[2].0 - corners[3].0) * across,
            corners[3].1 + (corners[2].1 - corners[3].1) * across,
        );
        (
            top.0 + (bottom.0 - top.0) * down,
            top.1 + (bottom.1 - top.1) * down,
        )
    };
    let step = 1.0 / cells as f64;
    let mut quads = Vec::with_capacity(cells * cells);
    for row in 0..cells {
        for column in 0..cells {
            let (left, top) = (column as f64 * step, row as f64 * step);
            quads.push(GlowQuad {
                corners: [
                    at(left, top),
                    at(left + step, top),
                    at(left + step, top + step),
                    at(left, top + step),
                ],
                alphas: [alpha; 4],
            });
        }
    }
    quads
}

/// The pane in light and the bloom round it: nested squares that grow from the pane's own shape.
fn wall_light(glow: &WindowGlow, frame: &Frame, night: f32) -> (Vec<GlowQuad>, Vec<GlowQuad>) {
    let mut bloom = Vec::new();
    for layer in (1..=BLOOM_LAYERS).rev() {
        let grow = BLOOM_REACH * layer as f64 / BLOOM_LAYERS as f64;
        bloom.extend(lattice(
            pane(glow, frame, grow),
            BLOOM_CELLS,
            BLOOM_ALPHA * night,
        ));
    }
    (
        bloom,
        lattice(pane(glow, frame, 0.0), 2, PANE_ALPHA * night),
    )
}

/// The patch of light on the ground in front of the opening: straight edges, bright at the wall.
fn ground_light(
    glow: &WindowGlow,
    frame: &Frame,
    night: f32,
) -> (iso::scene_order::DrawKey, Vec<GlowQuad>) {
    let opening = &glow.window;
    let along = across(opening.out);
    let strength = if opening.door {
        DOOR_STRENGTH
    } else {
        WINDOW_STRENGTH
    };
    let step = (frame.projection.tile_width / 2.0).hypot(frame.projection.tile_height / 2.0);
    let reach = REACH_SHARE * opening.tall * frame.box_height / step;
    let (near, far) = (opening.width * SPILL_NEAR, opening.width * SPILL_FAR);
    let root = (glow.spot.x + opening.at.x, glow.spot.y + opening.at.y);
    let ground = glow.spot.ground;
    let edge = |distance: f64, width: f64, share: f64| {
        let side = (share - 0.5) * width;
        frame.at(
            root.0 + opening.out.x * distance + along.x * side,
            root.1 + opening.out.y * distance + along.y * side,
            ground,
        )
    };
    let mut quads = Vec::with_capacity(COLUMNS * ROWS);
    let level = |from: f64, share: f64| {
        let along = 1.0 - from * from * (3.0 - 2.0 * from);
        let sides = (std::f64::consts::PI * share).sin().max(0.0).powf(0.7);
        strength * (along * sides) as f32 * night
    };
    for column in 0..COLUMNS {
        let left = column as f64 / COLUMNS as f64;
        let right = (column + 1) as f64 / COLUMNS as f64;
        for row in 0..ROWS {
            let (top, bottom) = (row as f64 / ROWS as f64, (row + 1) as f64 / ROWS as f64);
            let point =
                |from: f64, share: f64| edge(reach * from, near + (far - near) * from, share);
            quads.push(GlowQuad {
                corners: [
                    point(top, left),
                    point(top, right),
                    point(bottom, right),
                    point(bottom, left),
                ],
                alphas: [
                    level(top, left),
                    level(top, right),
                    level(bottom, right),
                    level(bottom, left),
                ],
            });
        }
    }
    let end = (
        root.0 + opening.out.x * reach,
        root.1 + opening.out.y * reach,
    );
    let key = ground_key(
        end.0.floor() + 0.5,
        end.1.floor() + 0.5,
        ground,
        GROUND_SHADOW_LAYER,
        frame.projection.tile_height,
    );
    (key, quads)
}

#[cfg(test)]
#[path = "windows.test.rs"]
mod tests;
