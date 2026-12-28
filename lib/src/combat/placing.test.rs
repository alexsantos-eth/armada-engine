//! Tests for the choice of a place for a structure.

use super::*;

/// A player's place, in columns.
const fn at(x: f64, y: f64) -> GridPoint {
    GridPoint { x, y }
}

/// A cell of the ground.
const fn cell(x: i32, y: i32) -> WorldCoord {
    WorldCoord { x, y }
}

#[test]
fn the_player_walks_off_on_their_own_until_they_are_clear() {
    let mut leaving = Leaving {
        to: Some(cell(6, 7)),
        left_ms: LEAVES_MS,
    };
    let what = (cell(5, 7), (1, 1));
    let mut from = at(5.1, 7.0);
    for _ in 0..60 {
        match leaving.advance((from, false), what, 50.0) {
            Exit::Clear => break,
            Exit::Walks(way) => {
                let way = way.unwrap();
                assert!(way.x > 0.9);
                from.x += way.x * 0.15;
            }
            Exit::Stuck => panic!("the way is free"),
        }
    }
    assert!(is_off(from, what.0, what.1), "{from:?}");
}

#[test]
fn a_player_who_steers_goes_where_they_like_and_has_all_the_time() {
    let mut leaving = Leaving {
        to: Some(cell(6, 7)),
        left_ms: LEAVES_MS,
    };
    let what = (cell(5, 7), (1, 1));
    for _ in 0..100 {
        let exit = leaving.advance((at(5.0, 7.0), true), what, 100.0);
        assert_eq!(exit, Exit::Walks(None));
    }
    let exit = leaving.advance((at(5.0, 7.0), false), what, LEAVES_MS);
    assert_eq!(exit, Exit::Stuck, "one who is held inside is told");
}

#[test]
fn laying_a_line_never_walks_the_player() {
    let mut leaving = Leaving {
        to: None,
        left_ms: LEAVES_MS,
    };
    let what = (cell(5, 7), (1, 1));
    let exit = leaving.advance((at(5.0, 7.0), false), what, 1e6);
    assert_eq!(exit, Exit::Walks(None));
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
