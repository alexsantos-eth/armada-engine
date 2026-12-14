use iso::projection::{GridPoint, ProjectionConfig};
use iso::windows::Window;

use super::*;

fn glow() -> WindowGlow {
    WindowGlow {
        spot: FireSpot {
            x: 3.0,
            y: 4.0,
            ground: 1.0,
            light: 0.0,
            steady: true,
        },
        window: Window {
            at: GridPoint { x: -0.3, y: 0.0 },
            height: 0.4,
            width: 0.08,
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

#[test]
fn nothing_glows_by_day() {
    let mut out = Vec::new();
    collect(&[glow()], projection(), &mut out, 0.0);
    assert!(out.is_empty());
}

#[test]
fn a_window_draws_its_halo_layers_and_core_at_night() {
    let mut out = Vec::new();
    collect(&[glow()], projection(), &mut out, 1.0);
    assert_eq!(out.len(), WINDOW_HALO.len() + 1);
}
