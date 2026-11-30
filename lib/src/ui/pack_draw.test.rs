//! Tests for the inventory painter's sizes and texts.

use super::*;

#[test]
fn a_long_tab_name_gets_the_smaller_size() {
    assert_eq!(tab_text_size(100.0, 200.0), 24.0);
    assert_eq!(tab_text_size(186.0, 200.0), 24.0);
    assert_eq!(tab_text_size(187.0, 200.0), 18.0);
}

#[test]
fn the_count_takes_room_from_the_name() {
    let rect = Rect::new(0.0, 0.0, 400.0, 64.0);
    assert_eq!(tool_room(rect, 80.0, None), 304.0);
    assert_eq!(tool_room(rect, 80.0, Some(30.0)), 264.0);
}

#[test]
fn a_single_tool_shows_no_count() {
    assert_eq!(count_text(0), None);
    assert_eq!(count_text(1), None);
    assert_eq!(count_text(3).as_deref(), Some("x3"));
}
