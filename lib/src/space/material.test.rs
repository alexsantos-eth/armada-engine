use super::*;

#[test]
fn the_sun_points_from_the_object_to_the_star() {
    let origin = vec3(100.0, 0.0, 0.0);
    let star_is_at = -origin;
    let at = vec3(0.0, 0.0, 0.0);
    let dir = sun_direction(at, origin);
    assert!((dir.length() - 1.0).abs() < 1e-5);
    assert!((dir - (star_is_at - at).normalize()).length() < 1e-5);
}

#[test]
fn an_object_on_the_star_still_gets_a_unit_direction() {
    let dir = sun_direction(Vec3::ZERO, Vec3::ZERO);
    assert!((dir.length() - 1.0).abs() < 1e-5);
}

#[test]
fn a_warm_star_warms_the_sun_and_keeps_it_below_white() {
    let warm = Lighting::for_star([255, 180, 90]);
    assert!(warm.sun_color.x > warm.sun_color.z);
    let white = Lighting::for_star([255, 255, 255]);
    assert!(white.sun_color.max_element() <= 1.0);
    assert!(white.ambient_top.y > white.ambient_bottom.y);
}
