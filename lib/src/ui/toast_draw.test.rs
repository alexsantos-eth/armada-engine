//! Tests for the toast painter's widths.

use super::*;

#[test]
fn a_toast_without_coins_spends_padding_and_icon() {
    assert_eq!(extras_width(None), PAD * 2.0 + ICON + 10.0);
}

#[test]
fn the_coins_add_their_gap_icon_and_amount() {
    assert_eq!(
        extras_width(Some(40.0)),
        extras_width(None) + 18.0 + COIN + 6.0 + 40.0
    );
}

#[test]
fn the_text_room_leaves_the_screen_margins() {
    assert_eq!(text_room(400.0, 100.0), 276.0);
    assert!(text_room(100.0, 100.0) < 0.0);
}

#[test]
fn a_toast_never_outgrows_the_screen() {
    assert_eq!(full_width(400.0, 100.0, 50.0), 150.0);
    assert_eq!(full_width(400.0, 100.0, 900.0), 376.0);
}

#[test]
fn earning_and_spending_have_their_sign() {
    assert_eq!(coin_sign(true), "+");
    assert_eq!(coin_sign(false), "-");
}

#[test]
fn a_toast_grows_with_the_lines_of_its_text() {
    assert_eq!(toast_height(TEXT_SIZE), HEIGHT);
    assert!(toast_height(TEXT_SIZE * 2.1) > HEIGHT + 15.0);
}
