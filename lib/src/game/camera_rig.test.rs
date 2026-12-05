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
    assert_eq!(rig.rect(SIZE), Rect::new(0.0, 0.0, 960.0, 600.0));
}

#[test]
fn dragging_is_clamped_to_the_limit() {
    let mut rig = CameraRig::default();
    run(&mut rig, held_pan(500.0, -500.0), 4);
    assert_eq!(rig.offset(), (SIZE.0 * PAN_LIMIT, -SIZE.1 * PAN_LIMIT));
}

#[test]
fn release_returns_to_rest_with_an_overshoot() {
    let mut rig = CameraRig::default();
    run(&mut rig, held_pan(10.0, 0.0), 12);
    let held = rig.offset().0;
    assert!(held > 0.0);
    let mut crossed = false;
    for _ in 0..240 {
        rig.step(CameraInput::default(), 16.0, SIZE);
        crossed |= rig.offset().0 < 0.0;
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
fn the_rect_scales_about_the_centre() {
    let mut rig = CameraRig::default();
    let zoom_in = CameraInput {
        zoom_factor: 1.2,
        zoom_held: true,
        ..CameraInput::default()
    };
    rig.step(zoom_in, 16.0, SIZE);
    let rect = rig.rect(SIZE);
    assert!((rect.center().x - 480.0).abs() < 1e-3);
    assert!((rect.center().y - 300.0).abs() < 1e-3);
    assert!(rect.w > SIZE.0);
}

#[test]
fn wheel_notches_scale_the_zoom() {
    assert!(wheel_factor(1.0) > 1.0);
    assert!(wheel_factor(-1.0) < 1.0);
    assert_eq!(wheel_factor(0.0), 1.0);
    assert_eq!(wheel_factor(50.0), wheel_factor(1.0));
}
