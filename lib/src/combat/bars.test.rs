//! Tests for where the thin bars go.

use super::*;

#[test]
fn a_bar_floats_centred_over_the_head() {
    let bar = Bar {
        head: (100.0, 50.0),
        share: 0.5,
        wide: 1.0,
    };
    let rect = bar.rect();
    assert_eq!(rect.center().x, 100.0);
    assert!(rect.bottom() < 50.0);
    let king = Bar { wide: 1.5, ..bar };
    assert!(king.rect().w > rect.w);
    assert_eq!(king.rect().center().x, 100.0);
}

#[test]
fn the_experience_bar_hugs_the_top_and_never_leaves_the_screen() {
    for width in [320.0, 390.0, 844.0, 2560.0] {
        let rect = xp_rect(width);
        assert!(rect.x >= 0.0 && rect.right() <= width, "{width}: {rect:?}");
        assert!(rect.bottom() <= 16.0);
    }
    assert_eq!(xp_rect(2560.0).w, XP_WIDEST);
}
