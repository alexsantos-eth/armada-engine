//! Tests for the helpers' animation.

use iso::combat::{Combat, StructureKind};
use iso::grid::WorldCoord;
use iso::player::PlayerMotionType;
use iso::player::physics::get_player_render_position;

use super::*;
use crate::combat::catalog_of_the_game;

/// Flat ground without end.
struct Plain;

impl iso::combat::ArenaGround for Plain {
    fn level_at(&self, _: i32, _: i32) -> Option<i32> {
        Some(0)
    }

    fn solids_around(&self, _: WorldCoord, _: i32) -> Vec<WorldCoord> {
        Vec::new()
    }
}

fn helper() -> Helper {
    let catalog = catalog_of_the_game();
    let mut fight = Combat::new(1);
    fight.build(&catalog, StructureKind::Camp, WorldCoord { x: 2, y: 0 }, 0);
    let hero = iso::combat::HeroAt {
        at: GridPoint { x: 0.0, y: 0.0 },
        level: 0.0,
        night: false,
        sky: Default::default(),
        busy: false,
        wet: false,
    };
    while fight.helpers().is_empty() {
        fight.step(&catalog, &Plain, hero);
    }
    fight.helpers()[0].clone()
}

#[test]
fn the_work_goes_through_its_sheet_and_lands_on_the_throw() {
    let poses: Vec<usize> = (0..=WORK_TICKS).map(work_pose).collect();
    assert!(poses.is_sorted());
    assert_eq!((poses[0], poses[WORK_LANDS as usize]), (0, LANDING_POSE));
    assert_eq!(poses.last(), Some(&LAST_POSE));
}

/// The sheets of a helper that has them all.
fn sheets() -> PlayerSheets {
    PlayerSheets {
        walk_poses: Some(16),
        idle_poses: Some(8),
        climb_poses: Some(9),
        swim_poses: Some(10),
        ..PlayerSheets::default()
    }
}

/// One frame of `helper` drawn where its body is.
fn frame(views: &mut HelperViews, helper: &Helper) -> HelperPose {
    let shown = get_player_render_position(&helper.body, 1.0);
    views.advance(helper, (shown, 1.0), (sheets(), 16.0))
}

#[test]
fn a_helper_is_posed_like_the_player_in_all_it_does() {
    let mut views = HelperViews::default();
    let mut one = helper();
    assert_eq!(frame(&mut views, &one).sheet, Some(PlayerSheet::Idle));
    one.body.motion = PlayerMotionType::Walking;
    for _ in 0..12 {
        one.body.x += 0.05;
        frame(&mut views, &one);
    }
    assert_eq!(frame(&mut views, &one).sheet, Some(PlayerSheet::Walk));
    one.body.motion = PlayerMotionType::Swimming;
    assert_eq!(frame(&mut views, &one).sheet, Some(PlayerSheet::Swim));
    one.act = HelperAct::Working(WORK_LANDS);
    let works = frame(&mut views, &one);
    assert_eq!((works.sheet, works.pose), (None, LANDING_POSE));
    views.keep(std::slice::from_ref(&one));
    assert_eq!(views.views.len(), 1);
    views.keep(&[]);
    assert!(views.views.is_empty());
}

#[test]
fn a_facing_falls_on_the_row_of_a_sheet_with_fewer() {
    assert_eq!([0, 1, 2, 15].map(|facing| row_of(facing, 8)), [0, 0, 1, 7]);
    assert_eq!([0, 7, 15].map(|facing| row_of(facing, 16)), [0, 7, 15]);
}
