//! Tests for the leaps of the player's flame.

use super::*;
use crate::combat::catalog::{RaiderKind, tests::content};
use crate::grid::WorldCoord;

const HERO: (GridPoint, f64) = (GridPoint { x: 0.0, y: 0.0 }, 0.0);

const SKILL: WispSkill = WispSkill {
    range: 4.0,
    hops: 1,
    rest: 30.0,
};

fn raider(id: u64, x: i32) -> Raider {
    let cell = WorldCoord { x, y: 0 };
    Raider::risen(id, content().raider(RaiderKind::Grunt), cell, 0, 1)
}

/// Whom the wisp strikes until it is back home, in order.
fn leap(wisp: &mut WispFighter, raiders: &[Raider], skill: WispSkill) -> Vec<usize> {
    let mut struck = Vec::new();
    for _ in 0..200 {
        if let WispCue::Struck(index) = wisp.step(HERO, raiders, skill) {
            struck.push(index);
        }
        if wisp.act == WispAct::Home {
            break;
        }
    }
    assert_eq!(wisp.act, WispAct::Home, "it always comes back");
    struck
}

#[test]
fn it_gathers_itself_leaps_strikes_and_rests() {
    let raiders = [raider(1, 3), raider(2, 9)];
    let mut wisp = WispFighter::default();
    wisp.step(HERO, &raiders, SKILL);
    assert_eq!(wisp.act, WispAct::Poised(1, 0));
    assert!(!wisp.is_away());
    assert_eq!(leap(&mut wisp, &raiders, SKILL), vec![0]);
    for _ in 0..20 {
        wisp.step(HERO, &raiders, SKILL);
        assert_eq!(wisp.act, WispAct::Home, "it catches its breath");
    }
}

#[test]
fn one_leap_goes_through_as_many_as_it_knows() {
    let raiders = [raider(1, 2), raider(2, 3), raider(3, 4)];
    let skill = WispSkill { hops: 3, ..SKILL };
    let mut wisp = WispFighter::default();
    wisp.step(HERO, &raiders, skill);
    assert_eq!(leap(&mut wisp, &raiders, skill), vec![0, 1, 2]);
}

#[test]
fn it_comes_back_when_its_prey_falls_first_or_the_player_runs() {
    let mut raiders = [raider(1, 3)];
    let mut wisp = WispFighter::default();
    for _ in 0..8 {
        wisp.step(HERO, &raiders, SKILL);
    }
    assert!(wisp.is_away());
    raiders[0].hit(99.0, HERO.0, 0.0);
    assert!(leap(&mut wisp, &raiders, SKILL).is_empty());
    let mut wisp = WispFighter::default();
    let raiders = [raider(1, 3)];
    for _ in 0..8 {
        wisp.step(HERO, &raiders, SKILL);
    }
    let run = (GridPoint { x: -12.0, y: 0.0 }, 0.0);
    wisp.step(run, &raiders, SKILL);
    assert_eq!(wisp.act, WispAct::Returning);
    let (at, height) = wisp.shown(0.0);
    assert_eq!((at, height), (wisp.was, wisp.level_was));
    wisp.recall();
    assert_eq!(wisp.act, WispAct::Home);
}

#[test]
fn it_leaves_alone_who_stands_far_above() {
    let mut high = raider(1, 2);
    high.level = 5.0;
    let mut wisp = WispFighter::default();
    wisp.step(HERO, &[high], SKILL);
    wisp.step(HERO, &[raider(1, 9)], SKILL);
    assert_eq!(wisp.act, WispAct::Home);
}
