//! Tests for the flames drawn as light: their blobs, how they flicker and what shines.

use super::*;
use crate::assets::sprites::DrawKind;

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

fn key() -> DrawKey {
    DrawKey {
        depth: 1.0,
        layer: 0,
    }
}

fn at() -> AirPoint {
    AirPoint {
        x: 3.0,
        y: 4.0,
        height: 1.0,
    }
}

#[test]
fn flames_flicker_with_time_but_repeat_for_the_same_instant() {
    assert_eq!(flames(1234.0, 0.3), flames(1234.0, 0.3));
    assert_ne!(flames(1234.0, 0.3), flames(1500.0, 0.3));
    assert_ne!(flames(800.0, 0.1), flames(800.0, 0.6));
}

#[test]
fn flames_cool_and_shrink_as_they_climb_off_a_bed_of_coals() {
    for time in [0.0, 333.0, 1700.0, 4242.0] {
        let all = flames(time, 0.2);
        assert_eq!(all.len(), COALS + TONGUES);
        assert!(all.iter().all(|f| f.size >= 0.0 && f.height >= 0.0));
        assert!(all.windows(2).all(|pair| pair[0].cold >= pair[1].cold));
        let (young, old) = (all[all.len() - 1], all[0]);
        assert!(young.cold < 0.3 && old.cold > 0.6);
        assert!(old.height > young.height && old.size < SWELL.0 / 2.0);
    }
}

#[test]
fn a_flame_never_jumps_from_one_moment_to_the_next() {
    let widest = |time: f64| flames(time, 0.0).iter().map(|f| f.size).fold(0.0, f64::max);
    for step in 0..200 {
        let time = f64::from(step) * 16.0;
        assert!((widest(time + 16.0) - widest(time)).abs() < 0.03);
    }
}

/// The widest spread of a light on the screen, its halo aside.
fn width(draws: &[SpriteDraw]) -> f64 {
    let across: Vec<f64> = draws
        .iter()
        .flat_map(|d| match &d.kind {
            DrawKind::Glow { quads, .. } => quads.clone(),
            _ => Vec::new(),
        })
        .flat_map(|q| q.corners)
        .map(|c| c.0)
        .collect();
    let most = across.iter().copied().fold(f64::MIN, f64::max);
    most - across.iter().copied().fold(f64::MAX, f64::min)
}

#[test]
fn a_cinder_is_a_block_in_its_light_that_shrinks_until_it_is_gone() {
    let cinder = |spent: f64| {
        let mut out = Vec::new();
        let look = (cinder_tones(spent), 0.3);
        push_cinder((key(), at()), (0.1, spent), look, projection(), &mut out);
        out
    };
    assert!(cinder(0.0).len() > 1, "its light and its tones");
    assert!(width(&cinder(0.0)) > width(&cinder(0.8)));
    let red = cinder_tones(1.0)[0];
    assert!(red.g < cinder_tones(0.0)[0].g, "it cools");
}

#[test]
fn ash_grows_out_of_the_fire_and_shrinks_away_darker_at_night() {
    let ash = |spent: f64, night: f32| {
        let mut out = Vec::new();
        push_ash(
            (key(), at()),
            (0.1, spent),
            (0.3, night),
            projection(),
            &mut out,
        );
        out
    };
    assert!(width(&ash(0.25, 0.0)) > width(&ash(0.0, 0.0)));
    assert!(width(&ash(0.25, 0.0)) > width(&ash(0.9, 0.0)));
    assert!(ash(1.0, 0.0).is_empty());
    let first = |draws: Vec<SpriteDraw>| match draws[0].kind {
        DrawKind::Glow { colour, .. } => colour.r,
        _ => panic!("ash is drawn with the lights"),
    };
    assert!(first(ash(0.6, 1.0)) < first(ash(0.6, 0.0)));
}

#[test]
fn a_fire_is_its_blocks_of_light_and_a_smaller_one_sits_lower() {
    let mut big = Vec::new();
    push_fire(
        key(),
        at(),
        (1.0, 1.0),
        (900.0, 0.4),
        projection(),
        &mut big,
    );
    assert!(big.len() > COALS + TONGUES);
    let top = |draws: &[SpriteDraw]| {
        draws
            .iter()
            .flat_map(|d| match &d.kind {
                DrawKind::Glow { quads, .. } => quads.clone(),
                _ => Vec::new(),
            })
            .flat_map(|q| q.corners)
            .map(|c| c.1)
            .fold(f64::MAX, f64::min)
    };
    let mut small = Vec::new();
    push_fire(
        key(),
        at(),
        (0.5, 0.5),
        (900.0, 0.4),
        projection(),
        &mut small,
    );
    assert!(top(&small) > top(&big));
}
