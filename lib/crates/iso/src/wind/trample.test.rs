//! Tests for the grass underfoot: the target by distance and level, and the spring's bounce.

use super::{TRAMPLE_REACH, Trample, TrampleTarget, trample_target};

#[test]
fn a_player_out_of_reach_or_on_another_level_leaves_the_grass_alone() {
    assert_eq!(
        trample_target((0.0, 0.0), 0.0, (TRAMPLE_REACH + 0.1, 0.0), 0.0),
        TrampleTarget::default()
    );
    assert_eq!(
        trample_target((0.0, 0.0), 0.0, (0.1, 0.0), 2.0),
        TrampleTarget::default()
    );
}

#[test]
fn a_near_player_bends_the_grass_away_and_presses_it() {
    let target = trample_target((0.0, 0.0), 0.0, (-0.3, 0.0), 0.0);
    assert!(target.push.0 > 0.0 && target.push.1.abs() < 1e-9);
    assert!(target.press > 0.0 && target.press <= 1.0);
    let closer = trample_target((0.0, 0.0), 0.0, (-0.1, 0.0), 0.0);
    assert!(closer.press > target.press);
}

#[test]
fn a_player_on_the_centre_presses_without_pushing() {
    let target = trample_target((2.0, 3.0), 0.0, (2.0, 3.0), 0.0);
    assert_eq!(target.push, (0.0, 0.0));
    assert!((target.press - 1.0).abs() < 1e-9);
}

#[test]
fn the_grass_reaches_its_target_and_springs_back_past_its_place() {
    let target = TrampleTarget {
        push: (1.0, 0.0),
        press: 1.0,
    };
    let mut grass = Trample::default();
    for _ in 0..120 {
        grass.step(target, 16.0);
    }
    assert!((grass.push.0 - 1.0).abs() < 0.05);
    let mut lowest = f64::MAX;
    for _ in 0..120 {
        grass.step(TrampleTarget::default(), 16.0);
        lowest = lowest.min(grass.push.0);
    }
    assert!(lowest < -0.01, "it overshoots to the other side");
    assert!(grass.at_rest());
}

#[test]
fn a_long_frame_does_not_blow_the_spring_up() {
    let mut grass = Trample::default();
    grass.step(
        TrampleTarget {
            push: (1.0, 1.0),
            press: 1.0,
        },
        5000.0,
    );
    assert!(grass.push.0.abs() < 3.0 && grass.press.abs() < 3.0);
}
