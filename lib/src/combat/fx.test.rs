//! Tests for the light, the fire and the clay the fight throws.

use super::*;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 128.0,
    tile_height: 64.0,
    elevation_step: Some(64.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

const HERE: AirPoint = AirPoint {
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
fn an_explosion_lights_up_and_leaves_nothing_behind() {
    let mut fx = Fx::default();
    fx.explode(HERE, 1.4);
    assert_eq!(fx.blasts.len(), 1);
    fx.advance(300.0);
    let (draws, glows) = queued(&fx, 1.0);
    assert!(draws == 0 && glows > 100, "{draws} {glows}");
    assert_eq!(
        queued(&fx, 0.0),
        (draws + glows, 0),
        "by day it is all scene"
    );
    for _ in 0..80 {
        fx.advance(50.0);
    }
    assert_eq!(queued(&fx, 1.0), (0, 0));
    assert_eq!((fx.live(), fx.blasts.len()), (0, 0));
}

#[test]
fn only_the_light_of_a_storm_is_cold() {
    let mut fx = Fx::default();
    fx.lightning(HERE, 1.0);
    assert!(fx.lamps().iter().all(|lamp| lamp.cold));
    let mut fx = Fx::default();
    fx.bolt(&[HERE, HERE], AMBER);
    fx.breath(HERE, EAST, 2.0);
    assert!(fx.lamps().iter().all(|lamp| !lamp.cold));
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

/// The wake left by a player of trail `rank` that runs two columns to the east.
fn wake_of(rank: u8) -> Fx {
    let mut fx = Fx::default();
    for step in 0..=20 {
        let x = HERE.x + 0.1 * f64::from(step);
        fx.wake(AirPoint { x, ..HERE }, rank);
        fx.advance(16.0);
    }
    fx
}

#[test]
fn the_wake_hangs_all_along_the_way_of_the_player_as_wide_as_its_body() {
    let (first, last) = (wake_of(1), wake_of(5));
    assert!(first.live() > 25 && last.live() > first.live() * 3 / 2);
    let spread = |axis: usize| {
        let along = last.motes.iter().map(|mote| mote.at[axis]);
        along.clone().fold(f64::MIN, f64::max) - along.fold(f64::MAX, f64::min)
    };
    assert!(spread(0) > 1.6, "along the way");
    assert!((0.25..0.9).contains(&spread(1)), "to the sides");
    assert!(spread(2) > 0.4, "up the body");
    let slow = |mote: &Mote| mote.speed[0].hypot(mote.speed[1]) < 0.9;
    assert!(
        last.motes.iter().all(slow),
        "it hangs, it does not shoot out"
    );
}

#[test]
fn a_leap_or_a_rest_leaves_no_wake() {
    let mut fx = Fx::default();
    fx.wake(HERE, 5);
    fx.wake(
        AirPoint {
            x: HERE.x + 9.0,
            ..HERE
        },
        5,
    );
    fx.rest_wake();
    fx.wake(HERE, 5);
    assert_eq!(fx.live(), 0);
}

#[test]
fn the_fire_of_the_wisp_leaves_smoke_that_climbs() {
    let mut fx = Fx::default();
    fx.scorch(HERE, 1.4);
    let smoke = |fx: &Fx| {
        let lumps: Vec<f64> = fx
            .motes
            .iter()
            .filter(|mote| mote.look == Look::Soot)
            .map(|mote| mote.at[2])
            .collect();
        (lumps.len(), lumps.iter().sum::<f64>() / lumps.len() as f64)
    };
    let (count, low) = smoke(&fx);
    assert!(count >= 5 && fx.motes.iter().any(|mote| mote.age_ms < 0.0));
    for _ in 0..28 {
        fx.advance(20.0);
    }
    let (left, high) = smoke(&fx);
    assert_eq!(left, count);
    assert!(high > low + 0.15, "{low} -> {high}");
}

#[test]
fn a_crowded_fight_never_goes_past_its_limits() {
    let mut fx = Fx::default();
    for _ in 0..40 {
        fx.explode(HERE, 2.0);
    }
    assert_eq!(fx.live(), MOTES_MAX);
    assert_eq!((fx.flashes.len(), fx.rings.len()), (FLASHES_MAX, RINGS_MAX));
    assert_eq!(fx.blasts.len(), BLASTS_MAX);
}

#[test]
fn clay_falls_bounces_and_smoke_climbs() {
    let mut fx = Fx::default();
    fx.push(Look::Clay(1), HERE, [0.0; 3], (0.1, 1.0, 0.0, 9000.0));
    fx.push(Look::Soot, HERE, [0.0; 3], (0.1, -0.1, 0.0, 9000.0));
    for _ in 0..40 {
        fx.advance(30.0);
    }
    assert!(
        (fx.motes[0].at[2] - HERE.height).abs() < 0.01,
        "it rests on the block"
    );
    assert!(fx.motes[1].at[2] > HERE.height);
}

#[test]
fn a_bolt_runs_crooked_from_end_to_end_and_is_gone_in_a_blink() {
    let mut fx = Fx::default();
    let far = AirPoint { x: 6.5, ..HERE };
    fx.bolt(&[HERE, far], AMBER);
    let points = fx.bolts[0].points.clone();
    let (first, last) = (points[0], points[points.len() - 1]);
    assert_eq!((first.x, last.x), (HERE.x, far.x));
    assert!(points.iter().any(|at| (at.y - HERE.y).abs() > 0.01));
    let shards = |fx: &Fx| {
        let all = fx.motes.iter();
        all.filter(|one| matches!(one.look, Look::Shard(_))).count()
    };
    let struck = shards(&fx);
    assert!(struck <= 4, "a clean line while it lasts");
    fx.advance(231.0);
    assert!(fx.bolts.is_empty());
    assert!(shards(&fx) > struck, "it crumbles as it goes out");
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

/// The centre of the block of the ground of `HERE` drawn at a point of the screen.
fn block_under((sx, sy): (f64, f64)) -> (f64, f64) {
    let on = |x, y| {
        let height = HERE.height;
        AirPoint { x, y, height }.on_screen(PROJECTION)
    };
    let (o, a, b) = (on(0.0, 0.0), on(1.0, 0.0), on(0.0, 1.0));
    let (ax, ay, bx, by) = (a.0 - o.0, a.1 - o.1, b.0 - o.0, b.1 - o.1);
    let (px, py, whole) = (sx - o.0, sy - o.1, ax * by - bx * ay);
    let x = (px * by - bx * py) / whole;
    let y = (ax * py - px * ay) / whole;
    (x.floor() + 0.5, y.floor() + 0.5)
}

#[test]
fn what_flies_over_a_level_ground_is_never_under_the_blocks_in_front() {
    use crate::assets::sprites::ground_key;
    use iso::scene_order::compare_draw_keys;
    let mut fx = Fx::default();
    fx.nova(HERE, 3.0);
    fx.hit(HERE, EAST, 1, true);
    for _ in 0..6 {
        fx.advance(40.0);
    }
    let mut glows = Vec::new();
    for ring in &fx.rings {
        ring.collect(PROJECTION, &mut glows);
    }
    let mut near = 0;
    for draw in &glows {
        let crate::assets::sprites::DrawKind::Glow { quads, .. } = &draw.kind else {
            continue;
        };
        for (sx, sy) in quads.iter().flat_map(|quad| quad.corners) {
            let (x, y) = block_under((sx, sy));
            let block = ground_key(x, y, HERE.height, 0, PROJECTION.tile_height);
            assert!(compare_draw_keys(&block, &draw.key).is_lt(), "{x} {y}");
            near += usize::from(x + y < HERE.x + HERE.y - 2.0);
        }
    }
    assert!(near > 4, "some of it runs towards the viewer");
    let landed = fx.motes.iter().filter(|mote| mote.weight > 0.0);
    assert!(landed.clone().all(|mote| mote.at[2] >= HERE.height));
}
