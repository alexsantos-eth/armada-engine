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
fn the_picture_stays_inside_its_row() {
    let row = Rect::new(10.0, 20.0, 300.0, 64.0);
    let icon = picture(row);
    assert!(icon.x > row.x && icon.y > row.y && icon.bottom() < row.bottom());
    assert_eq!(icon.w, icon.h);
}
