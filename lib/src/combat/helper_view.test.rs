//! Tests for the helpers' animation.

use iso::combat::{Combat, StructureKind};
use iso::grid::WorldCoord;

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

#[test]
fn a_helper_walks_stands_and_works() {
    let mut views = HelperViews::default();
    let mut one = helper();
    let at = |x: f64| GridPoint { x, y: 0.0 };
    let still = views.advance(&one, at(0.0), (1.0, 16.0));
    assert_eq!((still.works, still.pose), (false, 0));
    assert!(views.advance(&one, at(0.1), (1.0, 16.0)).pose > 0);
    one.act = HelperAct::Working(WORK_LANDS);
    let works = views.advance(&one, at(0.1), (1.0, 16.0));
    assert_eq!((works.works, works.pose), (true, LANDING_POSE));
    views.keep(std::slice::from_ref(&one));
    assert_eq!(views.views.len(), 1);
    views.keep(&[]);
    assert!(views.views.is_empty());
}
