//! Tests for the planet behind the loading screen: where the eye sits and how the bodies turn.

use super::*;

#[test]
fn the_planet_takes_its_share_of_the_short_side_on_a_wide_and_a_tall_screen() {
    for aspect in [16.0 / 9.0, 9.0 / 16.0, 1.0] {
        let distance = eye_for(aspect).z;
        let visible_height = 2.0 * distance * (FOVY / 2.0).tan();
        let short_side = visible_height * aspect.min(1.0);
        assert!(
            (2.0 / short_side - PLANET_SHARE).abs() < 1e-4,
            "aspect {aspect}"
        );
    }
}

#[test]
fn a_degenerate_screen_still_gets_an_eye_in_front_of_the_planet() {
    for aspect in [0.0, -1.0, f32::NAN, f32::INFINITY] {
        let eye = eye_for(aspect);
        assert!(eye.z.is_finite() && eye.z > 1.0);
        assert_eq!((eye.x, eye.y), (0.0, 0.0));
    }
}

#[test]
fn the_planets_body_is_scaled_to_radius_one_and_lifted() {
    let matrix = planet_matrix(0.0, 26.661);
    let lifted = matrix.transform_point3(Vec3::ZERO);
    assert!((lifted.y - LIFT).abs() < 1e-6);
    let edge = matrix.transform_vector3(vec3(26.661, 0.0, 0.0)).length();
    assert!((edge - 1.0).abs() < 1e-4);
}

#[test]
fn the_planet_keeps_turning() {
    let at = |seconds: f64| planet_matrix(seconds, 26.661).transform_point3(vec3(26.661, 0.0, 0.0));
    assert!((at(0.0) - at(1.0)).length() > 0.1, "the surface moves");
    let (lifted, _) = (at(0.0), 0);
    assert!((at(0.0) - lifted).length() < 1e-6, "it is deterministic");
}

#[test]
fn the_star_is_a_unit_vector_up_left_and_in_front() {
    let sun = sun();
    assert!((sun.length() - 1.0).abs() < 1e-6);
    assert!(sun.x < 0.0 && sun.y > 0.0 && sun.z > 0.0);
}

#[test]
fn the_lens_looks_at_the_planet_from_the_eye_without_a_target_yet() {
    let eye = eye_for(16.0 / 9.0);
    let lens = lens(eye);
    assert_eq!(lens.position, eye);
    assert_eq!(lens.target, Vec3::ZERO);
    assert!(lens.render_target.is_none());
    assert!(lens.z_far > super::super::sky::SKY_RADIUS + eye.z);
}

#[test]
fn the_planet_is_lit_by_the_star_and_the_halo_sits_on_the_planet() {
    let surface = surface();
    assert_eq!(surface.sun_dir, sun());
    assert_eq!(surface.emissive, 0.0);
    let halo = halo();
    let centre = halo.iter().map(|v| v.position).sum::<Vec3>() / 4.0;
    assert!((centre - vec3(0.0, LIFT, 0.0)).length() < 1e-5);
}

#[test]
fn the_planet_wears_a_stronger_violet_rim_than_in_space() {
    let rim = lighting().rim;
    assert!(rim.w > Lighting::for_star([255, 236, 200]).rim.w);
    assert!(rim.z > rim.x && rim.z > rim.y);
}

#[test]
fn the_rim_reaches_further_in_than_in_space_and_turns_lavender_at_the_outline() {
    let (lit, space) = (lighting(), Lighting::for_star([255, 236, 200]));
    assert!(lit.rim_edge.w < space.rim_edge.w);
    assert!(lit.rim_edge.x > lit.rim.x && lit.rim_edge.y > lit.rim.y);
    assert_eq!(space.rim_edge.truncate(), space.rim.truncate());
}
