//! Tests for the maker menu painter's geometry and piece choices.

use super::*;

#[test]
fn a_wide_frame_fits_by_its_width_and_is_centred_vertically() {
    let fitted = preview_rect((200.0, 100.0), Rect::new(10.0, 10.0, 100.0, 100.0));
    assert_eq!(
        (fitted.x, fitted.y, fitted.w, fitted.h),
        (10.0, 35.0, 100.0, 50.0)
    );
}

#[test]
fn a_tall_frame_fits_by_its_height_and_is_centred_horizontally() {
    let fitted = preview_rect((50.0, 100.0), Rect::new(0.0, 0.0, 100.0, 100.0));
    assert_eq!(
        (fitted.x, fitted.y, fitted.w, fitted.h),
        (25.0, 0.0, 50.0, 100.0)
    );
}

#[test]
fn a_small_frame_is_scaled_up_to_the_rect() {
    let fitted = preview_rect((10.0, 10.0), Rect::new(0.0, 0.0, 80.0, 40.0));
    assert_eq!((fitted.w, fitted.h), (40.0, 40.0));
}

#[test]
fn wide_and_square_tiles_have_their_own_pieces() {
    assert_eq!(tile_piece(true, true), "shop_row_selected");
    assert_eq!(tile_piece(true, false), "shop_row");
    assert_eq!(tile_piece(false, true), "slot_selected");
    assert_eq!(tile_piece(false, false), "slot");
}

#[test]
fn a_tile_is_wide_past_one_and_six_tenths() {
    assert!(is_wide(Rect::new(0.0, 0.0, 170.0, 100.0)));
    assert!(!is_wide(Rect::new(0.0, 0.0, 160.0, 100.0)));
    assert!(!is_wide(Rect::new(0.0, 0.0, 64.0, 64.0)));
}

fn widget(look: Look) -> Widget {
    Widget {
        rect: Rect::new(10.0, 10.0, 40.0, 20.0),
        look,
        label: String::new(),
        action: crate::maker::menu::Action::Nothing,
        on: false,
        sprite: None,
    }
}

#[test]
fn a_button_sinks_only_under_a_pointer_held_on_it() {
    assert!(is_held(&widget(Look::Chip), Some((20.0, 20.0))));
    assert!(is_held(&widget(Look::Gear), Some((20.0, 20.0))));
    assert!(!is_held(&widget(Look::Chip), Some((80.0, 20.0))));
    assert!(!is_held(&widget(Look::Chip), None));
}

#[test]
fn panels_and_text_never_sink() {
    assert!(!is_held(&widget(Look::Panel), Some((20.0, 20.0))));
    assert!(!is_held(&widget(Look::Text), Some((20.0, 20.0))));
}
