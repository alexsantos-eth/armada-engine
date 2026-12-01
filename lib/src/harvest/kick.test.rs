use super::*;

#[test]
fn a_blow_holds_the_world_for_a_moment_only() {
    let mut kick = Kick::default();
    kick.blow(false, 1.0);
    assert_eq!(kick.thaw(16.0), 0.0);
    assert_eq!(kick.thaw(16.0), 0.0);
    let left = kick.thaw(16.0);
    assert!((left - (48.0 - HITSTOP_STRIKE_MS)).abs() < 1e-9);
    assert_eq!(kick.thaw(16.0), 16.0);
}

#[test]
fn the_felling_holds_longer_than_a_blow() {
    let (mut blow, mut fell) = (Kick::default(), Kick::default());
    blow.blow(false, 1.0);
    fell.blow(true, 1.0);
    assert!(fell.thaw(60.0) < blow.thaw(60.0));
}

#[test]
fn the_jolt_dies_away_and_a_still_screen_does_not_move() {
    let mut kick = Kick::default();
    assert_eq!(kick.offset(), (0.0, 0.0));
    kick.blow(true, 1.0);
    kick.advance(40.0);
    let (x, y) = kick.offset();
    assert!(x.hypot(y) > 0.0 && x.hypot(y) <= KICK_FELL * 1.5);
    kick.advance(KICK_FELL_MS);
    assert_eq!(kick.offset(), (0.0, 0.0));
}

#[test]
fn a_small_blow_does_not_cut_a_felling_jolt_short() {
    let mut kick = Kick::default();
    kick.blow(true, 1.0);
    kick.blow(false, 1.0);
    kick.advance(KICK_STRIKE_MS + 10.0);
    assert!(kick.offset() != (0.0, 0.0));
}

#[test]
fn big_things_shake_and_hold_more_than_small_ones() {
    let (mut big, mut small) = (Kick::default(), Kick::default());
    big.blow(false, weight_of(1.0));
    small.blow(false, weight_of(0.1));
    assert!(big.thaw(60.0) < small.thaw(60.0));
    big.advance(20.0);
    small.advance(20.0);
    let amount = |k: &Kick| k.offset().0.hypot(k.offset().1);
    assert!(amount(&big) > amount(&small));
}

#[test]
fn weight_is_bounded_and_survives_nonsense() {
    assert_eq!(weight_of(0.0), WEIGHT_RANGE.0);
    assert_eq!(weight_of(9.0), WEIGHT_RANGE.1);
    assert_eq!(weight_of(f64::NAN), 1.0);
    assert!((weight_of(WEIGHT_SIZE) - 1.0).abs() < 1e-9);
}
