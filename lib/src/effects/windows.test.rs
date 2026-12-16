use iso::projection::{GridPoint, ProjectionConfig};
use iso::windows::Opening;

use super::*;
use crate::assets::sprites::DrawKind;

fn glow(door: bool) -> WindowGlow {
    WindowGlow {
        spot: FireSpot {
            x: 3.0,
            y: 4.0,
            ground: 1.0,
            light: 0.0,
            steady: true,
        },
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

fn quads(draw: &SpriteDraw) -> &[GlowQuad] {
    match &draw.kind {
        DrawKind::Glow { quads, .. } => quads,
        _ => panic!("a glow draw"),
    }
}

#[test]
fn nothing_glows_by_day() {
    let mut out = Vec::new();
    collect(&[glow(true)], projection(), &mut out, 0.0);
    assert!(out.is_empty());
}

#[test]
fn an_opening_lights_its_wall_and_the_ground_at_night() {
    let mut out = Vec::new();
    collect(&[glow(false)], projection(), &mut out, 1.0);
    assert_eq!(out.len(), 2);
    assert_eq!(quads(&out[0]).len(), 1 + 4 * BLOOM.len());
    assert_eq!(quads(&out[1]).len(), STRIPS);
}

#[test]
fn the_pane_keeps_straight_edges() {
    let mut out = Vec::new();
    collect(&[glow(true)], projection(), &mut out, 1.0);
    let [a, b, c, d] = quads(&out[0])[0].corners;
    // A parallelogram on the wall: opposite sides are equal and parallel.
    assert!((a.0 - b.0 - (d.0 - c.0)).abs() < 1e-9);
    assert!((a.1 - b.1 - (d.1 - c.1)).abs() < 1e-9);
}

#[test]
fn a_door_throws_more_light_than_a_window() {
    let (mut door, mut window) = (Vec::new(), Vec::new());
    collect(&[glow(true)], projection(), &mut door, 1.0);
    collect(&[glow(false)], projection(), &mut window, 1.0);
    assert!(quads(&door[1])[1].alphas[0] > quads(&window[1])[1].alphas[0]);
}

#[test]
fn the_light_on_the_ground_fades_out_at_its_far_end() {
    let mut out = Vec::new();
    collect(&[glow(true)], projection(), &mut out, 1.0);
    let strip = quads(&out[1])[1];
    assert!(strip.alphas[0] > 0.0);
    assert_eq!(strip.alphas[2], 0.0);
    assert_eq!(strip.alphas[3], 0.0);
}

#[test]
fn dusk_dims_the_light() {
    let (mut dusk, mut night) = (Vec::new(), Vec::new());
    collect(&[glow(true)], projection(), &mut dusk, 0.4);
    collect(&[glow(true)], projection(), &mut night, 1.0);
    assert!(quads(&dusk[0])[0].alphas[0] < quads(&night[0])[0].alphas[0]);
}
