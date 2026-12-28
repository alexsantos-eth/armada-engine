//! Tests for the choice of a place for a structure.

use super::*;

/// A player's place, in columns.
const fn at(x: f64, y: f64) -> GridPoint {
    GridPoint { x, y }
}

#[test]
fn it_aims_at_the_next_cell_whatever_the_heading_is_worth() {
    let from = at(4.2, 7.0);
    assert_eq!(aimed_cell(from, at(1.0, 0.0)), WorldCoord { x: 5, y: 7 });
    assert_eq!(aimed_cell(from, at(0.0, -0.3)), WorldCoord { x: 4, y: 6 });
    let across = aimed_cell(from, at(-0.5, 0.5));
    assert_eq!(across, WorldCoord { x: 3, y: 8 });
}

#[test]
fn it_never_aims_at_the_cell_the_player_stands_on() {
    for step in 0..40 {
        let from = at(f64::from(step) * 0.05, f64::from(step) * 0.11);
        let under = get_player_column(from);
        for facing in 0..iso::player::PLAYER_FACINGS.len() {
            let cell = aimed_cell(from, heading_of(facing));
            let far = (cell.x - under.x).abs().max((cell.y - under.y).abs());
            assert_eq!(far, 1, "{facing}");
        }
    }
}

#[test]
fn turning_about_does_not_move_it_until_the_player_walks_that_way() {
    let first = (WorldCoord { x: 1, y: 0 }, at(0.0, 0.0));
    let mut now = first;
    for facing in 0..iso::player::PLAYER_FACINGS.len() {
        now = follow_cell(now, at(0.05, 0.02), heading_of(facing));
    }
    assert_eq!(now.0, first.0, "it holds while they look around");
    let down = at(0.0, 1.0);
    let mut walked = 0.0;
    while now.0 == first.0 {
        walked += 0.05;
        now = follow_cell(now, at(0.0, walked), down);
        assert!(walked < 1.0);
    }
    assert!(walked > AIM_HOLDS - 0.1, "{walked}");
    assert_eq!(now.0, WorldCoord { x: 0, y: 2 });
}

#[test]
fn walking_straight_keeps_it_one_cell_ahead() {
    let mut now = (WorldCoord { x: 1, y: 0 }, at(0.0, 0.0));
    for step in 0..100 {
        let from = at(f64::from(step) * 0.1, 0.0);
        now = follow_cell(now, from, at(1.0, 0.0));
        let ahead = f64::from(now.0.x) - from.x;
        assert!((0.49..=1.51).contains(&ahead), "{ahead}");
    }
}

#[test]
fn the_buttons_fit_every_screen_apart_and_answer_where_they_are() {
    for (wide, high) in [(390.0, 844.0), (844.0, 390.0), (1280.0, 800.0)] {
        let layout = PlaceLayout::new(wide, high);
        for (one, other) in [
            (layout.place, layout.cancel),
            (layout.place, layout.turn),
            (layout.cancel, layout.turn),
        ] {
            assert!(!one.overlaps(&other));
        }
        for rect in layout.blocks() {
            assert!(rect.x >= 0.0 && rect.right() <= wide && rect.bottom() <= high);
        }
        let press = |rect: Rect| {
            let middle = rect.center();
            layout.press_at(middle.x, middle.y)
        };
        assert_eq!(press(layout.place), Some(PlacePress::Build));
        assert_eq!(press(layout.cancel), Some(PlacePress::Cancel));
        assert_eq!(press(layout.turn), Some(PlacePress::Turn));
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
fn the_camera_leans_towards_the_cell_and_comes_back() {
    let mut lean = at(0.0, 0.0);
    for _ in 0..60 {
        lean = leaned(lean, Some(at(0.5, 0.0)), 50.0);
    }
    assert!((lean.x - LEAN).abs() < 1e-3 && lean.y.abs() < 1e-9);
    let first = leaned(lean, None, LEAN_HALF_MS);
    assert!((first.x - lean.x / 2.0).abs() < 1e-9);
}
