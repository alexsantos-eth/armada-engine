use super::*;
use iso::player::{PLAYER_RUN_SPEED, PLAYER_SPEED};
use iso::projection::GridPoint;

const RADIUS: f64 = 60.0;

fn assert_close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-9,
        "expected {expected}, got {actual}"
    );
}

#[test]
fn the_centred_stick_is_idle() {
    let reading = stick_reading(0.0, 0.0, RADIUS, false);

    assert_eq!(reading.walk, GridPoint { x: 0.0, y: 0.0 });
    assert_eq!(reading.magnitude, 0.0);
    assert!(!reading.run);
}

#[test]
fn a_push_inside_the_deadzone_is_idle_too() {
    let reading = stick_reading(RADIUS * DEADZONE * 0.5, 0.0, RADIUS, false);

    assert_eq!(reading.walk, GridPoint { x: 0.0, y: 0.0 });
    assert_eq!(reading.magnitude, 0.0);
    assert!(!reading.run);
}

#[test]
fn full_deflection_right_matches_the_keyboard() {
    let reading = stick_reading(RADIUS, 0.0, RADIUS, false);

    assert_close(reading.walk.x, std::f64::consts::FRAC_1_SQRT_2);
    assert_close(reading.walk.y, -std::f64::consts::FRAC_1_SQRT_2);
    assert_eq!(reading.magnitude, 1.0);
    assert!(reading.run);
}

#[test]
fn full_deflection_up_matches_the_keyboard() {
    let reading = stick_reading(0.0, -RADIUS, RADIUS, false);

    assert_close(reading.walk.x, std::f64::consts::FRAC_1_SQRT_2);
    assert_close(reading.walk.y, std::f64::consts::FRAC_1_SQRT_2);
    assert_eq!(reading.magnitude, 1.0);
    assert!(reading.run);
}

#[test]
fn full_deflection_down_and_left_match_the_keyboard() {
    let down = stick_reading(0.0, RADIUS, RADIUS, false);
    let left = stick_reading(-RADIUS, 0.0, RADIUS, false);

    assert_close(down.walk.x, -std::f64::consts::FRAC_1_SQRT_2);
    assert_close(down.walk.y, -std::f64::consts::FRAC_1_SQRT_2);
    assert_close(left.walk.x, -std::f64::consts::FRAC_1_SQRT_2);
    assert_close(left.walk.y, std::f64::consts::FRAC_1_SQRT_2);
}

#[test]
fn half_a_deflection_is_analog() {
    let reading = stick_reading(RADIUS * 0.5, 0.0, RADIUS, false);

    assert_eq!(reading.magnitude, 0.5);
    assert!(!reading.run);
    assert_close(reading.walk.x.hypot(reading.walk.y), 0.5);
}

#[test]
fn the_deadzone_edge_walks_but_deep_inside_does_not() {
    let below = stick_reading(RADIUS * (DEADZONE - 0.01), 0.0, RADIUS, false);
    let above = stick_reading(RADIUS * (DEADZONE + 0.01), 0.0, RADIUS, false);

    assert_eq!(below.magnitude, 0.0);
    assert!(above.magnitude > 0.0);
}

#[test]
fn pushing_past_the_edge_clamps_to_full_speed() {
    let reading = stick_reading(RADIUS * 3.0, 0.0, RADIUS, false);

    assert_eq!(reading.magnitude, 1.0);
    assert!(reading.run);
}

#[test]
fn run_kicks_in_at_the_threshold() {
    let below = stick_reading(RADIUS * (RUN_THRESHOLD - 0.01), 0.0, RADIUS, false);
    let at = stick_reading(RADIUS * RUN_THRESHOLD, 0.0, RADIUS, false);

    assert!(!below.run);
    assert!(at.run);
}

#[test]
fn a_screen_diagonal_maps_to_a_world_axis() {
    let reading = stick_reading(
        RADIUS * std::f64::consts::FRAC_1_SQRT_2,
        -RADIUS * std::f64::consts::FRAC_1_SQRT_2,
        RADIUS,
        false,
    );

    assert_close(reading.walk.x, 1.0);
    assert_close(reading.walk.y, 0.0);
}

#[test]
fn the_walk_vector_never_exceeds_unit_length() {
    for dx in [-1.0, -0.5, 0.0, 0.5, 1.0] {
        for dy in [-1.0, -0.5, 0.0, 0.5, 1.0] {
            let reading = stick_reading(dx * RADIUS, dy * RADIUS, RADIUS, false);
            assert!(reading.walk.x.hypot(reading.walk.y) <= 1.0 + 1e-9);
        }
    }
}

#[test]
fn the_knob_is_clamped_to_the_base() {
    assert_eq!(clamp_offset(10.0, 0.0, RADIUS), (10.0, 0.0));

    let (x, y) = clamp_offset(RADIUS * 3.0, 0.0, RADIUS);
    assert_close(x, RADIUS);
    assert_eq!(y, 0.0);

    let (x, y) = clamp_offset(RADIUS, RADIUS, RADIUS);
    assert_close(x.hypot(y), RADIUS);
}

#[test]
fn the_speed_has_no_jump_where_running_starts() {
    let speed = |m: f64, was: bool| {
        let reading = stick_reading(RADIUS * m, 0.0, RADIUS, was);
        let full = if reading.run {
            PLAYER_RUN_SPEED
        } else {
            PLAYER_SPEED
        };
        reading.walk.x.hypot(reading.walk.y) * full
    };
    let below = speed(RUN_THRESHOLD - 1e-6, false);
    let at = speed(RUN_THRESHOLD, false);
    assert!((at - below).abs() < 1e-4, "{below} then {at}");
    assert_close(speed(1.0, false), PLAYER_RUN_SPEED);
    let mut last = 0.0;
    for step in 20..=100 {
        let now = speed(f64::from(step) / 100.0, false);
        assert!(now >= last, "the speed only grows with the push");
        last = now;
    }
}

#[test]
fn a_running_stick_keeps_running_until_it_drops_well_under_the_threshold() {
    let resting = stick_reading(RADIUS * (RUN_THRESHOLD - 0.05), 0.0, RADIUS, true);
    assert!(
        resting.run,
        "a thumb resting near the threshold keeps running"
    );
    let walking = stick_reading(RADIUS * (RUN_RELEASE - 0.01), 0.0, RADIUS, true);
    assert!(!walking.run);
    let fresh = stick_reading(RADIUS * (RUN_THRESHOLD - 0.05), 0.0, RADIUS, false);
    assert!(!fresh.run, "and a walking one does not start running there");
    assert_close(
        resting.walk.x.hypot(resting.walk.y) * PLAYER_RUN_SPEED,
        fresh.walk.x.hypot(fresh.walk.y) * PLAYER_SPEED,
    );
}

#[test]
fn world_direction_matches_the_keyboard_transform() {
    let right = world_direction(10.0, 0.0).expect("a direction");
    let up = world_direction(0.0, -10.0).expect("a direction");
    assert!((right.x - 0.5_f64.sqrt()).abs() < 1e-9);
    assert!((right.y + 0.5_f64.sqrt()).abs() < 1e-9);
    assert!((up.x - 0.5_f64.sqrt()).abs() < 1e-9);
    assert!((up.y - 0.5_f64.sqrt()).abs() < 1e-9);
}

#[test]
fn world_direction_of_nothing_is_none() {
    assert_eq!(world_direction(0.0, 0.0), None);
    assert_eq!(world_direction(f64::NAN, 1.0), None);
}
