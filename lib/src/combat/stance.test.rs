//! Tests for how a structure moves when it shoots, is hit or goes up a level.

use iso::grid::WorldCoord;

use super::*;
use crate::combat::catalog_of_the_game;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 128.0,
    tile_height: 64.0,
    elevation_step: Some(64.0),
    origin_x: 40.0,
    origin_y: 9.0,
};

fn tower(kind: StructureKind) -> Structure {
    let cell = WorldCoord { x: 0, y: 0 };
    let mut one = Structure::built(&catalog_of_the_game(), kind, cell, 0);
    one.rising = 0;
    one
}

#[test]
fn a_structure_at_rest_has_no_stance() {
    assert_eq!(
        stance_of(&tower(StructureKind::Beacon), (0.0, 1.0), PROJECTION),
        None
    );
}

#[test]
fn a_shot_kicks_it_away_from_where_it_went() {
    let mut one = tower(StructureKind::BoulderTower);
    one.kick(GridPoint { x: 5.0, y: 0.0 });
    let aim = project_grid_point(GridPoint { x: 1.0, y: 0.0 }, PROJECTION).x - PROJECTION.origin_x;
    let stance = stance_of(&one, (0.0, 1.0), PROJECTION).unwrap();
    assert!(stance.shift.0 * aim < 0.0 && stance.scale.y < 1.0);
    one.recoil = 1;
    let later = stance_of(&one, (0.5, 1.0), PROJECTION).unwrap();
    assert!(later.shift.0.abs() < stance.shift.0.abs());
}

#[test]
fn a_totem_only_squeezes_when_it_stings() {
    let mut one = tower(StructureKind::ResinTotem);
    one.kick(one.at());
    let stance = stance_of(&one, (0.0, 1.0), PROJECTION).unwrap();
    assert_eq!(stance.shift.0, 0.0);
    assert!(stance.scale.y < 1.0 && stance.scale.x > 1.0);
}

#[test]
fn a_shaken_one_swings_and_a_raised_one_bounces() {
    let widest = (1..=SHAKEN_TICKS)
        .flat_map(|ticks| (0..4).map(move |step| swing_of(ticks, f64::from(step) / 4.0).abs()))
        .fold(0.0, f64::max);
    assert!(widest > 0.005 && widest <= SWING);
    let mut one = tower(StructureKind::DartTower);
    let mut tallest = 0.0_f64;
    for left in 1..=RAISE_TICKS {
        one.rising = left;
        tallest = tallest.max(stance_of(&one, (0.0, 1.0), PROJECTION).unwrap().scale.y);
    }
    assert!(tallest > 1.05);
}

#[test]
fn a_stance_keeps_the_foot_where_it_is() {
    let layout = SpriteLayout {
        x: 10.0,
        y: 0.0,
        width: 20.0,
        height: 40.0,
    };
    let foot = ScreenPoint { x: 20.0, y: 40.0 };
    let scale = BodyScale { x: 1.5, y: 0.5 };
    let stance = Stance {
        shift: (0.0, 0.0),
        scale,
    };
    let drawn = posed(layout, foot, stance);
    assert_eq!((drawn.x, drawn.y), (5.0, 20.0));
    assert_eq!(drawn.y + drawn.height, 40.0);
}

#[test]
fn a_spent_mine_lies_flat_and_comes_up_when_it_is_loaded() {
    let mut one = tower(StructureKind::Mine);
    assert_eq!(stance_of(&one, (0.0, 1.0), PROJECTION), None);
    one.cooldown = 100;
    let spent = stance_of(&one, (0.0, 1.0), PROJECTION).unwrap();
    assert_eq!(spent.scale.y, SPENT);
    one.cooldown = 1;
    let loaded = stance_of(&one, (1.0, 1.0), PROJECTION).unwrap();
    assert!((loaded.scale.y - 1.0).abs() < 1e-9);
}
