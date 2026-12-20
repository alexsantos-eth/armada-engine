//! Tests for the flames drawn as light: their outline, their bands and how they flicker.

use super::*;
use crate::assets::sprites::DrawKind;
use iso::scene_order::DrawKey;

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 64.0,
        tile_height: 32.0,
        elevation_step: Some(16.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

fn tongue() -> Tongue {
    Tongue {
        foot: (100.0, 200.0),
        half_width: 10.0,
        height: 40.0,
        lean: 0.0,
        ripple: 0.0,
    }
}

fn key() -> DrawKey {
    DrawKey {
        depth: 1.0,
        layer: 0,
    }
}

#[test]
fn a_tongue_rises_from_its_foot_to_a_tip_its_height_above() {
    let points = outline(&tongue(), (1.0, 1.0));
    let top = points.iter().map(|p| p.1).fold(f64::MAX, f64::min);
    let bottom = points.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    assert!((top - 160.0).abs() < 1.0, "tip at {top}");
    assert!(bottom <= 200.0 && bottom > 195.0, "foot at {bottom}");
    let widest = points
        .iter()
        .map(|p| (p.0 - 100.0).abs())
        .fold(0.0, f64::max);
    assert!(widest <= 10.0 * 1.2 + 1e-9);
}

#[test]
fn a_leaning_tongue_carries_its_tip_sideways() {
    let leaning = Tongue {
        lean: 8.0,
        ..tongue()
    };
    let tip = |t: &Tongue| {
        let points = outline(t, (1.0, 1.0));
        *points
            .iter()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("an outline")
    };
    assert!(tip(&leaning).0 > tip(&tongue()).0 + 6.0);
}

#[test]
fn every_band_is_a_solid_fan_with_a_soft_rim() {
    let quads = band_quads(&tongue(), (1.0, 1.0), 0.8);
    assert_eq!(quads.len(), outline(&tongue(), (1.0, 1.0)).len() * 2);
    assert!(quads.iter().step_by(2).all(|q| q.alphas == [0.8; 4]));
    assert!(
        quads
            .iter()
            .skip(1)
            .step_by(2)
            .all(|q| q.alphas == [0.8, 0.0, 0.0, 0.8])
    );
}

#[test]
fn a_tongue_is_drawn_rim_first_and_hottest_last() {
    let mut out = Vec::new();
    push_tongue(key(), &tongue(), 1.0, &mut out);
    assert_eq!(out.len(), BANDS.len());
    let reds: Vec<f32> = out
        .iter()
        .map(|d| match &d.kind {
            DrawKind::Glow { colour, .. } => colour.b,
            _ => panic!("a flame is light"),
        })
        .collect();
    // From the red rim to the nearly white core, every band holds more blue than the last.
    assert!(reds.windows(2).all(|w| w[0] < w[1]));
}

#[test]
fn a_fire_flickers_with_time_but_repeats_for_the_same_instant() {
    let at = VoxelAt {
        x: 3.0,
        y: 4.0,
        height: 1.0,
    };
    let at_time = |time: f64, phase: f64| fire_tongues(at, 1.0, time, phase, projection());
    assert_eq!(at_time(1234.0, 0.3), at_time(1234.0, 0.3));
    assert_ne!(at_time(1234.0, 0.3), at_time(1500.0, 0.3));
    assert_ne!(at_time(800.0, 0.1), at_time(800.0, 0.6));
    for time in [0.0, 333.0, 1700.0, 4242.0] {
        let tongues = at_time(time, 0.2);
        assert!(tongues.len() >= 3);
        // The middle tongue is the tallest of the three that stand on the coals.
        assert!(tongues[2].height > tongues[0].height && tongues[2].height > tongues[1].height);
    }
}

#[test]
fn a_smaller_fire_has_smaller_tongues() {
    let at = VoxelAt {
        x: 3.0,
        y: 4.0,
        height: 1.0,
    };
    let big = fire_tongues(at, 1.0, 900.0, 0.4, projection());
    let small = fire_tongues(at, 0.5, 900.0, 0.4, projection());
    assert!(small[2].height < big[2].height && small[2].half_width < big[2].half_width);
}

#[test]
fn a_candle_a_wisp_and_a_shine_are_all_light() {
    let at = VoxelAt {
        x: 3.0,
        y: 4.0,
        height: 1.0,
    };
    let mut out = Vec::new();
    push_candle(key(), at, (500.0, 0.2), projection(), &mut out);
    assert_eq!(out.len(), BANDS.len());
    push_wisp(key(), at, 0.5, 500.0, projection(), &mut out);
    assert_eq!(out.len(), BANDS.len() * 2 + 1);
    push_shine(key(), (10.0, 10.0), 4.0, colour(0xffe58a, 1.0), &mut out);
    assert_eq!(out.len(), BANDS.len() * 2 + 3);
    assert!(out.iter().all(|d| matches!(d.kind, DrawKind::Glow { .. })));
}

#[test]
fn a_dot_is_solid_inside_and_clear_at_its_rim() {
    let quads = dot((0.0, 0.0), 5.0);
    assert!(quads.iter().step_by(2).all(|q| q.alphas == [1.0; 4]));
    let far = quads
        .iter()
        .flat_map(|q| q.corners)
        .map(|(x, y)| (x * x + y * y).sqrt())
        .fold(0.0, f64::max);
    assert!((far - 8.0).abs() < 1e-6);
}
