//! Tests for the raiders' animation.

use iso::combat::{RaiderKind, STRIKE_LANDS, STRIKE_TICKS};
use iso::grid::WorldCoord;

use super::*;
use crate::combat::build::tests::catalog;
use crate::combat::gait::{STRIDE, TURN_MS};

fn raider(act: RaiderAct) -> Raider {
    let cell = WorldCoord { x: 0, y: 0 };
    let mut raider = Raider::risen(8, catalog().raider(RaiderKind::Grunt), cell, 0, 1);
    raider.act = act;
    raider.heading = GridPoint { x: 1.0, y: -1.0 };
    raider
}

fn at(x: f64) -> GridPoint {
    GridPoint { x, y: 0.0 }
}

#[test]
fn the_fist_is_out_when_the_blow_lands() {
    assert_eq!(strike_pose(0), 0);
    assert_eq!(strike_pose(STRIKE_LANDS), 3);
    assert_eq!(strike_pose(STRIKE_TICKS), 4);
}

#[test]
fn a_raider_walks_as_far_as_it_goes_and_stands_when_it_stops() {
    let mut views = RaiderViews::default();
    let chaser = raider(RaiderAct::Chasing);
    let first = views.advance(&chaser, at(0.0), (1.0, 0.0, 16.0));
    assert_eq!((first.sheet, first.pose), (RaiderSheet::Walk, 0));
    let step = views.advance(&chaser, at(0.1), (1.0, 0.0, 16.0));
    assert_eq!(step.pose, 1);
    let later = views.advance(&chaser, at(0.1 + STRIDE / 2.0), (1.0, 0.0, 16.0));
    assert_eq!(later.pose, 5);
    let still = views.advance(&chaser, at(0.1 + STRIDE / 2.0), (1.0, 0.0, 16.0));
    assert_eq!(still.pose, 0);
}

#[test]
fn a_raider_turns_the_shorter_way_one_facing_at_a_time() {
    let mut views = RaiderViews::default();
    let mut chaser = raider(RaiderAct::Chasing);
    let start = views.advance(&chaser, at(0.0), (1.0, 0.0, 16.0)).facing;
    assert_eq!(start, 0);
    chaser.heading = GridPoint { x: 1.0, y: 1.0 };
    let mut last = start;
    for _ in 0..4 {
        let facing = views.advance(&chaser, at(0.0), (1.0, 0.0, TURN_MS)).facing;
        assert_eq!(facing, last + 1);
        last = facing;
    }
    chaser.heading = GridPoint { x: 1.0, y: -1.0 };
    let back = views
        .advance(&chaser, at(0.0), (1.0, 0.0, TURN_MS * 40.0))
        .facing;
    assert_eq!(back, 0);
}

#[test]
fn a_raider_rises_out_of_the_ground_and_lands_flat_before_it_bursts() {
    let low = body_scale(&raider(RaiderAct::Rising(0)), 0.0);
    let up = body_scale(&raider(RaiderAct::Rising(RISE_TICKS)), 0.0);
    assert!(low.y < 0.1 && (up.y - 1.0).abs() < 1e-6);
    let lands = body_scale(&raider(RaiderAct::Falling(LAND_TICKS as u32)), 0.0);
    assert!(lands.y < 0.85 && lands.x > 1.1);
    let bursts = body_scale(&raider(RaiderAct::Falling(FALL_TICKS)), 0.0);
    assert!(bursts.y > 1.1 && bursts.x > 1.1);
    let mut hurt = raider(RaiderAct::Chasing);
    hurt.hurt = HURT_TICKS;
    assert!(body_scale(&hurt, 0.0).y < 1.0);
}

#[test]
fn whoever_is_gone_is_forgotten() {
    let mut views = RaiderViews::default();
    let _ = views.advance(&raider(RaiderAct::Chasing), at(0.0), (1.0, 0.0, 16.0));
    views.begin();
    views.finish();
    assert!(views.views.is_empty());
}

#[test]
fn a_beaten_raider_flies_back_and_lies_flat() {
    let mut views = RaiderViews::default();
    let mut poses = Vec::new();
    let mut top = 0.0_f64;
    for ticks in 0..FALL_TICKS {
        let fallen = raider(RaiderAct::Falling(ticks));
        let pose = views.advance(&fallen, at(0.0), (1.0, 0.0, 50.0));
        assert_eq!(pose.sheet, RaiderSheet::Fall);
        poses.push(pose.pose);
        top = top.max(pose.lift);
    }
    assert!(poses.is_sorted() && poses.contains(&1) && poses.ends_with(&[4]));
    assert!(top > 0.3);
    assert_eq!(fall_lift(f64::from(FALL_TICKS)), 0.0);
}

#[test]
fn a_hit_throws_back_the_light_ones_only() {
    let mut views = RaiderViews::default();
    let mut hurt = raider(RaiderAct::Chasing);
    hurt.hurt = HURT_TICKS;
    let pose = views.advance(&hurt, at(0.0), (1.0, 0.0, 16.0));
    assert_eq!((pose.sheet, pose.pose), (RaiderSheet::Fall, 0));
    hurt.kind = RaiderKind::King;
    let pose = views.advance(&hurt, at(0.0), (1.0, 0.0, 16.0));
    assert_eq!(pose.sheet, RaiderSheet::Walk);
}
