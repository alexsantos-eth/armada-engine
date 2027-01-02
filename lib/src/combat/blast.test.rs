//! Tests for the explosions.

use super::*;
use crate::assets::sprites::DrawKind;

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

/// A blast of `radius` columns, `age` milliseconds after it starts.
fn blast(radius: f64, age: f64) -> Blast {
    let mut blast = Blast::new(HERE, radius, &mut Scatter::new(7));
    blast.advance(age);
    blast
}

/// How many draws it queues with the scene and with the lights.
fn queued(blast: &Blast, night: f32) -> (usize, usize) {
    let (mut draws, mut glows) = (Vec::new(), Vec::new());
    blast.collect(PROJECTION, (&mut draws, &mut glows), night);
    (draws.len(), glows.len())
}

/// How cold each puff is, and how high.
fn puffs_of(blast: &Blast) -> Vec<(f64, f64)> {
    let mut puffs = Vec::new();
    blast.each_puff(&mut |chunk, cold, _| puffs.push((cold, chunk.at.height)));
    puffs
}

#[test]
fn it_opens_with_light_and_ends_as_a_burn_on_the_ground() {
    let (burn, light) = queued(&blast(1.5, 20.0), 1.0);
    assert!(burn == 0 && light > RAYS);
    let (burn, _) = queued(&blast(1.5, 1200.0), 1.0);
    assert!(burn >= STREAKS);
    let (burn, rest) = queued(&blast(1.5, 2600.0), 1.0);
    assert!(burn >= STREAKS && rest == 0, "{burn} {rest}");
    let mut blast = blast(1.5, LIFE_MS - 10.0);
    assert!(!blast.advance(20.0), "nothing is left");
}

#[test]
fn its_fire_cools_to_charcoal_as_it_climbs() {
    let (young, old) = (puffs_of(&blast(1.5, 300.0)), puffs_of(&blast(1.5, 1150.0)));
    assert!(young.iter().all(|(cold, _)| *cold < 0.4));
    assert!(old.iter().all(|(cold, _)| *cold > 0.95));
    let high = |puffs: &[(f64, f64)]| puffs.iter().map(|one| one.1).sum::<f64>();
    assert!(high(&old) > high(&young));
}

#[test]
fn its_stones_land_on_the_ground_and_burn_there_a_while() {
    let blast = blast(1.5, 0.0);
    for stone in &blast.stones {
        let (at, down) = stone.flight(HERE.moved(0.0, 0.0, 0.25), HERE.height, 9.0);
        assert!(down && (at.height - HERE.height).abs() < 1e-6);
    }
    assert!(blast.embers().is_empty());
    let mut later = blast.clone();
    later.advance(1100.0);
    assert!(!later.embers().is_empty());
    later.advance(1800.0);
    assert!(later.embers().is_empty());
}

#[test]
fn a_wider_one_is_bigger_up_to_a_limit() {
    let reach = |radius: f64| {
        let mut far: f64 = 0.0;
        blast(radius, 600.0).each_rock(&mut |chunk, _, _| {
            far = far.max((chunk.at.x - HERE.x).hypot(chunk.at.y - HERE.y));
        });
        far
    };
    assert!(reach(1.0) < reach(1.5) && reach(1.5) <= 1.5);
    assert!(reach(9.0) <= WIDEST);
}

#[test]
fn its_rocks_come_out_brown_and_blacken() {
    assert_eq!(blackened(0.0), ROCK_TONE);
    assert_eq!(blackened(1.0), COAL_TONE);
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
    let (x, y) = ((px * by - bx * py) / whole, (ax * py - px * ay) / whole);
    (x.floor() + 0.5, y.floor() + 0.5)
}

#[test]
fn its_burn_its_glow_and_its_rays_are_never_under_the_ground_in_front() {
    use crate::assets::sprites::ground_key;
    use iso::scene_order::compare_draw_keys;
    for age in [70.0, 300.0, 900.0] {
        let blast = blast(1.8, age);
        let (mut draws, mut glows) = (Vec::new(), Vec::new());
        blast.collect_ground(PROJECTION, (&mut draws, &mut glows), 1.0);
        blast.collect_rays(PROJECTION, &mut glows);
        for draw in draws.iter().chain(&glows) {
            let DrawKind::Glow { quads, .. } = &draw.kind else {
                continue;
            };
            for corner in quads.iter().flat_map(|quad| quad.corners) {
                let (x, y) = block_under(corner);
                let block = ground_key(x, y, HERE.height, 0, PROJECTION.tile_height);
                assert!(
                    compare_draw_keys(&block, &draw.key).is_lt(),
                    "{age}: {x} {y}"
                );
            }
        }
    }
}
