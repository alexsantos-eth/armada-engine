use super::*;

fn ship() -> Ship {
    Ship::new(Pose::default())
}

fn run(s: &mut Ship, input: ShipInput, secs: f32) {
    for _ in 0..(secs * 60.0) as usize {
        s.step(input, 1.0 / 60.0);
    }
}

#[test]
fn pitch_is_clamped_without_looping() {
    let mut s = ship();
    run(
        &mut s,
        ShipInput {
            pitch: 1.0,
            ..ShipInput::default()
        },
        20.0,
    );
    assert!((s.pose.pitch - PITCH_LIMIT).abs() < 1e-4);
    run(
        &mut s,
        ShipInput {
            pitch: -1.0,
            ..ShipInput::default()
        },
        40.0,
    );
    assert!((s.pose.pitch + PITCH_LIMIT).abs() < 1e-4);
}

#[test]
fn turning_banks_toward_the_turn() {
    let mut s = ship();
    run(
        &mut s,
        ShipInput {
            yaw: 1.0,
            ..ShipInput::default()
        },
        1.0,
    );
    assert!(s.pose.roll > 0.3 && s.pose.roll <= MAX_ROLL + 1e-4);
    assert!(
        s.pose.forward().x < 0.0,
        "positive yaw input turns right (-x at yaw 0)"
    );
    run(&mut s, ShipInput::default(), 3.0);
    assert!(s.pose.roll.abs() < 0.02);
}

#[test]
fn boost_reaches_higher_speed_than_cruise() {
    let mut s = ship();
    run(&mut s, ShipInput::default(), 5.0);
    assert!((s.speed() - CRUISE_SPEED).abs() < 1.0);
    run(
        &mut s,
        ShipInput {
            boost: true,
            ..ShipInput::default()
        },
        5.0,
    );
    assert!((s.speed() - BOOST_SPEED).abs() < 1.0);
    assert!(s.boost);
    run(&mut s, ShipInput::default(), 5.0);
    assert!((s.speed() - CRUISE_SPEED).abs() < 1.0);
}

#[test]
fn smoothing_means_no_instant_turn() {
    let mut s = ship();
    s.step(
        ShipInput {
            yaw: 1.0,
            ..ShipInput::default()
        },
        1.0 / 60.0,
    );
    assert!(s.pose.yaw.abs() < MAX_YAW_RATE / 60.0);
}

#[test]
fn hit_has_invulnerability_window() {
    let mut s = ship();
    assert!(s.take_hit());
    assert_eq!(s.hull, MAX_HULL - 1);
    assert!(!s.take_hit());
    run(&mut s, ShipInput::default(), INVULNERABILITY_SECS + 0.1);
    assert!(s.take_hit());
    assert_eq!(s.hull, MAX_HULL - 2);
}

#[test]
fn respawn_restores_hull_and_pose() {
    let mut s = ship();
    s.hull = 0;
    let pose = Pose {
        position: Vec3::new(5.0, 0.0, 9.0),
        ..Pose::default()
    };
    s.respawn(pose);
    assert_eq!(s.hull, MAX_HULL);
    assert_eq!(s.pose, pose);
    assert!(s.invulnerable > 0.0);
}
