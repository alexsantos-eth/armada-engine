use super::*;

#[test]
fn a_blow_holds_the_world_for_a_moment_only() {
    let mut kick = Kick::default();
    kick.blow(false);
    assert_eq!(kick.thaw(16.0), 0.0);
    assert_eq!(kick.thaw(16.0), 0.0);
    let left = kick.thaw(16.0);
    assert!((left - (48.0 - HITSTOP_STRIKE_MS)).abs() < 1e-9);
    assert_eq!(kick.thaw(16.0), 16.0);
}

#[test]
fn the_felling_holds_longer_than_a_blow() {
    let (mut blow, mut fell) = (Kick::default(), Kick::default());
    blow.blow(false);
    fell.blow(true);
    assert!(fell.thaw(60.0) < blow.thaw(60.0));
}

#[test]
fn the_jolt_dies_away_and_a_still_screen_does_not_move() {
    let mut kick = Kick::default();
    assert_eq!(kick.offset(), (0.0, 0.0));
    kick.blow(true);
    kick.advance(40.0);
    let (x, y) = kick.offset();
    assert!(x.hypot(y) > 0.0 && x.hypot(y) <= KICK_FELL * 1.5);
    kick.advance(KICK_FELL_MS);
    assert_eq!(kick.offset(), (0.0, 0.0));
}

#[test]
fn a_small_blow_does_not_cut_a_felling_jolt_short() {
    let mut kick = Kick::default();
    kick.blow(true);
    kick.blow(false);
    kick.advance(KICK_STRIKE_MS + 10.0);
    assert!(kick.offset() != (0.0, 0.0));
}
