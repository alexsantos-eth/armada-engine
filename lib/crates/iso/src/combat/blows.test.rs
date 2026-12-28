//! Tests for the blows of the player and of what it built.

use super::*;
use crate::combat::arena::tests::{MEADOW, hero_at};
use crate::combat::catalog::StructureKind;
use crate::combat::catalog::tests::content;
use crate::combat::hero::Hero;
use crate::combat::structures::BUILD_TICKS;
use crate::grid::WorldCoord;

/// A fight of a player with `ranks`, in the middle of a raid.
pub(crate) fn raid(ranks: &[(Upgrade, u8)], wave: u32) -> Combat {
    let mut combat = Combat::restored(1, Hero::restored(1, 0, ranks), wave, Vec::new());
    combat.raids.hurry();
    combat
}

/// What happens in `ticks` with the player standing still.
pub(crate) fn watch(combat: &mut Combat, ticks: u32) -> Vec<CombatEvent> {
    let catalog = content();
    let mut seen = Vec::new();
    for _ in 0..ticks {
        combat.step(&catalog, &MEADOW, hero_at(0.0, 0.0));
        seen.append(&mut combat.take_events());
    }
    seen
}

pub(crate) fn hurt_by(events: &[CombatEvent], blow: Blow) -> bool {
    events
        .iter()
        .any(|event| matches!(event, CombatEvent::Hurt { by, .. } if *by == blow))
}

#[test]
fn the_coconuts_circle_the_player_and_hurt() {
    let mut combat = raid(&[(Upgrade::Orbit, 3)], 4);
    let here = GridPoint { x: 0.0, y: 0.0 };
    let coconuts = combat.orbit(here, 0.5);
    assert_eq!(coconuts.len(), 4);
    assert!(
        coconuts
            .iter()
            .all(|at| (distance(*at, here) - ORBIT_RADIUS).abs() < 1e-9)
    );
    assert!(hurt_by(&watch(&mut combat, 400), Blow::Coconut));
    assert!(Combat::new(1).orbit(here, 0.0).is_empty());
}

#[test]
fn the_wisp_leaps_from_the_start_and_leaves_them_burning() {
    let mut combat = raid(&[], 3);
    let mut burning = false;
    let mut away = false;
    let mut events = Vec::new();
    for _ in 0..400 {
        events.append(&mut watch(&mut combat, 1));
        burning |= combat.raiders().iter().any(|raider| raider.burns());
        away |= combat.wisp().is_away();
    }
    let has = |found: fn(&CombatEvent) -> bool| events.iter().any(found);
    assert!(has(|event| matches!(event, CombatEvent::WispLeapt { .. })));
    assert!(has(
        |event| matches!(event, CombatEvent::WispStruck { radius, .. } if *radius == 0.0)
    ));
    assert!(burning && away);
}

#[test]
fn a_seasoned_wisp_spreads_its_fire() {
    let events = watch(&mut raid(&[(Upgrade::Flame, 5)], 6), 400);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, CombatEvent::WispStruck { radius, .. } if *radius > 1.0))
    );
}

#[test]
fn an_upgrade_lets_out_a_ring_that_shoves_the_crowd() {
    let mut combat = raid(&[], 4);
    while !combat.hero.is_choosing() {
        watch(&mut combat, 1);
    }
    assert!(combat.choose(0).is_some());
    let events = watch(&mut combat, 1);
    let rings = |events: &[CombatEvent]| {
        events
            .iter()
            .filter(|event| matches!(event, CombatEvent::Nova { .. }))
            .count()
    };
    assert_eq!(rings(&events), 1);
    assert_eq!(rings(&watch(&mut combat, 5)), 0, "once for each upgrade");
}

#[test]
fn nobody_throws_at_a_raider_already_beaten_in_the_air() {
    let mut combat = raid(&[(Upgrade::Sling, 5)], 1);
    for _ in 0..200 {
        watch(&mut combat, 1);
        for raider in combat.raiders().iter().filter(|raider| raider.stands()) {
            let shots = combat.shots().iter();
            let due = shots.filter(|shot| shot.target() == raider.id).count();
            assert!(due <= 1, "a stone of rank 5 is enough");
        }
    }
}

#[test]
fn a_tower_puts_itself_together_before_it_shoots_and_kicks() {
    let catalog = content();
    let mut combat = raid(&[], 4);
    for (kind, x) in [
        (StructureKind::DartTower, 2),
        (StructureKind::BoulderTower, -2),
        (StructureKind::ResinTotem, 0),
    ] {
        assert!(combat.build(&catalog, kind, WorldCoord { x, y: 2 }, 0));
    }
    let before = watch(&mut combat, BUILD_TICKS - 1);
    assert!(
        !before
            .iter()
            .any(|event| matches!(event, CombatEvent::Built { .. }))
    );
    let mut kicked = false;
    let mut events = Vec::new();
    for _ in 0..500 {
        events.append(&mut watch(&mut combat, 1));
        kicked |= combat.structures().iter().any(|one| one.recoil > 0);
    }
    let built = events
        .iter()
        .filter(|event| matches!(event, CombatEvent::Built { .. }))
        .count();
    assert_eq!(built, 3);
    assert!(kicked);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, CombatEvent::Pulsed { .. }))
    );
    for thrown in [ShotKind::Dart, ShotKind::Boulder] {
        assert!(
            events
                .iter()
                .any(|event| matches!(event, CombatEvent::Threw { kind, .. } if *kind == thrown))
        );
    }
}

#[test]
fn the_arm_winds_back_just_before_a_stone() {
    let mut combat = raid(&[], 2);
    let mut wound = 0;
    let mut threw = 0;
    for _ in 0..400 {
        let ready = combat.winds_up(GridPoint { x: 0.0, y: 0.0 }).is_some();
        wound += u32::from(ready);
        let events = watch(&mut combat, 1);
        threw += u32::from(events.iter().any(|event| {
            matches!(
                event,
                CombatEvent::Threw {
                    kind: ShotKind::Stone,
                    ..
                }
            )
        }));
    }
    assert!(threw > 3 && wound > threw, "{wound} for {threw}");
}
