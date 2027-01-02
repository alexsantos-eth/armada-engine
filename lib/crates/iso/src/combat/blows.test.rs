//! Tests for the blows of the player and of what it built.

use super::*;
use crate::combat::arena::tests::{MEADOW, hero_at};
use crate::combat::catalog::StructureKind;
use crate::combat::catalog::tests::content;
use crate::combat::direction;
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
fn the_balls_of_fire_circle_the_player_hurt_and_burn() {
    let mut combat = raid(&[(Upgrade::Orbit, 3)], 4);
    let here = GridPoint { x: 0.0, y: 0.0 };
    let balls = combat.orbit(here, 0.5);
    assert_eq!(balls.len(), 4);
    assert!(
        balls
            .iter()
            .all(|at| (distance(*at, here) - ORBIT_RADIUS).abs() < 1e-9)
    );
    let events = watch(&mut combat, 400);
    assert!(hurt_by(&events, Blow::Fireball));
    let burns = |event: &CombatEvent| {
        matches!(
            event,
            CombatEvent::Ailed {
                ailment: Ailment::Burn,
                ..
            }
        )
    };
    assert!(events.iter().any(burns));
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
        burning |= combat
            .raiders()
            .iter()
            .any(|raider| raider.ails.has(Ailment::Burn));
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
        if !combat.raids.raging() {
            combat.raids.hurry();
        }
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

#[test]
fn a_tower_keeps_looking_at_who_it_will_shoot_next() {
    let catalog = content();
    let cell = WorldCoord { x: 0, y: 6 };
    let mut combat = raid(&[], 4);
    assert!(combat.build(&catalog, StructureKind::DartTower, cell, 0));
    let mut watched = 0;
    for _ in 0..600 {
        combat.step(&catalog, &MEADOW, hero_at(0.0, 0.0));
        combat.take_events();
        let Some(tower) = combat.structures().first().cloned() else {
            break;
        };
        let range = tower.stats(&catalog).range;
        let Some(&target) = combat.unspoken(tower.at(), range, 1).first() else {
            continue;
        };
        if !tower.works() || tower.cooldown < 2 || tower.recoil > 0 {
            continue;
        }
        let way = direction(tower.at(), combat.raiders[target].at).unwrap();
        assert!(way.x * tower.aim.x + way.y * tower.aim.y > 0.9);
        watched += 1;
    }
    assert!(watched > 20, "{watched}");
}

#[test]
fn full_hands_throw_no_stone_until_they_are_free() {
    let catalog = content();
    let mut combat = raid(&[], 4);
    let stones = |events: Vec<CombatEvent>| {
        let stone = |event: &&CombatEvent| {
            matches!(
                event,
                CombatEvent::Threw {
                    kind: ShotKind::Stone,
                    ..
                }
            )
        };
        events.iter().filter(stone).count()
    };
    let busy = HeroAt {
        busy: true,
        wet: false,
        ..hero_at(0.0, 0.0)
    };
    for _ in 0..160 {
        combat.step(&catalog, &MEADOW, busy);
        assert_eq!(stones(combat.take_events()), 0);
        assert!(combat.winds_up(busy.at).is_none());
    }
    assert!(stones(watch(&mut combat, 40)) > 0);
}

/// Whether anyone caught `ailment` for the first time in `events`.
pub(crate) fn ailed_by(events: &[CombatEvent], ailment: Ailment) -> bool {
    events
        .iter()
        .any(|event| matches!(event, CombatEvent::Ailed { ailment: one, .. } if *one == ailment))
}

#[test]
fn stones_poison_and_blows_daze_only_once_they_are_learnt() {
    let plain = watch(&mut raid(&[(Upgrade::Orbit, 3)], 6), 500);
    assert!(!ailed_by(&plain, Ailment::Venom) && !ailed_by(&plain, Ailment::Daze));
    let ranks = [(Upgrade::Orbit, 3), (Upgrade::Toxin, 1), (Upgrade::Stun, 5)];
    let learnt = watch(&mut raid(&ranks, 6), 500);
    assert!(ailed_by(&learnt, Ailment::Venom) && ailed_by(&learnt, Ailment::Daze));
}

/// A fight with one raider nothing can beat.
fn with_an_endless_raider(ranks: &[(Upgrade, u8)]) -> Combat {
    let mut combat = raid(ranks, 1);
    while combat.raiders.is_empty() {
        watch(&mut combat, 1);
    }
    combat.raiders.truncate(1);
    combat.raiders[0].health = 1e12;
    combat.take_events();
    combat
}

/// The share of `by`'s blows that are critical.
fn criticals(ranks: &[(Upgrade, u8)], by: Blow) -> f64 {
    let mut combat = with_an_endless_raider(ranks);
    let here = GridPoint { x: 0.0, y: 0.0 };
    for _ in 0..4000 {
        combat.strike(0, 4.0, here, (0.0, by));
    }
    let blows: Vec<(f64, bool)> = combat
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            CombatEvent::Damaged {
                damage, critical, ..
            } => Some((damage, critical)),
            _ => None,
        })
        .collect();
    assert_eq!(blows.len(), 4000, "every blow tells its damage");
    let hard = blows.iter().filter(|(_, critical)| *critical).count();
    assert!(blows.iter().all(|(damage, critical)| {
        *damage == if *critical { 4.0 * CRITICAL_BLOW } else { 4.0 }
    }));
    hard as f64 / 4000.0
}

#[test]
fn some_blows_are_critical_and_a_keen_eye_finds_more_of_its_own() {
    let eye = [(Upgrade::Eye, 5)];
    let plain = criticals(&[], Blow::Stone);
    let keen = criticals(&eye, Blow::Stone);
    let tower = criticals(&eye, Blow::Dart);
    assert!((plain - CRITICAL_CHANCE).abs() < 0.015, "{plain}");
    assert!((keen - CRITICAL_CHANCE - 0.4).abs() < 0.03, "{keen}");
    assert!((tower - CRITICAL_CHANCE).abs() < 0.015, "{tower}");
}

#[test]
fn the_blow_that_beats_a_raider_tells_its_damage_too() {
    let mut combat = with_an_endless_raider(&[]);
    combat.raiders[0].health = 1.0;
    let id = combat.raiders[0].id;
    combat.strike(0, 9.0, GridPoint { x: 0.0, y: 0.0 }, (0.0, Blow::Dart));
    let events = combat.take_events();
    assert!(
        matches!(events[..], [CombatEvent::Damaged { id: who, damage, .. }] if who == id && damage >= 9.0)
    );
    combat.strike(0, 9.0, GridPoint { x: 0.0, y: 0.0 }, (0.0, Blow::Dart));
    assert!(combat.take_events().is_empty(), "the beaten take no more");
}
