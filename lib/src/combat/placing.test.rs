//! Tests for the choice of a place for a structure.

use super::*;

/// A player's place, in columns.
const fn at(x: f64, y: f64) -> GridPoint {
    GridPoint { x, y }
}

#[test]
fn it_aims_two_cells_ahead_whatever_the_heading_is_worth() {
    let from = at(4.2, 7.0);
    assert_eq!(aimed_cell(from, at(1.0, 0.0)), WorldCoord { x: 6, y: 7 });
    assert_eq!(aimed_cell(from, at(0.0, -0.3)), WorldCoord { x: 4, y: 5 });
    let across = aimed_cell(from, at(-0.5, 0.5));
    assert_eq!(across, WorldCoord { x: 3, y: 8 });
}

#[test]
fn it_never_aims_at_the_cell_the_player_stands_on() {
    for step in 0..40 {
        let from = at(f64::from(step) * 0.05, f64::from(step) * 0.11);
        for facing in 0..iso::player::PLAYER_FACINGS.len() {
            let cell = aimed_cell(from, heading_of(facing));
            let far = (f64::from(cell.x) - from.x).hypot(f64::from(cell.y) - from.y);
            assert!((1.2..=2.8).contains(&far), "{facing} {far}");
        }
    }
}

#[test]
fn the_buttons_fit_every_screen_apart_and_answer_where_they_are() {
    for (wide, high) in [(390.0, 844.0), (844.0, 390.0), (1280.0, 800.0)] {
        let layout = PlaceLayout::new(wide, high);
        assert!(!layout.place.overlaps(&layout.cancel));
        for rect in layout.blocks() {
            assert!(rect.x >= 0.0 && rect.right() <= wide && rect.bottom() <= high);
        }
        let press = |rect: Rect| {
            let middle = rect.center();
            layout.press_at(middle.x, middle.y)
        };
        assert_eq!(press(layout.place), Some(PlacePress::Build));
        assert_eq!(press(layout.cancel), Some(PlacePress::Cancel));
        assert_eq!(layout.press_at(4.0, 4.0), None);
    }
}

#[test]
fn an_outline_is_as_wide_as_a_tile_and_climbs_with_the_ground() {
    let projection = ProjectionConfig {
        tile_width: 80.0,
        tile_height: 40.0,
        elevation_step: Some(30.0),
        origin_x: 0.0,
        origin_y: 0.0,
    };
    let cell = WorldCoord { x: 1, y: 2 };
    let (low, high) = (mark_of(cell, 0, projection), mark_of(cell, 2, projection));
    assert_eq!((low.w, low.h), (80.0, 40.0));
    assert!((low.y - high.y - 60.0).abs() < 1e-3);
}

#[test]
fn the_camera_leans_halfway_to_the_cell_and_comes_back() {
    let mut lean = at(0.0, 0.0);
    for _ in 0..60 {
        lean = leaned(lean, Some(at(0.5, 0.0)), 50.0);
    }
    assert!((lean.x - AIM_FAR * LEAN).abs() < 1e-3 && lean.y.abs() < 1e-9);
    let first = leaned(lean, None, LEAN_HALF_MS);
    assert!((first.x - lean.x / 2.0).abs() < 1e-9);
}
