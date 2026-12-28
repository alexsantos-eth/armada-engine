//! Tests for the sizes of the fight's bars and pictures.

use super::*;

#[test]
fn a_bar_fills_with_its_share_and_never_overflows() {
    assert_eq!(fill_width(46.0, 0.0), 0.0);
    assert_eq!(fill_width(46.0, 1.0), 42.0);
    assert_eq!(fill_width(46.0, 4.0), 42.0);
    assert_eq!(fill_width(46.0, 0.5), 21.0);
    assert_eq!(fill_width(46.0, 0.001), 3.0);
}

#[test]
fn every_ailment_has_its_bead_in_the_kit() {
    let manifest = std::fs::read_to_string("content/ui/ui.json").expect("the kit");
    for ailment in iso::combat::AILMENTS {
        let piece = bead_of(ailment);
        assert!(piece.ends_with(ailment.key()));
        assert!(manifest.contains(&format!("ui/{piece}.png")), "{piece}");
    }
}

#[test]
fn the_picture_stays_inside_its_row() {
    let row = Rect::new(10.0, 20.0, 300.0, 64.0);
    let icon = picture(row);
    assert!(icon.x > row.x && icon.y > row.y && icon.bottom() < row.bottom());
    assert_eq!(icon.w, icon.h);
}

#[test]
fn the_arrow_of_a_page_key_is_square_and_in_its_middle() {
    let key = Rect::new(10.0, 20.0, 60.0, 40.0);
    let arrow = arrow_on(key);
    assert_eq!(arrow.w, arrow.h);
    assert!(arrow.h < key.h && (arrow.center() - key.center()).length() < 0.01);
}
