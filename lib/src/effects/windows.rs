//! The lit windows and doors of the buildings, which give light at night: the pane itself in
//! warm light and a soft square bloom round it on the wall, and a short straight patch of light on
//! the ground in front. All of it is drawn over the graded scene so the night tint does not dim it;
//! the patch is marked so that what stands in front of it in the scene hides it
//! (see [`crate::assets::sprites::hide_behind_scene`]).

use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};
use iso::windows::Opening;

use crate::assets::sprites::{GlowQuad, SpriteDraw, ground_key};
use crate::effects::fire::{FireSpot, colour, sort_key};
use crate::lighting::shadow_view::GROUND_SHADOW_LAYER;

/// The tone of the pane and of the bloom round it, as `0xRRGGBB`.
const PANE_TONE: u32 = 0xffc25a;
/// The tone of the light on the ground.
const SPILL_TONE: u32 = 0xff9f3c;
/// How opaque the pane is at night.
const PANE_ALPHA: f32 = 0.9;
/// The bloom round the pane: `(how far it reaches, as a share of the pane's size, alpha at the pane's edge)`.
const BLOOM: [(f64, f32); 2] = [(0.55, 0.55), (1.8, 0.26)];
/// How far the patch reaches over the ground, as a share of the pane's height on screen: always
/// shorter than the door or the window it comes from.
const REACH_SHARE: f64 = 0.7;
/// How wide the patch is at the wall and at its far end, as multiples of the pane's width.
const SPILL_NEAR: f64 = 1.5;
const SPILL_FAR: f64 = 2.4;
/// How strong a door's patch is at the wall, and a window's.
const DOOR_STRENGTH: f32 = 0.6;
const WINDOW_STRENGTH: f32 = 0.3;
/// The patch is cut in this many strips across and rows along, so its sides fade a little and what
/// covers part of it can hide just that part.
const COLUMNS: usize = 6;
const ROWS: usize = 3;

/// A lit opening of a building standing on `spot`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowGlow {
    pub spot: FireSpot,
    pub window: Opening,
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

/// Queues the light of every opening in `glows` for the emissive pass, `night` of the way into
/// the night (nothing by day).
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
        emissive.push(SpriteDraw::glow(
            sort_key(&glow.spot, projection),
            wall_light(glow, &frame, night),
            colour(PANE_TONE, 1.0),
        ));
        let (key, quads) = ground_light(glow, &frame, night);
        emissive.push(SpriteDraw::glow(key, quads, colour(SPILL_TONE, 1.0)).hidden_by_scene());
    }
}

/// The direction along the wall, on the grid, perpendicular to the way out.
fn across(out: GridPoint) -> GridPoint {
    GridPoint {
        x: out.y.abs(),
        y: out.x.abs(),
    }
}

/// The pane, grown by `grow` times its own size each way, as four corners on the wall. A door stands
/// on the ground, so its light never grows below its foot.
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

/// The pane in light, with a bloom of straight-edged rings that fade away round it.
fn wall_light(glow: &WindowGlow, frame: &Frame, night: f32) -> Vec<GlowQuad> {
    let core = pane(glow, frame, 0.0);
    let mut quads = vec![GlowQuad {
        corners: core,
        alphas: [PANE_ALPHA * night; 4],
    }];
    for (reach, alpha) in BLOOM {
        let outer = pane(glow, frame, reach);
        for side in 0..4 {
            let next = (side + 1) % 4;
            quads.push(GlowQuad {
                corners: [outer[side], outer[next], core[next], core[side]],
                alphas: [0.0, 0.0, alpha * night, alpha * night],
            });
        }
    }
    quads
}

/// The patch of light on the ground in front of the opening: straight edges, bright at the wall and
/// gone at its far end, shorter than the pane is tall. Its key puts it on the ground of the cell it
/// ends in, so what stands in front of it covers it.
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
    // A column along the ground is longer on screen than a block is tall.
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
    let fade = |index: usize| {
        if index == 0 || index == COLUMNS {
            0.2
        } else {
            1.0
        }
    };
    let mut quads = Vec::with_capacity(COLUMNS * ROWS);
    for column in 0..COLUMNS {
        let left = column as f64 / COLUMNS as f64;
        let right = (column + 1) as f64 / COLUMNS as f64;
        for row in 0..ROWS {
            let (top, bottom) = (row as f64 / ROWS as f64, (row + 1) as f64 / ROWS as f64);
            let along_wall = |from: f64, share: f64| {
                let distance = reach * from;
                edge(distance, near + (far - near) * from, share)
            };
            // Strongest at the wall, none at the far end, a little less at each side.
            let level =
                |from: f64, index: usize| strength * fade(index) * (1.0 - from as f32) * night;
            quads.push(GlowQuad {
                corners: [
                    along_wall(top, left),
                    along_wall(top, right),
                    along_wall(bottom, right),
                    along_wall(bottom, left),
                ],
                alphas: [
                    level(top, column),
                    level(top, column + 1),
                    level(bottom, column + 1),
                    level(bottom, column),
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
