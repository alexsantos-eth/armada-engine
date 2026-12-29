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
fn a_goal_only_widens_the_wallet_tag_and_keeps_its_bar_inside() {
    let plain = wallet_layout(40.0, false, true);
    let goal = wallet_layout(40.0, true, true);
    assert!(goal.tag.w > plain.tag.w);
    assert_eq!(plain.tag.h, 50.0);
    assert!(goal.tag.h > plain.tag.h);
    assert!(goal.tag.y + goal.tag.h - (goal.bar.y + goal.bar.h) >= 8.0);
    assert!(goal.bar.x + goal.bar.w <= goal.icon.x);
    assert!(goal.icon.x + goal.icon.w <= goal.tag.x + goal.tag.w);
    assert!(goal.bar.y + goal.bar.h <= goal.tag.y + goal.tag.h);
    assert!(goal.coin.y + goal.coin.h <= goal.bar.y);
}

#[test]
fn the_wallet_takes_the_corner_when_there_is_no_clock() {
    let with_clock = wallet_layout(40.0, false, true);
    let without = wallet_layout(40.0, false, false);
    assert!(without.tag.x < with_clock.tag.x);
}
