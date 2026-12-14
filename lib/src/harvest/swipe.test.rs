//! Tests for the arc a blow sweeps.

use super::*;

#[test]
fn the_sweep_reaches_the_clouds_in_order_and_each_fades() {
    assert_eq!(cloud_alpha(0, 0.0), ALPHA);
    assert_eq!(
        cloud_alpha(CLOUDS - 1, 0.0),
        0.0,
        "the far end is not reached yet"
    );
    assert!(cloud_alpha(CLOUDS - 1, SWEEP_MS) > 0.0);
    assert!(cloud_alpha(0, CLOUD_MS / 2.0) < cloud_alpha(0, 0.0));
    assert_eq!(cloud_alpha(0, CLOUD_MS), 0.0);
}

#[test]
fn the_crescent_is_thickest_and_highest_in_the_middle() {
    let middle = CLOUDS / 2;
    assert!(cloud_size(middle) > cloud_size(0));
    assert!((cloud_size(0) - TIP).abs() < 1e-9);
    assert!(cloud_offset(middle, 1.0).1 > cloud_offset(0, 1.0).1);
}

#[test]
fn the_way_mirrors_the_arc_across_the_screen() {
    let (right, _) = cloud_offset(0, 1.0);
    let (left, _) = cloud_offset(0, -1.0);
    assert!((right + left).abs() < 1e-9);
    assert!(right < 0.0, "left to right starts on the left");
}

#[test]
fn arcs_alternate_cap_and_expire() {
    let mut swipes = Swipes::default();
    swipes.start((3.0, 3.0), 0.0, (2.0, 2.0));
    swipes.start((3.0, 3.0), 0.0, (2.0, 2.0));
    assert_ne!(swipes.arcs[0].way, swipes.arcs[1].way);
    for _ in 0..10 {
        swipes.start((3.0, 3.0), 0.0, (2.0, 2.0));
    }
    assert_eq!(swipes.live(), MAX_ARCS);
    swipes.advance(SWEEP_MS + CLOUD_MS);
    assert_eq!(swipes.live(), 0);
}
