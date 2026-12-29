//! Tests for picking the merchants that show on the minimap.

use super::*;

#[test]
fn a_merchant_inside_the_round_edge_is_marked_by_its_offset_from_the_centre() {
    let marks = marks_around((10, 20), 5, [((12, 17), MarkKind::Market)]);
    assert_eq!(
        marks,
        [MapMark {
            dx: 2,
            dy: -3,
            kind: MarkKind::Market
        }]
    );
}

#[test]
fn merchants_beyond_the_radius_or_in_the_square_corner_are_left_out() {
    let marks = marks_around(
        (0, 0),
        5,
        [
            ((6, 0), MarkKind::Market),
            ((4, 4), MarkKind::Smithy),
            ((5, 0), MarkKind::Smithy),
        ],
    );
    assert_eq!(marks.len(), 1);
    assert_eq!(marks[0].kind, MarkKind::Smithy);
}

#[test]
fn each_tower_and_totem_has_its_own_mark() {
    let marked = [
        (StructureKind::DartTower, MarkKind::DartTower),
        (StructureKind::BoulderTower, MarkKind::BoulderTower),
        (StructureKind::FlameTower, MarkKind::FlameTower),
        (StructureKind::ResinTotem, MarkKind::ResinTotem),
        (StructureKind::AmberSpire, MarkKind::AmberSpire),
    ];
    for (kind, mark) in marked {
        assert_eq!(MarkKind::of_structure(kind), Some(mark));
    }
    assert_eq!(MarkKind::of_structure(StructureKind::Fence), None);
    assert_eq!(MarkKind::of_structure(StructureKind::Ship), None);
}

#[test]
fn a_merchant_keeps_its_kind_as_a_mark() {
    assert_eq!(MarkKind::from(MerchantKind::Smithy), MarkKind::Smithy);
}
