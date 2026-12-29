//! Tests for the minimap painter's marks.

use super::*;

#[test]
fn each_building_has_its_own_mark() {
    assert_eq!(mark_piece(MarkKind::Market), "market_mark");
    assert_eq!(mark_piece(MarkKind::Smithy), "smithy_mark");
    assert_eq!(mark_piece(MarkKind::Ship), "ship_mark");
    assert_eq!(mark_piece(MarkKind::DartTower), "dart_tower_mark");
    assert_eq!(mark_piece(MarkKind::BoulderTower), "boulder_tower_mark");
    assert_eq!(mark_piece(MarkKind::FlameTower), "flame_tower_mark");
    assert_eq!(mark_piece(MarkKind::ResinTotem), "resin_totem_mark");
    assert_eq!(mark_piece(MarkKind::AmberSpire), "amber_spire_mark");
}

#[test]
fn the_shares_fit_inside_the_frame() {
    for share in [WINDOW_SHARE, PIN_SHARE, MARK_SHARE] {
        assert!(share > 0.0 && share <= 1.0);
    }
}
