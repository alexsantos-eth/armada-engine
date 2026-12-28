//! Tests for what flies at the raiders.

use super::*;
use crate::combat::catalog::{RaiderKind, tests::content};
use crate::grid::WorldCoord;

fn raider(id: u64, x: i32) -> Raider {
    Raider::risen(
        id,
        content().raider(RaiderKind::Grunt),
        WorldCoord { x, y: 0 },
        0,
        1,
    )
}

fn launch(kind: ShotKind, splash: f64) -> Launch {
    Launch {
        kind,
        from: GridPoint { x: 0.0, y: 0.0 },
        height: 1.0,
        damage: 1.0,
        splash,
        venom: 0.0,
    }
}

fn land(shot: &mut Shot, raiders: &[Raider]) -> f64 {
    let mut top = shot.height;
    for _ in 0..100 {
        if shot.fly(raiders) {
            return top;
        }
        top = top.max(shot.height);
    }
    panic!("it never arrived");
}

#[test]
fn a_stone_follows_its_target_and_hits_it_alone() {
    let mut raiders = vec![raider(1, 4), raider(2, 4)];
    let mut shot = Shot::at_raider(launch(ShotKind::Stone, 0.0), &raiders[0]);
    shot.fly(&raiders);
    raiders[0].at.y = 3.0;
    land(&mut shot, &raiders);
    assert!(distance(shot.at, raiders[0].at) < 0.4);
    assert_eq!(shot.struck(&raiders), vec![0]);
}

#[test]
fn a_boulder_flies_high_and_bursts_on_the_group() {
    let raiders = vec![raider(1, 5), raider(2, 6), raider(3, 9)];
    let mut shot = Shot::at_raider(launch(ShotKind::Boulder, 1.5), &raiders[0]);
    let top = land(&mut shot, &raiders);
    assert!(top > 2.0, "{top}");
    assert_eq!(shot.struck(&raiders), vec![0, 1]);
}

#[test]
fn it_still_lands_where_a_fallen_target_was() {
    let mut raiders = vec![raider(1, 3)];
    let mut shot = Shot::at_raider(launch(ShotKind::Dart, 0.0), &raiders[0]);
    raiders[0].hit(99.0, GridPoint { x: 0.0, y: 0.0 }, 0.0);
    land(&mut shot, &raiders);
    assert!(shot.struck(&raiders).is_empty());
    let (shown, height) = shot.shown(0.0);
    assert_eq!((shown, height), (shot.was, shot.height_was));
}

#[test]
fn a_stone_whose_target_fell_hits_whoever_took_its_place() {
    let mut raiders = vec![raider(1, 3), raider(2, 3), raider(3, 6)];
    let mut shot = Shot::at_raider(launch(ShotKind::Stone, 0.0), &raiders[0]);
    raiders[0].hit(99.0, GridPoint { x: 0.0, y: 0.0 }, 0.0);
    land(&mut shot, &raiders);
    assert_eq!(shot.struck(&raiders), vec![1]);
    assert_eq!(shot.target(), 1);
}

#[test]
fn a_stone_flies_in_an_arc_slow_enough_to_be_seen() {
    let raiders = vec![raider(1, 4)];
    let mut shot = Shot::at_raider(launch(ShotKind::Stone, 0.0), &raiders[0]);
    let mut ticks = 0;
    let mut top = 0.0_f64;
    while !shot.fly(&raiders) {
        ticks += 1;
        top = top.max(shot.height);
    }
    assert!(ticks >= 12 && top > 1.3, "{ticks} ticks, {top} levels");
}
