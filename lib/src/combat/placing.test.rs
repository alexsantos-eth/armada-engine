//! Tests for the choice of a place for a structure.

use super::*;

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
