//! Tests for the raids: when they come, who comes and how they grow.

use super::*;
use crate::combat::catalog::tests::content;

#[test]
fn the_calm_warns_before_the_raid_starts() {
    let catalog = content();
    let mut raids = Raids::default();
    let mut warned = None;
    for tick in 1..=FIRST_CALM {
        match raids.step(&catalog, 0, false, 1) {
            RaidCue::Warned => warned = Some(tick),
            RaidCue::Started { king } => {
                assert!(!king);
                assert_eq!(tick, FIRST_CALM);
            }
            RaidCue::Nothing => {}
            other => panic!("{other:?} in the calm"),
        }
    }
    assert_eq!(warned, Some(FIRST_CALM - WARNING_TICKS));
    assert!(raids.raging());
}

#[test]
fn a_raid_ends_when_the_last_one_falls_and_the_next_is_bigger() {
    let catalog = content();
    let mut raids = Raids::before(1);
    raids.hurry();
    assert_eq!(
        raids.step(&catalog, 0, true, 1),
        RaidCue::Started { king: false }
    );
    let mut risen = 0;
    loop {
        match raids.step(&catalog, 1, true, 1) {
            RaidCue::Rise(_) => risen += 1,
            RaidCue::Nothing => {}
            other => panic!("{other:?} with raiders on their feet"),
        }
        if risen == crowd_of(1, true) {
            break;
        }
    }
    assert_eq!(raids.step(&catalog, 0, true, 1), RaidCue::Cleared);
    assert_eq!(
        (raids.wave, raids.phase.clone()),
        (2, RaidPhase::Calm(NIGHT_CALM))
    );
    assert!(crowd_of(2, true) > crowd_of(1, true));
}

#[test]
fn a_full_arena_and_a_lost_raider_wait_their_turn() {
    let catalog = content();
    let mut raids = Raids::before(1);
    raids.requeue(RaiderKind::Grunt);
    raids.hurry();
    raids.step(&catalog, 0, false, 1);
    for _ in 0..200 {
        assert_eq!(raids.step(&catalog, ALIVE_MAX, false, 1), RaidCue::Nothing);
    }
    raids.requeue(RaiderKind::King);
    assert_eq!(
        raids.step(&catalog, 0, false, 1),
        RaidCue::Rise(RaiderKind::King)
    );
}

#[test]
fn a_raid_nobody_ends_gives_up() {
    let catalog = content();
    let mut raids = Raids {
        wave: 3,
        phase: RaidPhase::Raid {
            waiting: Vec::new(),
            next: 0,
            lasted: RAID_GIVES_UP,
        },
    };
    assert_eq!(raids.step(&catalog, 4, false, 1), RaidCue::Cleared);
}

#[test]
fn the_kinds_join_at_their_raid_and_the_king_leads_every_fifth() {
    let catalog = content();
    assert!(
        lineup(&catalog, 1, false, 5)
            .iter()
            .all(|kind| *kind == RaiderKind::Grunt)
    );
    assert!(!lineup(&catalog, 2, false, 5).contains(&RaiderKind::Brute));
    let tenth = lineup(&catalog, 10, false, 5);
    assert_eq!(
        tenth
            .iter()
            .filter(|kind| **kind == RaiderKind::King)
            .count(),
        1
    );
    assert!(tenth.contains(&RaiderKind::Brute) && tenth.contains(&RaiderKind::Runner));
    assert_eq!(tenth, lineup(&catalog, 10, false, 5));
    assert!(has_king(5) && !has_king(0) && !has_king(6));
}

#[test]
fn raids_grow_and_stay_within_what_the_arena_holds() {
    assert!(toughness_of(10) > toughness_of(9) && toughness_of(1) == 1.0);
    assert!(fury_of(10) > fury_of(9) && fury_of(1) == 1.0);
    assert!(tempo_of(5) > 1.0 && tempo_of(1) == 1.0 && tempo_of(99) == 1.35);
    assert!(pace_of(10) < pace_of(1) && pace_of(100) >= 9);
    assert_eq!(crowd_of(1000, true), RAID_MAX);
    assert!(crowd_of(4, true) > crowd_of(4, false));
}

#[test]
fn a_held_raid_waits_and_then_gives_time() {
    let catalog = content();
    let mut raids = Raids::default();
    for _ in 0..FIRST_CALM * 3 {
        raids.hold();
        assert_eq!(raids.step(&catalog, 0, false, 1), RaidCue::Nothing);
    }
    let left = (0..).find(|_| raids.step(&catalog, 0, false, 1) == RaidCue::Warned);
    assert_eq!(left, Some(HELD_CALM - WARNING_TICKS - 2));
}
