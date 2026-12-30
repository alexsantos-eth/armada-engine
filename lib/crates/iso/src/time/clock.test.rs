use super::*;

#[test]
fn clock_starts_at_seven_and_advances_by_ticks() {
    let mut clock = WorldClock::default();
    assert_eq!(
        clock_time(clock.tick),
        ClockTime {
            day: 0,
            hour: 7,
            minute: 0
        }
    );
    assert_eq!(
        clock.advance(TICKS_PER_DAY).unwrap(),
        WORLD_START_TICK + TICKS_PER_DAY
    );
    assert_eq!(
        clock_time(clock.tick),
        ClockTime {
            day: 1,
            hour: 7,
            minute: 0
        }
    );
    assert_eq!(format_clock_time(clock_time(clock.tick)), "07:00");
}

#[test]
fn advance_overflow_does_not_mutate() {
    let mut clock = WorldClock::new(u64::MAX);
    assert_eq!(clock.advance(1), Err(ClockOverflow));
    assert_eq!(clock.tick, u64::MAX);
}

#[test]
fn the_night_lasts_half_and_the_phases_change_in_order() {
    let night = (0..TICKS_PER_DAY)
        .filter(|tick| crate::lighting::phase_at(*tick) == crate::lighting::BakePhase::Night)
        .count() as u64;
    assert_eq!(night, TICKS_PER_DAY * 9 / 48);
    let dawn = 6 * TICKS_PER_HOUR;
    let sky = sky_at(dawn);
    assert_eq!(sky.to_change, 11 * TICKS_PER_DAY / 96);
    assert_eq!(sky_at(dawn + sky.to_change).shift, sky.shift + 1);
    assert_eq!(sky_at(dawn + TICKS_PER_DAY).shift, sky.shift + 7);
    assert_eq!(face_minute(dawn), 6 * 60);
}
