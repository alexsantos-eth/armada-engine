use super::*;

#[test]
fn the_keys_steer_and_boost() {
    let ship = keyboard_ship(&Keys {
        left: true,
        up: true,
        boost: true,
        ..Keys::default()
    });
    assert_eq!(ship.yaw, -1.0);
    assert_eq!(ship.pitch, 1.0);
    assert!(ship.boost);
    assert_eq!(keyboard_ship(&Keys::default()), ShipInput::default());
}

#[test]
fn opposite_keys_cancel() {
    let ship = keyboard_ship(&Keys {
        left: true,
        right: true,
        up: true,
        down: true,
        boost: false,
    });
    assert_eq!((ship.yaw, ship.pitch), (0.0, 0.0));
}

#[test]
fn pushing_the_stick_up_pitches_the_nose_up_and_right_turns_right() {
    let ship = stick_ship(0.5, -0.5, false);
    assert!(ship.pitch > 0.0);
    assert!(ship.yaw > 0.0);
    assert!(!ship.boost);
}

#[test]
fn the_stick_reaches_full_turn_before_the_rim() {
    let ship = stick_ship(0.85, 0.0, true);
    assert_eq!(ship.yaw, 1.0);
    assert!(ship.boost);
    assert_eq!(stick_ship(5.0, 5.0, false).pitch, -1.0);
}

#[test]
fn the_larger_push_wins_per_axis_and_either_source_boosts() {
    let merged = merge(
        ShipInput {
            yaw: -1.0,
            pitch: 0.2,
            boost: false,
        },
        ShipInput {
            yaw: 0.4,
            pitch: -0.7,
            boost: true,
        },
    );
    assert_eq!(merged.yaw, -1.0);
    assert_eq!(merged.pitch, -0.7);
    assert!(merged.boost);
}
