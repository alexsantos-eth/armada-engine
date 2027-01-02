//! Tests for the raids: when they come, who comes and how they grow.

use super::*;
use crate::combat::catalog::tests::content;
use crate::time::Sky;

fn sky(shift: u64, to_change: u64) -> Sky {
    Sky { shift, to_change }
}

#[test]
fn raids_come_only_at_a_phase_change_and_warn_before_it() {
    let catalog = content();
    let mut raids = Raids::before(1);
    let mut cues = Vec::new();
    for tick in 0..FIRST_CALM + 10 {
        raids.step(&catalog, 0, false, 1, sky(3, 5000));
        assert!(!raids.raging(), "{tick}");
    }
    assert_eq!(
        raids.step(&catalog, 0, false, 1, sky(3, WARNING_TICKS)),
        RaidCue::Warned
    );
    assert_eq!(
        raids.step(&catalog, 0, false, 1, sky(3, WARNING_TICKS - 1)),
        RaidCue::Nothing
    );
    cues.push(raids.step(&catalog, 0, false, 1, sky(4, 5000)));
    assert_eq!(cues, [RaidCue::Started { king: false }]);
    assert!(raids.raging());
}

#[test]
fn a_raid_ends_when_the_last_one_falls_and_the_next_is_bigger() {
    let catalog = content();
    let mut raids = Raids::before(1);
    raids.hurry();
    assert_eq!(
        raids.step(&catalog, 0, true, 1, Sky::default()),
        RaidCue::Started { king: false }
    );
    let mut risen = 0;
    loop {
        match raids.step(&catalog, 1, true, 1, Sky::default()) {
            RaidCue::Rise(_) => risen += 1,
            RaidCue::Nothing => {}
            other => panic!("{other:?} with raiders on their feet"),
        }
        if risen == crowd_of(1, true) {
            break;
        }
    }
    assert_eq!(
        raids.step(&catalog, 0, true, 1, Sky::default()),
        RaidCue::Cleared
    );
    assert_eq!((raids.wave, raids.phase.clone()), (2, RaidPhase::Calm(0)));
    assert!(crowd_of(2, true) > crowd_of(1, true));
}

#[test]
fn a_full_arena_and_a_lost_raider_wait_their_turn() {
    let catalog = content();
    let mut raids = Raids::before(1);
    raids.requeue(RaiderKind::Grunt);
    raids.hurry();
    raids.step(&catalog, 0, false, 1, Sky::default());
    for _ in 0..200 {
        assert_eq!(
            raids.step(&catalog, ALIVE_MAX, false, 1, Sky::default()),
            RaidCue::Nothing
        );
    }
    raids.requeue(RaiderKind::King);
    assert_eq!(
        raids.step(&catalog, 0, false, 1, Sky::default()),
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
        seen: None,
        warned: None,
        due: false,
        lead: None,
    };
    assert_eq!(
        raids.step(&catalog, 4, false, 1, Sky::default()),
        RaidCue::Cleared
    );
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
fn a_held_raid_waits_for_the_next_change() {
    let catalog = content();
    let mut raids = Raids::default();
    for _ in 0..FIRST_CALM * 3 {
        raids.hold();
        assert_eq!(
            raids.step(&catalog, 0, false, 1, sky(1, 3000)),
            RaidCue::Nothing
        );
    }
    assert_eq!(
        raids.step(&catalog, 0, false, 1, sky(2, 3000)),
        RaidCue::Nothing
    );
    assert!(!raids.raging());
}

#[test]
fn a_summoned_raid_warns_at_once_and_starts_after_the_warning() {
    let catalog = content();
    let mut raids = Raids::before(1);
    raids.summon();
    let sky = Sky::default();
    assert_eq!(raids.step(&catalog, 0, false, 1, sky), RaidCue::Warned);
    for _ in 1..WARNING_TICKS {
        assert_eq!(raids.step(&catalog, 0, false, 1, sky), RaidCue::Nothing);
    }
    assert!(matches!(
        raids.step(&catalog, 0, false, 1, sky),
        RaidCue::Started { .. }
    ));
}

#[test]
fn a_called_raid_brings_only_the_kinds_let_in_and_the_king_when_wanted() {
    let catalog = content();
    let only_runners = Muster {
        wave: 2,
        crowd: Some(6),
        kinds: [false, true, false, false],
    };
    let line = muster_lineup(&catalog, &only_runners, false, 5);
    assert_eq!(line, vec![RaiderKind::Runner; 6]);
    let with_king = only_runners.toggled(RaiderKind::King);
    let line = muster_lineup(&catalog, &with_king, false, 5);
    assert_eq!(line.len(), 7);
    assert_eq!(line[3], RaiderKind::King);
    assert!(
        muster_lineup(
            &catalog,
            &Muster::default().toggled(RaiderKind::Grunt),
            false,
            5
        )
        .len()
            > 1
    );
}

#[test]
fn a_muster_keeps_its_numbers_in_range() {
    let muster = Muster::default().moved_wave(-5);
    assert_eq!(muster.wave, 1);
    assert_eq!(muster.moved_wave(500).wave, WAVE_MAX);
    assert_eq!(muster.moved_crowd(-100, false).crowd, Some(0));
    assert_eq!(muster.moved_crowd(500, false).crowd, Some(RAID_MAX));
    assert_eq!(
        muster.moved_crowd(5, true).crowd,
        Some(crowd_of(1, true) + 5)
    );
    assert!(
        muster
            .toggled(RaiderKind::Brute)
            .toggled(RaiderKind::Brute)
            .allows(RaiderKind::Brute)
    );
}

#[test]
fn calling_a_raid_starts_it_now_and_dismissing_it_quiets_the_raids() {
    let catalog = content();
    let mut raids = Raids::before(1);
    raids.call(4, vec![RaiderKind::Grunt]);
    assert!(raids.raging());
    assert_eq!(raids.wave, 4);
    assert_eq!(
        raids.step(&catalog, 0, false, 1, sky(1, 5000)),
        RaidCue::Rise(RaiderKind::Grunt)
    );
    raids.dismiss();
    assert!(!raids.raging());
}
