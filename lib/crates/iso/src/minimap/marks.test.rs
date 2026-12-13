//! Tests for picking the merchants that show on the minimap.

use super::*;

#[test]
fn a_merchant_inside_the_round_edge_is_marked_by_its_offset_from_the_centre() {
    let marks = marks_around((10, 20), 5, [((12, 17), MerchantKind::Market)]);
    assert_eq!(
        marks,
        [MapMark {
            dx: 2,
            dy: -3,
            kind: MerchantKind::Market
        }]
    );
}

#[test]
fn merchants_beyond_the_radius_or_in_the_square_corner_are_left_out() {
    let marks = marks_around(
        (0, 0),
        5,
        [
            ((6, 0), MerchantKind::Market),
            ((4, 4), MerchantKind::Smithy),
            ((5, 0), MerchantKind::Smithy),
        ],
    );
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].kind, MerchantKind::Smithy);
}
