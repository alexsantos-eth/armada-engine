//! Tests for the minimap painter's marks.

use super::*;

#[test]
fn each_merchant_has_its_own_mark() {
    assert_eq!(mark_piece(MerchantKind::Market), "market_mark");
    assert_eq!(mark_piece(MerchantKind::Smithy), "smithy_mark");
}

#[test]
fn the_shares_fit_inside_the_frame() {
    for share in [WINDOW_SHARE, PIN_SHARE, MARK_SHARE] {
        assert!(share > 0.0 && share <= 1.0);
    }
}
