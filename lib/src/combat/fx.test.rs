//! Tests for the light, the fire and the clay the fight throws.

use super::*;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 128.0,
    tile_height: 64.0,
    elevation_step: Some(64.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

const HERE: VoxelAt = VoxelAt {
    x: 2.5,
    y: 3.5,
    height: 1.0,
};

const EAST: GridPoint = GridPoint { x: 1.0, y: 0.0 };

/// The draws and the glows `fx` queues at `night`.
fn queued(fx: &Fx, night: f32) -> (usize, usize) {
    let (mut draws, mut glows) = (Vec::new(), Vec::new());
    fx.collect(PROJECTION, (&mut draws, &mut glows), night);
    (draws.len(), glows.len())
}

#[test]
fn an_explosion_lights_burns_and_leaves_nothing_behind() {
    let mut fx = Fx::default();
    fx.explode(HERE, 1.4);
    assert!(fx.live() > 40);
    let (draws, glows) = queued(&fx, 1.0);
    assert!(draws > 20 && glows > 30, "{draws} {glows}");
    assert_eq!(
        queued(&fx, 0.0),
        (draws + glows, 0),
        "by day it is all scene"
    );
    for _ in 0..40 {
        fx.advance(50.0);
    }
    assert_eq!(queued(&fx, 1.0), (0, 0));
    assert_eq!(fx.live(), 0);
}

#[test]
fn a_burst_of_light_is_a_lamp_that_dies_out() {
    let mut fx = Fx::default();
    fx.explode(HERE, 1.0);
    let first = fx.lamps()[0].light;
    fx.advance(150.0);
    assert!(fx.lamps()[0].light < first);
    for _ in 0..8 {
        fx.scorch(HERE, 0.0);
    }
    let lamps = fx.lamps();
    assert_eq!(lamps.len(), LAMPS_MAX);
    assert!(lamps[0].light >= lamps[1].light);
}

#[test]
fn every_blow_shows_something() {
    let recipes: [fn(&mut Fx); 13] = [
        |fx| fx.muzzle(ShotKind::Stone, HERE, EAST),
        |fx| fx.muzzle(ShotKind::Dart, HERE, EAST),
        |fx| fx.muzzle(ShotKind::Boulder, HERE, EAST),
        |fx| fx.trail(ShotKind::Stone, HERE, 50.0),
        |fx| fx.trail(ShotKind::Boulder, HERE, 50.0),
        |fx| {
            for _ in 0..3 {
                fx.trail(ShotKind::Dart, HERE, 50.0);
            }
        },
        |fx| fx.hit(HERE, EAST, 0x7a4aa8, true),
        |fx| fx.scorch(HERE, 1.0),
        |fx| fx.burst(HERE, 0x7a4aa8, 1.0),
        |fx| fx.dust(HERE, 1.0),
        |fx| fx.nova(HERE, 3.0),
        |fx| fx.pulse(HERE, 2.0),
        |fx| fx.glint(HERE),
    ];
    for (index, recipe) in recipes.into_iter().enumerate() {
        let mut fx = Fx::default();
        recipe(&mut fx);
        assert!(fx.live() > 0, "recipe {index}");
        let (draws, glows) = queued(&fx, 1.0);
        assert!(draws + glows > 0, "recipe {index}");
    }
}

#[test]
fn a_burning_raider_sheds_embers_now_and_then() {
    let mut fx = Fx::default();
    for _ in 0..60 {
        fx.smoulder(HERE, 16.0);
    }
    assert!((3..25).contains(&fx.live()));
}

#[test]
fn a_crowded_fight_never_goes_past_its_limits() {
    let mut fx = Fx::default();
    for _ in 0..40 {
        fx.explode(HERE, 2.0);
    }
    assert_eq!(fx.live(), MOTES_MAX);
    assert_eq!((fx.flashes.len(), fx.rings.len()), (FLASHES_MAX, RINGS_MAX));
}

#[test]
fn clay_falls_bounces_and_smoke_climbs() {
    let mut fx = Fx::default();
    fx.push(Look::Clay(1), HERE, [0.0; 3], (0.1, 1.0, 0.0, 9000.0));
    fx.push(Look::Smoke, HERE, [0.0; 3], (0.1, -0.1, 0.0, 9000.0));
    for _ in 0..40 {
        fx.advance(30.0);
    }
    assert!(fx.motes[0].at[2] >= HERE.height - 0.6 && fx.motes[0].at[2] < HERE.height);
    assert!(fx.motes[1].at[2] > HERE.height);
}

#[test]
fn a_bolt_runs_crooked_from_end_to_end_and_is_gone_in_a_blink() {
    let mut fx = Fx::default();
    let far = VoxelAt { x: 6.5, ..HERE };
    fx.bolt(&[HERE, far], AMBER);
    let points = fx.bolts[0].points.clone();
    let (first, last) = (points[0], points[points.len() - 1]);
    assert_eq!((first.x, last.x), (HERE.x, far.x));
    assert!(points.iter().any(|at| (at.y - HERE.y).abs() > 0.01));
    fx.advance(400.0);
    assert!(fx.bolts.is_empty());
    for _ in 0..BOLTS_MAX + 4 {
        fx.lightning(HERE, 1.2);
    }
    assert_eq!(fx.bolts.len(), BOLTS_MAX);
}

#[test]
fn the_breath_a_hard_blow_and_a_boon_all_show() {
    let shows: [fn(&mut Fx); 3] = [
        |fx| fx.breath(HERE, EAST, 3.0),
        |fx| fx.hard(HERE),
        |fx| fx.boon(HERE, LEAF),
    ];
    for show in shows {
        let mut fx = Fx::default();
        show(&mut fx);
        let (draws, glows) = queued(&fx, 1.0);
        assert!(draws + glows > 0);
    }
}
