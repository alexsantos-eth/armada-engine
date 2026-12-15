//! Tests for the space HUD's button pose.

use super::*;

#[test]
fn the_idle_button_swells_around_its_size() {
    assert_eq!(swell_at(0.0), 1.0);
    for ms in [100.0, 400.0, 900.0, 5000.0] {
        assert!((swell_at(ms) - 1.0).abs() <= SWELL + f32::EPSILON);
    }
}

#[test]
fn a_held_button_sinks_and_shrinks() {
    let (offset, scale, piece) = action_pose(true, 1.03);
    assert_eq!(piece, "action_pressed");
    assert_eq!(offset, (4.0, 5.0));
    assert!(scale.0 < 1.0 && scale.1 < 1.0);
}

#[test]
fn a_free_button_follows_the_swell() {
    assert_eq!(
        action_pose(false, 1.03),
        ((0.0, 0.0), (1.03, 1.03), "action")
    );
}
