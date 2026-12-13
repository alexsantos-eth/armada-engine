use super::*;
use crate::rendering::grade::{DAWN_GRADE, DAY_GRADE, NIGHT_GRADE, SUNSET_GRADE};
use iso::projection::ProjectionConfig;

fn projection() -> ProjectionConfig {
    ProjectionConfig {
        tile_width: 320.0,
        tile_height: 160.0,
        elevation_step: Some(110.0),
        origin_x: 0.0,
        origin_y: 0.0,
    }
}

fn spot(x: f64, y: f64) -> FireSpot {
    FireSpot {
        x,
        y,
        ground: 0.0,
        light: 1.0,
        steady: false,
        tint: None,
        shadows: true,
    }
}

#[test]
fn the_light_is_faint_by_day_and_full_at_night() {
    assert!((light_response(&DAY_GRADE) - DAY_RESPONSE * NIGHT_RESPONSE).abs() < 1e-6);
    assert!((light_response(&NIGHT_GRADE) - NIGHT_RESPONSE).abs() < 0.01);
    let dusk = light_response(&SUNSET_GRADE);
    let dawn = light_response(&DAWN_GRADE);
    assert!(dusk > dawn && dawn > DAY_RESPONSE * NIGHT_RESPONSE && dusk < NIGHT_RESPONSE);
}

#[test]
fn the_flicker_stays_within_its_band_and_moves() {
    let samples: Vec<f32> = (0..400).map(|i| flicker(i as f64 * 25.0, 0.3)).collect();
    assert!(samples.iter().all(|f| (0.8..=1.2).contains(f)));
    let (lo, hi) = samples
        .iter()
        .fold((f32::MAX, f32::MIN), |(lo, hi), f| (lo.min(*f), hi.max(*f)));
    assert!(hi - lo > 0.1, "the flame should breathe");
}

#[test]
fn only_the_eight_nearest_fires_become_lamps() {
    let projection = projection();
    let spots: Vec<FireSpot> = (0..12).map(|i| spot(f64::from(i) * 3.0, 0.0)).collect();
    let lights = fire_lights(&spots, 0.0, projection, 1.0, (0.0, 0.0));
    assert_eq!(lights.len(), MAX_FIRE_LIGHTS);
    let far = lights.iter().map(|l| l.x).fold(f32::MIN, f32::max);
    let kept = project_grid_point(GridPoint { x: 21.0, y: 0.0 }, projection).x as f32;
    assert!(far <= kept + 1.0, "the farthest fires were dropped");
}

#[test]
fn a_lamp_sits_above_the_coals_and_scales_with_the_response() {
    let projection = projection();
    let at = project_grid_point(GridPoint { x: 4.0, y: 2.0 }, projection);
    let lit = fire_lights(&[spot(4.0, 2.0)], 0.0, projection, 1.0, (0.0, 0.0))[0];
    let dim = fire_lights(&[spot(4.0, 2.0)], 0.0, projection, 0.5, (0.0, 0.0))[0];
    assert!((f64::from(lit.x) - at.x).abs() < 1e-3);
    assert!(f64::from(lit.y) < at.y, "above the ground is up the screen");
    assert!((dim.intensity * 2.0 - lit.intensity).abs() < 1e-5);
}

#[test]
fn a_fire_just_off_screen_still_counts_but_a_far_one_does_not() {
    let screen = (1200.0, 760.0);
    let margin = LIGHT_MARGIN_TILES * 320.0;
    assert!(near_view((600.0, 300.0), screen, margin));
    assert!(near_view((-margin + 1.0, 300.0), screen, margin));
    assert!(near_view((600.0, screen.1 + margin - 1.0), screen, margin));
    assert!(!near_view((-margin - 1.0, 300.0), screen, margin));
    assert!(!near_view((600.0, screen.1 + margin + 1.0), screen, margin));
}

#[test]
fn the_margin_reaches_further_than_the_light_does() {
    // The light reaches `FIRE_RADIUS_TILES` over the ground, at most that many tiles of width
    // across the screen.
    const { assert!(LIGHT_MARGIN_TILES > FIRE_RADIUS_TILES as f64) };
}

#[test]
fn a_stronger_light_burns_brighter_and_reaches_further() {
    let projection = projection();
    let at = |light| FireSpot {
        light,
        ..spot(4.0, 2.0)
    };
    let base = fire_lights(&[at(1.0)], 0.0, projection, 1.0, (0.0, 0.0))[0];
    let strong = fire_lights(&[at(2.0)], 0.0, projection, 1.0, (0.0, 0.0))[0];
    assert!((strong.intensity - 2.0 * base.intensity).abs() < 1e-5);
    assert!(strong.radius > base.radius);
}

#[test]
fn a_lamp_that_only_glows_shapes_no_faces() {
    let glow = FireLight {
        x: 0.0,
        y: 0.0,
        intensity: 1.0,
        radius: 2.0,
        tint: BLOOM_TINT,
        glow_only: true,
    };
    let fire = FireLight {
        glow_only: false,
        ..glow
    };
    assert_eq!(at_night(&[glow, fire], 1.0), vec![fire]);
}
