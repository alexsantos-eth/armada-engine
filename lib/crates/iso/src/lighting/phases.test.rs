use super::*;
use crate::time::{TICKS_PER_DAY, TICKS_PER_HOUR, WORLD_START_TICK, face_minute};

/// Every phase's direction is written out as two constants, so the one thing to check is that they
/// still describe a direction.
#[test]
fn shadow_direction_is_a_unit_vector() {
    for (name, phase) in [
        ("dawn", DAWN),
        ("morning", MORNING),
        ("day", DAY),
        ("afternoon", AFTERNOON),
        ("sunset", SUNSET),
        ("dusk", DUSK),
        ("night", NIGHT),
    ] {
        let length = phase.shadow.dir_x.hypot(phase.shadow.dir_y);
        assert!((length - 1.0).abs() < 1e-12, "{name} points {length} long");
    }
}

#[test]
fn dawn_is_the_long_shadow_along_minus_x() {
    assert_eq!(DAWN.shadow.dir_x, -0.92);
    const { assert!(DAWN.shadow.dir_y > 0.0) };
    const { assert!(DAWN.shadow.stretch > DAY.shadow.stretch) };
}

#[test]
fn opacity_is_the_sun_and_the_phase_together() {
    assert!((DAWN.opacity() - 0.34 * 0.85).abs() < 1e-12);
    assert!((DAY.opacity() - 0.34).abs() < 1e-12);
    assert!(
        NIGHT.opacity() < DAWN.opacity(),
        "a moon reads fainter than a low sun"
    );
}

#[test]
fn bake_phases_name_and_resolve_each_authored_light() {
    assert_eq!(BakePhase::Dawn.label(), "AMANECER");
    assert_eq!(BakePhase::Morning.label(), "MAÑANA");
    assert_eq!(BakePhase::Day.label(), "DIA");
    assert_eq!(BakePhase::Afternoon.label(), "TARDE");
    assert_eq!(BakePhase::Dusk.label(), "ANOCHECER");
    assert_eq!(BakePhase::Sunset.label(), "ATARDECER");
    assert_eq!(BakePhase::Night.label(), "NOCHE");
    assert_eq!(BakePhase::Dawn.light(), DAWN);
    assert_eq!(BakePhase::Morning.light(), MORNING);
    assert_eq!(BakePhase::Day.light(), DAY);
    assert_eq!(BakePhase::Afternoon.light(), AFTERNOON);
    assert_eq!(BakePhase::Dusk.light(), DUSK);
    assert_eq!(BakePhase::Sunset.light(), SUNSET);
    assert_eq!(BakePhase::Night.light(), NIGHT);
}

fn face_hour(hour: u64) -> u64 {
    (6 * TICKS_PER_HOUR..8 * TICKS_PER_DAY)
        .find(|tick| face_minute(*tick) == hour % 24 * 60)
        .unwrap()
}

#[test]
fn the_clock_walks_the_seven_phases_in_order() {
    let at = |hour: u64| phase_at(face_hour(hour));
    let before = |hour: u64| phase_at(face_hour(hour) - 1);
    assert_eq!(at(6), BakePhase::Dawn);
    assert_eq!(before(8), BakePhase::Dawn);
    assert_eq!(at(8), BakePhase::Morning);
    assert_eq!(before(10), BakePhase::Morning);
    assert_eq!(at(10), BakePhase::Day);
    assert_eq!(at(12), BakePhase::Day);
    assert_eq!(before(15), BakePhase::Day);
    assert_eq!(at(15), BakePhase::Afternoon);
    assert_eq!(before(17), BakePhase::Afternoon);
    assert_eq!(at(17), BakePhase::Sunset);
    assert_eq!(before(19), BakePhase::Sunset);
    assert_eq!(at(19), BakePhase::Dusk);
    assert_eq!(before(21), BakePhase::Dusk);
}

#[test]
fn the_new_phases_sit_between_their_neighbours() {
    const {
        assert!(MORNING.shadow.stretch < DAWN.shadow.stretch);
        assert!(MORNING.shadow.stretch > DAY.shadow.stretch);
        assert!(AFTERNOON.shadow.stretch < SUNSET.shadow.stretch);
        assert!(AFTERNOON.shadow.stretch > DAY.shadow.stretch);
    }
    assert!(DUSK.opacity() < SUNSET.opacity() && DUSK.opacity() > NIGHT.opacity());
}

#[test]
fn the_clock_rules_night_the_rest_of_the_day() {
    assert_eq!(phase_at(face_hour(21)), BakePhase::Night);
    assert_eq!(phase_at(6 * TICKS_PER_HOUR - 1), BakePhase::Night);
    assert_eq!(
        phase_at(TICKS_PER_HOUR + TICKS_PER_HOUR / 2),
        BakePhase::Night
    );
    assert_eq!(
        phase_at(TICKS_PER_HOUR + TICKS_PER_HOUR / 2 - 1),
        BakePhase::Dusk
    );
}

#[test]
fn the_cycle_wraps_with_the_day() {
    for offset in [1, 7, 365] {
        for hour in [0, 6, 8, 10, 15, 17, 19, 21] {
            assert_eq!(
                phase_at(hour * TICKS_PER_HOUR + offset * TICKS_PER_DAY),
                phase_at(hour * TICKS_PER_HOUR),
                "day {offset} diverges at hour {hour}"
            );
        }
    }
}

#[test]
fn the_world_starts_at_dawn() {
    assert_eq!(phase_at(WORLD_START_TICK), BakePhase::Dawn);
}
