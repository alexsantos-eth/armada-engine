use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};
use iso::windows::Opening;

use super::*;
use crate::assets::sprites::DrawKind;
use crate::lighting::shadow_view::GROUND_SHADOW_LAYER;

fn glow(door: bool) -> WindowGlow {
    WindowGlow {
        spot: FireSpot {
            x: 3.0,
            y: 4.0,
            ground: 1.0,
            light: 0.0,
            steady: true,
            cold: false,
        },
        own: None,
        window: Opening {
            at: GridPoint { x: -0.3, y: 0.0 },
            height: 0.4,
            width: 0.08,
            tall: 0.14,
            out: GridPoint { x: 0.0, y: -1.0 },
            door,
        },
    }
}

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

/// The light of the openings: `(wall draws, ground draws)`.
fn lit(glows: &[WindowGlow], night: f32) -> (Vec<SpriteDraw>, Vec<SpriteDraw>) {
    let mut out = Vec::new();
    collect(glows, projection(), &mut out, night);
    let (ground, wall): (Vec<_>, Vec<_>) = out
        .into_iter()
        .partition(|draw| draw.key.layer == GROUND_SHADOW_LAYER);
    (wall, ground)
}

fn quads(draw: &SpriteDraw) -> &[GlowQuad] {
    match &draw.kind {
        DrawKind::Glow { quads, .. } => quads,
        _ => panic!("a glow draw"),
    }
}

#[test]
fn nothing_glows_by_day() {
    let (wall, ground) = lit(&[glow(true)], 0.0);
    assert!(wall.is_empty() && ground.is_empty());
}

#[test]
fn an_opening_lights_its_wall_and_the_ground_at_night() {
    let (wall, ground) = lit(&[glow(false)], 1.0);
    assert_eq!((wall.len(), ground.len()), (2, 1));
    assert_eq!(
        quads(&wall[0]).len(),
        BLOOM_LAYERS * BLOOM_CELLS * BLOOM_CELLS
    );
    assert_eq!(quads(&wall[1]).len(), 4);
    assert_eq!(quads(&ground[0]).len(), COLUMNS * ROWS);
}

#[test]
fn the_pane_keeps_straight_edges() {
    let (wall, _) = lit(&[glow(true)], 1.0);
    let [a, b, c, d] = quads(&wall[0])[0].corners;
    // A parallelogram on the wall: opposite sides are equal and parallel.
    assert!((a.0 - b.0 - (d.0 - c.0)).abs() < 1e-9);
    assert!((a.1 - b.1 - (d.1 - c.1)).abs() < 1e-9);
}

#[test]
fn a_door_throws_more_light_than_a_window() {
    let (_, door) = lit(&[glow(true)], 1.0);
    let (_, window) = lit(&[glow(false)], 1.0);
    assert!(quads(&door[0])[2 * ROWS].alphas[0] > quads(&window[0])[2 * ROWS].alphas[0]);
}

#[test]
fn the_light_on_the_ground_fades_out_at_its_far_end() {
    let (_, ground) = lit(&[glow(true)], 1.0);
    let near = quads(&ground[0])[2 * ROWS];
    let far = quads(&ground[0])[2 * ROWS + ROWS - 1];
    assert!(near.alphas[0] > 0.0);
    assert_eq!(far.alphas[2], 0.0);
    assert_eq!(far.alphas[3], 0.0);
}

#[test]
fn the_patch_is_shorter_than_the_pane_is_tall() {
    let (_, ground) = lit(&[glow(true)], 1.0);
    let column = &quads(&ground[0])[2 * ROWS..3 * ROWS];
    let (first, last) = (column[0].corners[1], column[ROWS - 1].corners[2]);
    let length = (last.0 - first.0).hypot(last.1 - first.1);
    assert!(length > 0.0 && length < 0.14 * 16.0);
}

#[test]
fn the_patch_lies_flat_on_the_ground() {
    // The middle of its near edge is at the foot of the wall, at the height of the ground there
    // (one block of ground under the building): not up on the wall.
    let (_, ground) = lit(&[glow(false)], 1.0);
    let (first, last) = (
        quads(&ground[0])[0],
        quads(&ground[0])[(COLUMNS - 1) * ROWS],
    );
    let middle = (
        (first.corners[0].0 + last.corners[1].0) / 2.0,
        (first.corners[0].1 + last.corners[1].1) / 2.0,
    );
    let foot = project_grid_point(
        GridPoint {
            x: 3.0 - 0.3,
            y: 4.0,
        },
        projection(),
    );
    assert!((middle.0 - foot.x).abs() < 1e-6);
    assert!((middle.1 - (foot.y - 16.0)).abs() < 1e-6);
}

#[test]
fn dusk_dims_the_light() {
    let (dusk, _) = lit(&[glow(true)], 0.4);
    let (night, _) = lit(&[glow(true)], 1.0);
    assert!(quads(&dusk[0])[0].alphas[0] < quads(&night[0])[0].alphas[0]);
}

#[test]
fn a_doors_light_does_not_grow_below_its_foot() {
    let glow = glow(true);
    let frame = Frame {
        projection: projection(),
        box_height: 16.0,
    };
    let (core, grown) = (pane(&glow, &frame, 0.0), pane(&glow, &frame, 0.5));
    // The bottom edge of the grown pane is the core's own, on the same line along the wall.
    let line = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    };
    assert!(line(core[3], core[2], grown[3]).abs() < 1e-6);
    assert!(line(core[3], core[2], grown[2]).abs() < 1e-6);
    let window = WindowGlow {
        window: Opening {
            door: false,
            ..glow.window
        },
        ..glow
    };
    let grown = pane(&window, &frame, 0.5);
    assert!(line(core[3], core[2], grown[3]).abs() > 1e-6);
}

#[test]
fn the_wall_light_and_the_patch_are_marked_to_hide_behind_the_scene() {
    let (wall, ground) = lit(&[glow(true)], 1.0);
    assert_eq!((wall.len(), ground.len()), (2, 1));
    for draw in wall.iter().chain(&ground) {
        assert!(matches!(
            draw.kind,
            DrawKind::Glow {
                hidden_by_scene: Some(_),
                ..
            }
        ));
    }
}

#[test]
fn the_bloom_grows_from_the_shape_of_the_pane() {
    // Every layer is a square of its own, each a little bigger than the last, all lit the same.
    let (wall, _) = lit(&[glow(false)], 1.0);
    let quads = quads(&wall[0]);
    let cells = BLOOM_CELLS * BLOOM_CELLS;
    let layer = |n: usize| &quads[n * cells..(n + 1) * cells];
    let width = |n: usize| {
        let cells = layer(n);
        let (low, high) = cells
            .iter()
            .flat_map(|q| q.corners)
            .fold((f64::MAX, f64::MIN), |(low, high), c| {
                (low.min(c.0), high.max(c.0))
            });
        high - low
    };
    assert!(width(0) > width(1) && width(1) > width(BLOOM_LAYERS - 1));
    assert!(
        quads
            .iter()
            .take(BLOOM_LAYERS * cells)
            .all(|q| q.alphas.iter().all(|a| (*a - BLOOM_ALPHA).abs() < 1e-6))
    );
}

#[test]
fn a_lit_window_throws_light_the_way_it_looks_and_only_at_night() {
    let glows = [glow(true), glow(false)];
    assert!(pane_lights(&glows, projection(), 0.0).is_empty());

    let lights = pane_lights(&glows, projection(), 1.0);

    assert_eq!(lights.len(), 2);
    assert!(lights[0].lamp.intensity > lights[1].lamp.intensity);
    assert!(lights[0].lamp.radius > lights[1].lamp.radius);
    let ahead = project_grid_point(GridPoint { x: 2.7, y: 3.0 }, projection());
    let root = project_grid_point(GridPoint { x: 2.7, y: 4.0 }, projection());
    let out = lights[0].out;
    assert!((out.length() - 1.0).abs() < 1e-5);
    assert_eq!(out.x > 0.0, ahead.x > root.x);
    assert_eq!(out.y > 0.0, ahead.y > root.y);
}
