//! Tests for the clay of what flies and of the sparks.

use iso::combat::{CombatCatalog, Launch, Raider, RaiderKind, Sparks};
use iso::grid::WorldCoord;

use super::*;
use crate::combat::build::tests::catalog;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 128.0,
    tile_height: 64.0,
    elevation_step: Some(64.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

fn shot(catalog: &CombatCatalog, kind: ShotKind) -> Shot {
    let cell = WorldCoord { x: 5, y: 0 };
    let raider = Raider::risen(1, catalog.raider(RaiderKind::Grunt), cell, 0, 1);
    let launch = Launch {
        kind,
        from: GridPoint { x: 0.0, y: 0.0 },
        height: 0.5,
        damage: 1.0,
        splash: 0.0,
    };
    let mut shot = Shot::at_raider(launch, &raider);
    let _ = shot.fly(&[raider]);
    shot
}

#[test]
fn a_dart_trails_its_shaft_behind_its_point() {
    let catalog = catalog();
    let lumps = shot_lumps(&shot(&catalog, ShotKind::Dart), 1.0);
    let point = lumps.last().unwrap();
    assert_eq!(point.colour, POINT);
    assert!(lumps[0].at.x < point.at.x);
}

#[test]
fn a_boulder_is_left_to_its_own_piece() {
    let catalog = catalog();
    assert!(shot_lumps(&shot(&catalog, ShotKind::Boulder), 0.5).is_empty());
    assert_eq!(shot_lumps(&shot(&catalog, ShotKind::Stone), 0.5).len(), 2);
}

#[test]
fn richer_sparks_shine_in_another_tone() {
    assert_eq!(spark_step(1), 0);
    assert_eq!(spark_step(5), 1);
    assert_eq!(spark_step(30), 2);
}

#[test]
fn a_spark_is_a_bead_with_a_halo_and_a_glint() {
    let mut sparks = Sparks::default();
    sparks.drop(GridPoint { x: 1.0, y: 1.0 }, 0.0, 5);
    let (mut draws, mut glows) = (Vec::new(), Vec::new());
    collect_spark(&sparks.list()[0], 0.5, PROJECTION, (&mut draws, &mut glows));
    assert_eq!((draws.len(), glows.len()), (1, 2));
}
