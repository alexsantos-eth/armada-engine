use super::*;

fn pose(yaw: f32, pitch: f32) -> Pose {
    Pose {
        position: DomainVec3::ZERO,
        yaw,
        pitch,
        roll: 0.0,
    }
}

#[test]
fn the_spring_settles_on_the_target_without_overshooting() {
    let (mut value, mut velocity) = (0.0_f32, 0.0_f32);
    let mut previous = value;
    for _ in 0..600 {
        (value, velocity) = spring(value, velocity, 1.0, 6.0, 1.0 / 60.0);
        assert!(value <= 1.0 + 1e-4, "overshot: {value}");
        assert!(value >= previous - 1e-6);
        previous = value;
    }
    assert!((value - 1.0).abs() < 1e-3);
}

#[test]
fn at_rest_the_camera_stands_behind_and_above_the_ship() {
    let ship = pose(0.0, 0.0);
    let view = ChaseCamera::new(&ship).view(&ship);
    assert!(view.eye.z < -DISTANCE + 1.0, "behind: {:?}", view.eye);
    assert!(view.eye.y > 1.0);
    assert!(view.target.z > 10.0);
    assert!((view.up.length() - 1.0).abs() < 1e-4);
}

#[test]
fn the_camera_trails_a_turn_and_then_catches_up() {
    let mut ship = pose(0.0, 0.0);
    let mut camera = ChaseCamera::new(&ship);
    ship.yaw = 1.0;
    camera.step(&ship, false, 1.0 / 60.0);
    assert!(camera.yaw > 0.0 && camera.yaw < 0.2);
    for _ in 0..300 {
        camera.step(&ship, false, 1.0 / 60.0);
    }
    assert!((camera.yaw - 1.0).abs() < 1e-2);
}

#[test]
fn turning_across_the_half_circle_takes_the_short_way() {
    let mut ship = pose(3.0, 0.0);
    let mut camera = ChaseCamera::new(&ship);
    ship.yaw = -3.0;
    camera.step(&ship, false, 1.0 / 60.0);
    assert!(camera.yaw.abs() > 2.9, "yaw jumped: {}", camera.yaw);
}

#[test]
fn boost_opens_the_field_of_view_and_pulls_the_camera_back() {
    let ship = pose(0.0, 0.0);
    let mut camera = ChaseCamera::new(&ship);
    let cruise = camera.view(&ship);
    for _ in 0..240 {
        camera.step(&ship, true, 1.0 / 60.0);
    }
    let boosted = camera.view(&ship);
    assert!(boosted.fov > cruise.fov + 0.1);
    assert!(boosted.eye.length() > cruise.eye.length());
    for _ in 0..240 {
        camera.step(&ship, false, 1.0 / 60.0);
    }
    assert!((camera.view(&ship).fov - FOV).abs() < 1e-2);
}

#[test]
fn snap_forgets_the_lag() {
    let mut ship = pose(0.0, 0.0);
    let mut camera = ChaseCamera::new(&ship);
    ship.yaw = 2.0;
    camera.snap(&ship);
    assert!((camera.yaw - 2.0).abs() < 1e-6);
}
