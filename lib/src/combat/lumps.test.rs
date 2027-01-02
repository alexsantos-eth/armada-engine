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
        venom: 0.0,
    };
    let mut shot = Shot::at_raider(launch, &raider);
    let _ = shot.fly(&[raider]);
    shot
}

/// The draws and the glows of a shot of `kind`.
fn queued(kind: ShotKind) -> (usize, usize) {
    let (mut draws, mut glows) = (Vec::new(), Vec::new());
    let shot = shot(&catalog(), kind);
    collect_shot(&shot, 0.5, PROJECTION, (&mut draws, &mut glows));
    (draws.len(), glows.len())
}

#[test]
fn a_dart_trails_its_feathers_behind_its_point_along_the_arc() {
    let lumps = dart_lumps(&shot(&catalog(), ShotKind::Dart), 1.0);
    let (tail, tip) = (lumps[0], lumps[lumps.len() - 1]);
    assert!(tail.at.x < tip.at.x);
    assert!(tail.height < tip.height, "it climbs at first");
}

#[test]
fn a_stone_is_light_a_dart_is_clay_and_a_boulder_its_own_piece() {
    let (clay, light) = queued(ShotKind::Stone);
    assert!(clay == 0 && (4..=8).contains(&light), "{light}");
    assert_eq!(queued(ShotKind::Dart), (DART.len(), 0));
    assert_eq!(queued(ShotKind::Boulder), (0, 0));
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

#[test]
fn a_spark_on_its_way_to_the_player_drags_its_light() {
    let mut sparks = Sparks::default();
    sparks.drop(GridPoint { x: 1.5, y: 0.0 }, 0.0, 1);
    for _ in 0..16 {
        let _ = sparks.step(GridPoint { x: 0.0, y: 0.0 }, 0.0, 3.0);
    }
    let (mut draws, mut glows) = (Vec::new(), Vec::new());
    collect_spark(&sparks.list()[0], 0.5, PROJECTION, (&mut draws, &mut glows));
    assert!(sparks.list()[0].flies());
    assert_eq!((draws.len(), glows.len()), (1, 2 + 3 * ECHOES as usize));
}

#[test]
fn a_ball_of_fire_drags_its_flames_and_shines_brightest_ahead() {
    let mut glows = Vec::new();
    let hero = GridPoint { x: 0.0, y: 0.0 };
    collect_fireball(
        GridPoint { x: 1.35, y: 0.0 },
        (hero, 0.3),
        PROJECTION,
        &mut glows,
    );
    assert!(glows.len() > TAIL.0 as usize);
    let reds = |draw: &SpriteDraw| match &draw.kind {
        crate::assets::sprites::DrawKind::Glow { colour, .. } => colour.g,
        _ => 0.0,
    };
    assert!(
        reds(&glows[glows.len() - 1]) > 0.9,
        "the head is the hottest"
    );
}
