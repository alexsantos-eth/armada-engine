//! The lit windows and doors of the buildings, which give light at night: the pane itself in
//! warm light, a soft square bloom round it on the wall, and a straight patch of light thrown on
//! the ground in front. Drawn over the graded scene so the night tint does not dim them.

use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};
use iso::windows::Opening;

use crate::assets::sprites::{GlowQuad, SpriteDraw};
use crate::effects::fire::{FireSpot, colour, sort_key};

/// The tone of the pane and of the bloom round it, as `0xRRGGBB`.
const PANE_TONE: u32 = 0xffc25a;
/// The tone of the light on the ground.
const SPILL_TONE: u32 = 0xff9f3c;
/// How opaque the pane is at night.
const PANE_ALPHA: f32 = 0.9;
/// The bloom round the pane: `(how far it reaches, as a share of the pane's size, alpha at the pane's edge)`.
const BLOOM: [(f64, f32); 2] = [(0.55, 0.55), (1.8, 0.26)];
/// The patch of light on the ground: how far it reaches, how wide it is where it leaves the wall
/// and at its far end (all in columns) and how strong it is at the wall.
struct Spill {
    reach: f64,
    near: f64,
    far: f64,
    strength: f32,
}

const DOOR_SPILL: Spill = Spill {
    reach: 1.3,
    near: 0.4,
    far: 1.0,
    strength: 0.5,
};
const WINDOW_SPILL: Spill = Spill {
    reach: 0.7,
    near: 0.24,
    far: 0.6,
    strength: 0.24,
};
/// The patch is cut in this many strips across, so its sides fade a little.
const STRIPS: usize = 3;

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
        let key = sort_key(&glow.spot, projection);
        emissive.push(SpriteDraw::glow(
            key,
            wall_light(glow, &frame, night),
            colour(PANE_TONE, 1.0),
        ));
        emissive.push(SpriteDraw::glow(
            key,
            ground_light(glow, &frame, night),
            colour(SPILL_TONE, 1.0),
        ));
    }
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
    let corner = |side: f64, up: f64| {
        frame.at(
            centre.0 + along.x * half_width * side,
            centre.1 + along.y * half_width * side,
            centre.2 + half_tall * up,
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
/// gone at its far end.
fn ground_light(glow: &WindowGlow, frame: &Frame, night: f32) -> Vec<GlowQuad> {
    let opening = &glow.window;
    let along = across(opening.out);
    let spill = if opening.door {
        DOOR_SPILL
    } else {
        WINDOW_SPILL
    };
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
        if index == 0 || index == STRIPS {
            0.2
        } else {
            1.0
        }
    };
    (0..STRIPS)
        .map(|strip| {
            let (left, right) = (
                strip as f64 / STRIPS as f64,
                (strip + 1) as f64 / STRIPS as f64,
            );
            GlowQuad {
                corners: [
                    edge(0.0, spill.near, left),
                    edge(0.0, spill.near, right),
                    edge(spill.reach, spill.far, right),
                    edge(spill.reach, spill.far, left),
                ],
                alphas: [
                    spill.strength * fade(strip) * night,
                    spill.strength * fade(strip + 1) * night,
                    0.0,
                    0.0,
                ],
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "windows.test.rs"]
mod tests;
