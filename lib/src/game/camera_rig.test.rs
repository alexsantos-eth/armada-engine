use super::*;

const SIZE: (f32, f32) = (960.0, 600.0);

fn held_pan(dx: f32, dy: f32) -> CameraInput {
    CameraInput {
        pan: (dx, dy),
        pan_held: true,
        ..CameraInput::default()
    }
}

fn run(rig: &mut CameraRig, input: CameraInput, frames: usize) {
    for _ in 0..frames {
        rig.step(input, 16.0, SIZE);
    }
}

#[test]
fn a_new_rig_is_at_rest() {
    let rig = CameraRig::default();
    assert!(rig.at_rest());
    assert_eq!(rig.zoom(), 1.0);
}

#[test]
fn dragging_is_clamped_to_the_limit() {
    let mut rig = CameraRig::default();
    run(&mut rig, held_pan(500.0, -500.0), 4);
    assert_eq!(rig.offset(SIZE), (SIZE.0 * PAN_LIMIT, -SIZE.1 * PAN_LIMIT));
}

#[test]
fn release_returns_to_rest_with_an_overshoot() {
    let mut rig = CameraRig::default();
    run(&mut rig, held_pan(10.0, 0.0), 12);
    let held = rig.offset(SIZE).0;
    assert!(held > 0.0);
    let mut crossed = false;
    for _ in 0..240 {
        rig.step(CameraInput::default(), 16.0, SIZE);
        crossed |= rig.offset(SIZE).0 < 0.0;
    }
    assert!(crossed, "the spring should swing past the origin");
    assert!(rig.at_rest());
}

#[test]
fn zoom_is_clamped_and_springs_back_with_a_bounce() {
    let mut rig = CameraRig::default();
    let zoom_in = CameraInput {
        zoom_factor: 1.5,
        zoom_held: true,
        ..CameraInput::default()
    };
    run(&mut rig, zoom_in, 10);
    assert_eq!(rig.zoom(), MAX_ZOOM);
    let mut undershot = false;
    for _ in 0..240 {
        rig.step(CameraInput::default(), 16.0, SIZE);
        undershot |= rig.zoom() < 1.0;
    }
    assert!(undershot);
    assert!(rig.at_rest());
}

#[test]
fn zooming_out_stops_at_the_minimum() {
    let mut rig = CameraRig::default();
    let zoom_out = CameraInput {
        zoom_factor: 0.5,
        zoom_held: true,
        ..CameraInput::default()
    };
    run(&mut rig, zoom_out, 10);
    assert_eq!(rig.zoom(), MIN_ZOOM);
}

#[test]
fn wheel_notches_scale_the_zoom() {
    assert!(wheel_factor(1.0) > 1.0);
    assert!(wheel_factor(-1.0) < 1.0);
    assert_eq!(wheel_factor(0.0), 1.0);
    assert_eq!(wheel_factor(50.0), wheel_factor(1.0));
}

impl super::CameraRig {
    pub(crate) fn at_rest(&self) -> bool {
        self.offset == (0.0, 0.0) && self.zoom == 1.0
    }
}

fn calm() -> CameraInput {
    CameraInput {
        idle: true,
        ..CameraInput::default()
    }
}

fn seconds(rig: &mut CameraRig, input: CameraInput, secs: usize) {
    run(rig, input, secs * 62);
}

#[test]
fn the_camera_holds_still_before_the_idle_delay() {
    let mut rig = CameraRig::default();
    seconds(&mut rig, calm(), 3);
    assert!(rig.at_rest());
    assert_eq!(rig.offset(SIZE), (0.0, 0.0));
    assert_eq!(rig.zoom(), 1.0);
}

#[test]
fn the_camera_drifts_after_the_idle_delay_and_stays_subtle() {
    let mut rig = CameraRig::default();
    let mut far = 0.0f32;
    let mut zoom_off = 0.0f32;
    seconds(&mut rig, calm(), 5);
    for _ in 0..(40 * 62) {
        rig.step(calm(), 16.0, SIZE);
        let (x, y) = rig.offset(SIZE);
        far = far.max(x.abs()).max(y.abs());
        zoom_off = zoom_off.max((rig.zoom() - 1.0).abs());
    }
    assert!(far > 1.0, "it moves: {far}");
    assert!(far <= SIZE.0 * 0.011, "and only a little: {far}");
    assert!(zoom_off > 0.001 && zoom_off <= 0.0125, "{zoom_off}");
}

#[test]
fn the_drift_starts_from_rest_without_a_jump() {
    let mut rig = CameraRig::default();
    seconds(&mut rig, calm(), 4);
    rig.step(calm(), 16.0, SIZE);
    rig.step(calm(), 16.0, SIZE);
    let (x, y) = rig.offset(SIZE);
    assert!(x.abs() < 0.2 && y.abs() < 0.2, "{x} {y}");
}

#[test]
fn input_fades_the_drift_out_and_restarts_the_wait() {
    let mut rig = CameraRig::default();
    seconds(&mut rig, calm(), 30);
    assert!(rig.offset(SIZE) != (0.0, 0.0));
    seconds(&mut rig, CameraInput::default(), 4);
    assert!(rig.at_rest());
    assert_eq!(rig.offset(SIZE), (0.0, 0.0));
    seconds(&mut rig, calm(), 3);
    assert_eq!(rig.offset(SIZE), (0.0, 0.0));
}

#[test]
fn the_fade_out_is_gradual() {
    let mut rig = CameraRig::default();
    seconds(&mut rig, calm(), 30);
    let before = rig.drift_gain;
    rig.step(CameraInput::default(), 16.0, SIZE);
    assert!(rig.drift_gain < before && rig.drift_gain > before * 0.8);
}

#[test]
fn looking_around_cancels_the_wait() {
    let mut rig = CameraRig::default();
    seconds(&mut rig, calm(), 3);
    let drag = CameraInput {
        idle: true,
        ..held_pan(1.0, 0.0)
    };
    rig.step(drag, 16.0, SIZE);
    assert_eq!(rig.quiet_ms, 0.0);
}

#[test]
fn the_wait_does_not_start_while_the_view_springs_back() {
    let mut rig = CameraRig::default();
    run(&mut rig, held_pan(10.0, 0.0), 12);
    rig.step(calm(), 16.0, SIZE);
    assert_eq!(rig.quiet_ms, 0.0);
}
