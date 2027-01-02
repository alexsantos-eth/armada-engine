//! Tests for the white and the shake of a raider that is hit.

use super::*;

#[test]
fn a_hit_raider_turns_white_shakes_and_settles() {
    let mut jolts = Jolts::default();
    jolts.hit(7, false);
    assert!(jolts.white(7) > 0.8);
    assert_eq!((jolts.white(8), jolts.aside(8)), (0.0, 0.0));
    jolts.advance(20.0);
    assert!(jolts.aside(7) > 0.0, "it goes to one side");
    jolts.advance(40.0);
    assert!(jolts.aside(7) < 0.0, "and to the other");
    jolts.advance(120.0);
    assert_eq!(jolts.white(7), 0.0);
    jolts.advance(SHAKE_MS);
    assert!(jolts.live.is_empty());
}

#[test]
fn what_is_hit_without_rest_blinks_instead_of_staying_white() {
    let mut jolts = Jolts::default();
    let dark = (0..60).filter(|_| {
        jolts.hit(1, false);
        jolts.advance(16.0);
        jolts.white(1) == 0.0
    });
    assert!(dark.count() > 10);
}

#[test]
fn a_critical_hit_cuts_in_and_shakes_harder() {
    let (mut plain, mut critical) = (Jolts::default(), Jolts::default());
    plain.hit(1, false);
    critical.hit(1, false);
    critical.advance(50.0);
    critical.hit(1, true);
    plain.advance(30.0);
    critical.advance(30.0);
    assert!(critical.aside(1).abs() > plain.aside(1).abs());
    assert!(critical.white(1) > plain.white(1));
}
