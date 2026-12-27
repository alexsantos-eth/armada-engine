//! Tests for the shop painter's layout and piece choices.

use super::*;

#[test]
fn a_line_is_centred_on_its_rect() {
    let rect = Rect::new(10.0, 20.0, 100.0, 40.0);
    assert_eq!(centred_origin(rect, 60.0, 20.0), (30.0, 30.0));
    assert_eq!(centred_origin(rect, 100.0, 40.0), (10.0, 20.0));
}

#[test]
fn a_row_icon_is_a_square_inset_in_its_row() {
    let icon = row_icon(Rect::new(0.0, 100.0, 300.0, 64.0));
    assert_eq!((icon.x, icon.y, icon.w, icon.h), (14.0, 107.0, 50.0, 50.0));
}

#[test]
fn only_an_enabled_row_can_look_selected() {
    assert_eq!(row_piece(true, true), "shop_row_selected");
    assert_eq!(row_piece(false, true), "shop_row");
    assert_eq!(row_piece(true, false), "shop_row_disabled");
    assert_eq!(row_piece(false, false), "shop_row_disabled");
}

#[test]
fn the_active_tab_is_the_selected_piece() {
    assert_eq!(tab_piece(true), "shop_row_selected");
    assert_eq!(tab_piece(false), "shop_row");
}

#[test]
fn each_empty_tab_says_its_own_thing() {
    assert_ne!(empty_note(Tab::Sell), empty_note(Tab::Buy));
}

#[test]
fn the_text_room_never_drops_under_forty() {
    assert_eq!(text_room(300.0, 50.0, 100.0), 140.0);
    assert_eq!(text_room(120.0, 80.0, 100.0), 40.0);
}

#[test]
fn a_coin_and_its_number_add_up_with_the_gap() {
    assert_eq!(coin_span(26.0, 30.0), 26.0 + COIN_GAP + 30.0);
}

#[test]
fn the_goal_tag_hangs_under_the_wallet_with_its_bar_inside() {
    let layout = goal_layout((92.0, 25.0), 50.0);
    assert_eq!(layout.tag.y, 81.0);
    assert_eq!(layout.tag.x, 92.0);
    assert!(layout.icon.x + layout.icon.w <= layout.text.0);
    assert!(layout.bar.x + layout.bar.w <= layout.tag.x + layout.tag.w);
    assert!(layout.bar.y + layout.bar.h <= layout.tag.y + layout.tag.h);
}
