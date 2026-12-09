//! Tests for the smoke points file.

use super::*;

#[test]
fn the_crashed_ship_has_a_point_per_engine_on_each_side() {
    let list = points(EntityEffect::Engines);
    assert_eq!(list.len(), 2);
    assert!(list.iter().any(|p| p.at[0] < 0.0) && list.iter().any(|p| p.at[0] > 0.0));
    assert!(list.iter().all(|p| p.rate > 0.0 && p.scale > 0.0));
}

#[test]
fn an_effect_without_points_has_none() {
    assert!(points(EntityEffect::Torch).is_empty());
}

#[test]
fn a_point_is_given_in_columns_and_blocks() {
    let point = points(EntityEffect::Engines)[0];
    let (x, _, z) = point.anchor();
    assert!((x - point.at[0] / 128.0).abs() < 1e-9);
    assert!((z - point.at[2] / 85.0).abs() < 1e-9);
}
