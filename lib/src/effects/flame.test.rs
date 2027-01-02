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
fn flames_taper_from_a_broad_base_to_a_yellow_tip() {
    for time in [0.0, 333.0, 1700.0, 4242.0] {
        let tongues = flames(time, 0.2);
        assert!(tongues.iter().all(|f| f.size > 0.0 && f.height >= 0.0));
        assert!(tongues[0].size > tongues[5].size);
        assert!(tongues[5].height > tongues[0].height);
        assert_eq!(tongues[5].colours.0, 0xffd84a);
    }
}

#[test]
fn a_blob_is_a_body_and_a_lighter_crown_of_light() {
    let mut out = Vec::new();
    let (crown, body) = opaque((0xffd84a, 0xf5c038));
    TONGUE.push(key(), (at(), 0.1), (crown, body), projection(), &mut out);
    assert_eq!(out.len(), 2);
    let tones: Vec<Color> = out
        .iter()
        .map(|d| match &d.kind {
            DrawKind::Glow { colour, .. } => *colour,
            _ => panic!("a flame is light"),
        })
        .collect();
    assert_eq!(tones, vec![body, crown]);
}

#[test]
fn a_fire_is_two_blobs_per_flame_and_a_smaller_one_sits_lower() {
    let mut big = Vec::new();
    push_fire(
        key(),
        at(),
        (1.0, 1.0),
        (900.0, 0.4),
        projection(),
        &mut big,
    );
    assert_eq!(big.len(), flames(0.0, 0.0).len() * 2);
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
