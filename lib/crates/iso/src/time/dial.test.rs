use super::*;
use crate::time::{WORLD_START_TICK, WorldClock};

#[test]
fn the_dial_reads_the_clock_when_its_phase_rules() {
    let dial = DayDial::at(WORLD_START_TICK, phase_at(WORLD_START_TICK));
    assert_eq!(dial.phase, BakePhase::Dawn);
    assert_eq!(dial.hour_minute(), (7, 0));
    let found = (6 * TICKS_PER_HOUR..).find(|tick| crate::time::face_minute(*tick) == 13 * 60 + 30);
    let tick = WorldClock::new(found.unwrap()).tick;
    let noon = DayDial::at(tick, BakePhase::Day);
    assert_eq!(noon.hour_minute(), (13, 30));
}

#[test]
fn a_forced_phase_puts_the_dial_in_the_middle_of_it() {
    let dial = DayDial::at(WORLD_START_TICK, BakePhase::Sunset);
    assert_eq!(dial.hour_minute(), (18, 0));
    let night = DayDial::at(WORLD_START_TICK, BakePhase::Night);
    assert_eq!(night.hour_minute(), (1, 30));
    assert_eq!(phase_at_turn(night.turn()), BakePhase::Night);
}

#[test]
fn every_forced_phase_lands_inside_itself() {
    for phase in PHASES {
        let dial = DayDial::at(0, phase);
        assert_eq!(phase_at_turn(dial.turn()), phase, "{phase:?}");
    }
}

#[test]
fn only_the_dusk_and_the_night_show_the_moon() {
    let sun: Vec<bool> = PHASES
        .iter()
        .map(|phase| DayDial::at(0, *phase).sun_up())
        .collect();
    assert_eq!(sun, [true, true, true, true, true, false, false]);
}

#[test]
fn noon_is_on_top_and_the_dawn_on_the_left() {
    let close = |a: (f32, f32), b: (f32, f32)| (a.0 - b.0).abs() < 1e-5 && (a.1 - b.1).abs() < 1e-5;
    assert!(close(body_direction(0.5), (0.0, -1.0)));
    assert!(close(body_direction(0.0), (0.0, 1.0)));
    assert!(close(body_direction(0.25), (-1.0, 0.0)));
    assert!(close(body_direction(0.75), (1.0, 0.0)));
}

#[test]
fn the_phases_tile_the_whole_day_in_order() {
    let starts: Vec<f32> = PHASES[..6]
        .iter()
        .map(|phase| phase_start_turn(*phase))
        .collect();
    assert!(starts.windows(2).all(|pair| pair[0] < pair[1]));
    assert_eq!(phase_at_turn(1.0), BakePhase::Night);
    assert_eq!(phase_at_turn(0.0), BakePhase::Night);
    assert_eq!(
        phase_at_turn(phase_start_turn(BakePhase::Dusk)),
        BakePhase::Dusk
    );
}
