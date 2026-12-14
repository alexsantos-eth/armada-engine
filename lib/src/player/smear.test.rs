//! Tests for the echoes of a somersault.

use super::*;
use iso::assets::SpriteFrame;

fn pose() -> EchoPose {
    EchoPose {
        texture: 0,
        frame: SpriteFrame {
            x: 0,
            y: 0,
            width: 1,
            height: 1,
        },
        corners: [(0.0, 0.0); 4],
    }
}

#[test]
fn leaves_an_echo_at_once_and_then_one_per_interval() {
    let mut trail = SmearTrail::default();
    trail.advance(Some(pose()), 16.0);
    assert_eq!(trail.echoes().count(), 0);
    trail.advance(Some(pose()), 16.0);
    assert_eq!(trail.echoes().count(), 1);
    trail.advance(Some(pose()), 40.0);
    assert_eq!(trail.echoes().count(), 2);
}

#[test]
fn keeps_at_most_max_echoes_newest_first() {
    let mut trail = SmearTrail::default();
    for _ in 0..20 {
        trail.advance(Some(pose()), ECHO_EVERY_MS);
    }
    let backs: Vec<usize> = trail.echoes().map(|(_, _, back)| back).collect();
    assert_eq!(backs, (1..=MAX_ECHOES).collect::<Vec<_>>());
}

#[test]
fn echoes_fade_and_vanish_when_the_turn_ends() {
    let mut trail = SmearTrail::default();
    trail.advance(Some(pose()), ECHO_EVERY_MS);
    let first = trail
        .echoes()
        .next()
        .map(|(_, opacity, _)| opacity)
        .unwrap();
    assert!((first - ECHO_OPACITY).abs() < 1e-6);
    trail.advance(None, ECHO_LIFE_MS / 2.0);
    let half = trail
        .echoes()
        .next()
        .map(|(_, opacity, _)| opacity)
        .unwrap();
    assert!(half < first && half > 0.0);
    trail.advance(None, ECHO_LIFE_MS);
    assert_eq!(trail.echoes().count(), 0);
}
