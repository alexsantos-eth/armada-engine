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

fn at() -> VoxelAt {
    VoxelAt {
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
        assert_eq!(tongues[5].colours[0], 0xffd84a);
    }
}

#[test]
fn a_blob_is_a_body_and_a_lighter_crown_of_light() {
    let mut out = Vec::new();
    let colours = [0xffd84au32, 0xf5c038, 0xdca92c].map(|c| colour(c, 1.0));
    push_blob(key(), at(), 0.1, colours, projection(), &mut out);
    assert_eq!(out.len(), 2);
    let tones: Vec<Color> = out
        .iter()
        .map(|d| match &d.kind {
            DrawKind::Glow { colour, .. } => *colour,
            _ => panic!("a flame is light"),
        })
        .collect();
    assert_eq!(tones, vec![colours[1], colours[0]]);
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

#[test]
fn a_shine_has_a_halo_and_maybe_a_body() {
    let mut out = Vec::new();
    push_shine(
        key(),
        (10.0, 10.0),
        4.0,
        (colour(0xffe58a, 1.0), true),
        &mut out,
    );
    assert_eq!(out.len(), 2);
    push_shine(
        key(),
        (10.0, 10.0),
        4.0,
        (colour(0xffe58a, 1.0), false),
        &mut out,
    );
    assert_eq!(out.len(), 3);
    assert!(out.iter().all(|d| matches!(d.kind, DrawKind::Glow { .. })));
}

#[test]
fn a_dot_is_solid_inside_and_clear_at_its_rim() {
    let quads = dot((0.0, 0.0), (4.0, 4.0));
    assert!(quads.iter().step_by(2).all(|q| q.alphas == [1.0; 4]));
    let far = quads
        .iter()
        .flat_map(|q| q.corners)
        .map(|(x, y)| (x * x + y * y).sqrt())
        .fold(0.0, f64::max);
    assert!((far - 5.0).abs() < 1e-6);
}

#[test]
fn a_star_has_four_arms_that_fade_to_their_tips() {
    let arms = star((10.0, 20.0), 8.0, 0.0);
    assert_eq!(arms.len(), 4);
    for arm in &arms {
        assert_eq!(arm.corners[0], (10.0, 20.0));
        assert_eq!(arm.alphas[2], 0.0);
        let tip = arm.corners[2];
        let reach = ((tip.0 - 10.0).powi(2) + (tip.1 - 20.0).powi(2)).sqrt();
        assert!((reach - 8.0).abs() < 1e-9);
    }
}

#[test]
fn a_leaf_is_two_halves_that_narrow_as_it_turns_edge_on() {
    let width = |flip: f64| {
        let [upper, lower] = leaf((0.0, 0.0), 20.0, 0.0, flip);
        assert_eq!((upper.len(), lower.len()), (3, 3));
        let reach = |half: &Vec<GlowQuad>| {
            half.iter()
                .flat_map(|q| q.corners)
                .map(|(_, y)| y.abs())
                .fold(0.0, f64::max)
        };
        reach(&upper) + reach(&lower)
    };
    assert!(width(0.0) > 4.0 * width(1.5));
    assert!((width(0.0) - width(std::f64::consts::PI)).abs() < 1e-9);
}

#[test]
fn a_small_dot_needs_fewer_points_than_a_large_one() {
    assert_eq!(outline_points(0.0), 8);
    assert_eq!(outline_points(1.0), 8);
    assert_eq!(outline_points(200.0), 22);
    let middling = outline_points(6.0);
    assert!(middling > 8 && middling < 22);
    assert_eq!(dot((0.0, 0.0), (1.0, 1.0)).len(), 16);
}
