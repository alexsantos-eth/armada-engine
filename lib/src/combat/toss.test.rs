//! Tests for the player's gestures.

use super::*;

const EAST: GridPoint = GridPoint { x: 1.0, y: -1.0 };

#[test]
fn a_throw_plays_its_columns_once_and_ends() {
    let mut toss = Toss::default();
    assert_eq!(toss.pose(0, false), None);
    toss.throw(EAST);
    let mut seen = Vec::new();
    while let Some(pose) = toss.pose(0, false) {
        if seen.last() != Some(&pose.pose) {
            seen.push(pose.pose);
        }
        toss.advance(10.0);
    }
    assert_eq!(seen, vec![1, 2, 3, 4, 5]);
    assert_eq!(column_at(Gesture::Throw, 9000.0), 5);
}

#[test]
fn the_arm_winds_back_before_the_next_stone() {
    let mut toss = Toss::default();
    toss.throw(EAST);
    toss.wind(Some(EAST));
    assert_eq!(toss.pose(0, false).map(|pose| pose.pose), Some(COCKED));
    toss.wind(None);
    assert_eq!(toss.pose(0, false).map(|pose| pose.pose), Some(1));
}

#[test]
fn a_walking_player_only_twists_at_the_waist() {
    let mut toss = Toss::default();
    toss.throw(EAST);
    let target = get_player_facing(EAST).unwrap();
    assert_eq!(toss.pose(target + 8, false).unwrap().facing, target);
    assert_eq!(toss.pose(target + 5, true).unwrap().facing, target + 2);
    assert_eq!(toss.pose(target + 2, true).unwrap().facing, target);
    assert_eq!(twisted(15, 1), 1);
}

#[test]
fn a_spell_waits_for_no_stone_and_only_stands() {
    let mut toss = Toss::default();
    toss.cast(EAST);
    assert_eq!(toss.pose(0, false).unwrap().gesture, Gesture::Cast);
    assert_eq!(toss.pose(0, true), None, "the legs of a walk come first");
    toss.throw(EAST);
    toss.cast(EAST);
    assert_eq!(toss.pose(0, false).unwrap().gesture, Gesture::Throw);
    toss.advance(5000.0);
    toss.wind(Some(EAST));
    toss.cast(EAST);
    toss.wind(None);
    assert_eq!(toss.pose(0, false), None);
}
