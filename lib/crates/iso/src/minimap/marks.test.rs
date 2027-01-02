//! Tests for what gets a mark on the minimap.

use super::*;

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
