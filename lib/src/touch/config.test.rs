use super::*;

#[test]
fn a_full_push_runs_as_fast_as_the_keyboard() {
    let pushed = TOUCH.stick.read((60.0, 0.0), 60.0, false);
    assert!(pushed.run);
    assert!((pushed.walk.x.hypot(pushed.walk.y) - 1.0).abs() < 1e-9);
    assert_eq!(TOUCH.stick.speed(1.0), PLAYER_RUN_SPEED);
}

#[test]
fn the_controls_show_from_the_start_only_when_asked() {
    assert!(touch_controls(true).visible());
    assert!(!touch_controls(false).visible());
}
