//! Tests for how loud the world sounds from where the player stands.

use super::*;
use crate::grid::WorldCoord;

fn at(x: f64, y: f64) -> GridPoint {
    GridPoint { x, y }
}

#[test]
fn the_wind_is_louder_in_windier_biomes_and_gusts() {
    let calm = (0..200)
        .map(|t| wind_level(1.5, f64::from(t) * 100.0))
        .fold(0.0, f64::max);
    let windy = (0..200)
        .map(|t| wind_level(4.8, f64::from(t) * 100.0))
        .fold(0.0, f64::max);
    assert!(windy > calm);
    let levels: Vec<f64> = (0..200)
        .map(|t| wind_level(4.0, f64::from(t) * 100.0))
        .collect();
    let low = levels.iter().copied().fold(1.0, f64::min);
    let high = levels.iter().copied().fold(0.0, f64::max);
    assert!(high - low > 0.1, "gusts move the level");
    assert!(levels.iter().all(|level| (0.0..=1.0).contains(level)));
}

#[test]
fn birds_sing_by_day_and_are_quiet_at_night() {
    assert!(bird_level(BakePhase::Dawn) > bird_level(BakePhase::Day));
    assert!(bird_level(BakePhase::Day) > bird_level(BakePhase::Sunset));
    assert!(bird_level(BakePhase::Sunset) > bird_level(BakePhase::Dusk));
    assert!(bird_level(BakePhase::Dawn) > bird_level(BakePhase::Morning));
    assert_eq!(bird_level(BakePhase::Night), 0.0);
}

#[test]
fn a_geyser_steams_quietly_and_swells_with_its_burst() {
    assert!((geyser_level(1.0, 0.0) - GEYSER_QUIET).abs() < 1e-12);
    assert_eq!(geyser_level(1.0, 1.0), 1.0);
    assert_eq!(geyser_level(0.0, 1.0), 0.0);
    assert!(
        (geyser_level(0.5, 2.0) - 0.5).abs() < 1e-12,
        "the blow is clamped"
    );
}

#[test]
fn each_animal_has_its_footfall() {
    assert_eq!(footfall_of(NpcKind::Rabbit), Some(SoundEvent::RabbitHop));
    assert_eq!(footfall_of(NpcKind::Crab), Some(SoundEvent::CrabStep));
    assert_eq!(footfall_of(NpcKind::Chicken), None);
    assert_eq!(footfall_of(NpcKind::Hen), None);
    assert_eq!(footfall_of(NpcKind::Deer), None);
}

#[test]
fn footfalls_sound_once_per_kind_at_the_nearest() {
    let home = |x| WorldCoord { x, y: 0 };
    let mut near = Npc::new(NpcKind::Rabbit, 1, home(1), 0);
    let mut far = Npc::new(NpcKind::Rabbit, 2, home(8), 0);
    let mut crab = Npc::new(NpcKind::Crab, 3, home(4), 0);
    let still = Npc::new(NpcKind::Crab, 4, home(0), 0);
    let gone = Npc::new(NpcKind::Crab, 5, home(40), 0);
    let before = [
        (1, near.footfalls),
        (2, far.footfalls),
        (3, crab.footfalls),
        (4, still.footfalls),
        (5, gone.footfalls),
    ];
    near.footfalls += 1;
    far.footfalls += 1;
    crab.footfalls += 1;
    let mut gone = gone;
    gone.footfalls += 1;
    let listener = at(0.5, 0.5);

    let sounds = footfall_sounds(&before, [&near, &far, &crab, &still, &gone], listener);

    assert_eq!(sounds.len(), 2, "{sounds:?}");
    let rabbit = sounds
        .iter()
        .find(|(event, _)| *event == SoundEvent::RabbitHop)
        .expect("the rabbits are heard");
    assert_eq!(
        rabbit.1,
        HearingConfig::DEFAULT.gain_between(near.position(), listener)
    );
    let crabs = sounds
        .iter()
        .find(|(event, _)| *event == SoundEvent::CrabStep)
        .expect("the crab is heard");
    assert!(crabs.1 > 0.0 && crabs.1 < 1.0, "the crab is further off");
}

#[test]
fn an_animal_born_since_is_not_a_footfall() {
    let mut npc = Npc::new(NpcKind::Rabbit, 9, WorldCoord { x: 0, y: 0 }, 0);
    npc.footfalls = 3;
    assert!(footfall_sounds(&[], [&npc], at(0.0, 0.0)).is_empty());
}

#[test]
fn birds_call_rarely_and_never_back_to_back() {
    assert!(
        !BIRD_CALLS_PACE.is_due(1.0, 16.0, BIRD_CALLS_PACE.gap_ms / 2.0, 0.0),
        "too soon"
    );
    assert!(
        !BIRD_CALLS_PACE.is_due(0.0, 16.0, BIRD_CALLS_PACE.gap_ms * 2.0, 0.0),
        "no birds"
    );
    assert!(BIRD_CALLS_PACE.is_due(1.0, 16.0, BIRD_CALLS_PACE.gap_ms, 0.0));
    assert!(
        !BIRD_CALLS_PACE.is_due(1.0, 16.0, BIRD_CALLS_PACE.gap_ms, 0.5),
        "a call is a rare roll"
    );
    // Over a long stretch at full song, with a uniform stream of rolls, a call comes every
    // gap plus about a minute: one every two to four minutes.
    let mut random = crate::random::RandomStream::new(11);
    let frame = 16.0;
    let minutes = 600.0;
    let mut since = BIRD_CALLS_PACE.gap_ms;
    let mut calls = 0;
    for _ in 0..(minutes * 60_000.0 / frame) as u32 {
        since += frame;
        if BIRD_CALLS_PACE.is_due(1.0, frame, since, random.roll()) {
            calls += 1;
            since = 0.0;
        }
    }
    let minutes_apart = minutes / f64::from(calls);
    assert!(
        (2.5..=4.0).contains(&minutes_apart),
        "a call every {minutes_apart} minutes"
    );
}

#[test]
fn the_surf_is_loudest_at_the_edge_and_gone_far_from_the_water() {
    assert_eq!(waves_level(None), 0.0);
    assert_eq!(waves_level(Some(WAVES_REACH)), 0.0);
    assert!((waves_level(Some(0.0)) - WAVES_LOUDEST).abs() < 1e-9);
    assert!(waves_level(Some(2.0)) > waves_level(Some(5.0)));
    assert_eq!(waves_level(Some(f64::NAN)), 0.0);
}

#[test]
fn crickets_sing_only_at_night_and_not_back_to_back() {
    assert!(crickets_sing(BakePhase::Night));
    for phase in [
        BakePhase::Dawn,
        BakePhase::Morning,
        BakePhase::Day,
        BakePhase::Afternoon,
        BakePhase::Sunset,
        BakePhase::Dusk,
    ] {
        assert!(!crickets_sing(phase));
    }
    assert!(!CRICKET_CALLS_PACE.is_due(1.0, 16.0, CRICKET_CALLS_PACE.gap_ms / 2.0, 0.0));
    assert!(CRICKET_CALLS_PACE.is_due(1.0, 16.0, CRICKET_CALLS_PACE.gap_ms, 0.0));
    assert!(!CRICKET_CALLS_PACE.is_due(1.0, 16.0, CRICKET_CALLS_PACE.gap_ms, 0.9));
    // A call every gap plus about 40 s: more often than the birds' two to four minutes.
    let mut random = crate::random::RandomStream::new(5);
    let frame = 16.0;
    let mut since = CRICKET_CALLS_PACE.gap_ms;
    let mut calls = 0;
    for _ in 0..(60.0 * 60_000.0 / frame) as u32 {
        since += frame;
        if CRICKET_CALLS_PACE.is_due(1.0, frame, since, random.roll()) {
            calls += 1;
            since = 0.0;
        }
    }
    let seconds_apart = 3600.0 / f64::from(calls);
    assert!((60.0..=100.0).contains(&seconds_apart), "{seconds_apart} s");
}

#[test]
fn flies_only_buzz_close_by() {
    assert!(flies_level(1.0) > 0.0);
    assert_eq!(
        flies_level(HearingConfig::DEFAULT.far / FLIES_HEARING_SCALE),
        0.0
    );
    assert!(flies_level(2.0) > flies_level(4.0));
}
