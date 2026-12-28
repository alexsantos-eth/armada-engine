//! Tests for the colour helpers of the HUD painter.

use super::*;

#[test]
fn rgb_scales_the_alpha_and_clamps_it() {
    let half = rgb([255, 0, 128], 0.5);
    assert_eq!((half.r, half.g), (1.0, 0.0));
    assert!((half.a - 127.0 / 255.0).abs() < 1e-6);
    assert_eq!(rgb([1, 2, 3], 2.0).a, 1.0);
    assert_eq!(rgb([1, 2, 3], -1.0).a, 0.0);
}

#[test]
fn faded_keeps_the_artwork_white_and_clamps_the_alpha() {
    assert_eq!(faded(0.25), Color::new(1.0, 1.0, 1.0, 0.25));
    assert_eq!(faded(3.0).a, 1.0);
    assert_eq!(faded(-3.0).a, 0.0);
}

#[test]
fn a_button_is_held_only_while_the_pointer_is_on_it() {
    let rect = Rect::new(10.0, 10.0, 50.0, 50.0);
    assert!(is_held_on(rect, Some((20.0, 20.0))));
    assert!(!is_held_on(rect, Some((80.0, 20.0))));
    assert!(!is_held_on(rect, None));
}

#[test]
fn a_button_hides_only_under_an_open_panel_that_reaches_it() {
    let button = Rect::new(500.0, 80.0, 64.0, 64.0);
    let panel = Rect::new(40.0, 16.0, 520.0, 300.0);
    assert!(in_the_clear(button, None));
    assert!(!in_the_clear(button, Some(panel)));
    assert!(in_the_clear(
        Rect::new(700.0, 80.0, 64.0, 64.0),
        Some(panel)
    ));
}
