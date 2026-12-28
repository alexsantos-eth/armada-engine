//! Tests for what the flame tower, the spire and the barricade do.

use super::*;
use crate::combat::blows::tests::{ailed_by, hurt_by, raid, watch};
use crate::combat::catalog::tests::content;
use crate::combat::hero::Upgrade;
use crate::grid::WorldCoord;

/// What happens in a raid with `kind` raised to `level` beside the player.
fn defended(kind: StructureKind, level: u8, ticks: u32) -> (Vec<CombatEvent>, Combat) {
    let catalog = content();
    let mut combat = raid(&[], 5);
    let cell = WorldCoord { x: 1, y: 1 };
    assert!(combat.build(&catalog, kind, cell, 0));
    for _ in 1..level {
        assert!(combat.raise(&catalog, cell));
    }
    let events = watch(&mut combat, ticks);
    (events, combat)
}

#[test]
fn a_flame_tower_breathes_over_a_cone_and_leaves_them_burning() {
    let (mut events, mut combat) = defended(StructureKind::FlameTower, 1, 0);
    while !hurt_by(&events, Blow::Flame) {
        events = watch(&mut combat, 1);
    }
    assert!(
        combat
            .raiders()
            .iter()
            .any(|raider| raider.ails.has(Ailment::Burn))
    );
    let range = content()
        .level(StructureKind::FlameTower, 1)
        .map(|level| level.range);
    let way = events.iter().find_map(|event| match event {
        CombatEvent::Breathed { way, reach, .. } if Some(*reach) == range => Some(*way),
        _ => None,
    });
    assert!(way.is_some_and(|way| (way.x.hypot(way.y) - 1.0).abs() < 1e-6));
}

#[test]
fn the_bolt_of_a_spire_leaps_between_them_and_no_further_than_its_chain() {
    for level in [1, 3] {
        let chain = content()
            .level(StructureKind::AmberSpire, level)
            .map_or(0, |level| level.chain as usize);
        let (events, _) = defended(StructureKind::AmberSpire, level, 700);
        let paths: Vec<usize> = events
            .iter()
            .filter_map(|event| match event {
                CombatEvent::Discharged { path } => Some(path.len()),
                _ => None,
            })
            .collect();
        assert!(hurt_by(&events, Blow::Bolt));
        assert!(paths.iter().any(|length| *length > 2), "it leaps");
        assert!(paths.iter().all(|length| *length <= chain + 2));
    }
}

#[test]
fn a_barricade_draws_their_blows_and_stings_back() {
    let (events, combat) = defended(StructureKind::Barricade, 2, 900);
    assert!(hurt_by(&events, Blow::Thorns));
    assert!(
        combat
            .structures()
            .iter()
            .all(|one| one.kind == StructureKind::Barricade)
    );
}

#[test]
fn whoever_strikes_a_thorny_player_gets_hurt() {
    assert!(!hurt_by(&watch(&mut raid(&[], 4), 500), Blow::Thorns));
    let events = watch(&mut raid(&[(Upgrade::Thorns, 3)], 4), 500);
    assert!(hurt_by(&events, Blow::Thorns));
}

#[test]
fn raised_dart_towers_poison_and_raised_spires_daze() {
    for (kind, ailment) in [
        (StructureKind::DartTower, Ailment::Venom),
        (StructureKind::AmberSpire, Ailment::Daze),
    ] {
        assert!(!ailed_by(&defended(kind, 1, 500).0, ailment));
        assert!(ailed_by(&defended(kind, 3, 500).0, ailment));
    }
}

#[test]
fn the_light_of_a_beacon_cures() {
    let (_, mut combat) = defended(StructureKind::Beacon, 1, 60);
    combat.hero.ails.catch(Ailment::Venom, 1.0, 400);
    watch(&mut combat, 2);
    assert_eq!(combat.hero.ails.shown(), None);
}

#[test]
fn a_mine_blows_up_under_them_and_loads_itself_again() {
    let (mut events, mut combat) = defended(StructureKind::Mine, 1, 0);
    let cell = WorldCoord { x: 1, y: 1 };
    let blast =
        |event: &CombatEvent| matches!(event, CombatEvent::Blasted { cell: at, .. } if *at == cell);
    while !events.iter().any(blast) {
        events.append(&mut watch(&mut combat, 1));
    }
    let loading = combat.structures()[0].cooldown;
    assert!(loading > 100);
    events.append(&mut watch(&mut combat, loading));
    assert_eq!(combat.structures()[0].cooldown, 0);
    let fell = |event: &CombatEvent| matches!(event, CombatEvent::Fell { .. });
    assert!(hurt_by(&events, Blow::Blast) || events.iter().any(fell));
    let struck = CombatEvent::StructureHurt { cell };
    assert!(!events.contains(&struck), "nobody goes for it");
    assert_eq!(combat.structures().len(), 1);
}

#[test]
fn raised_mines_burn_and_daze() {
    assert!(!ailed_by(
        &defended(StructureKind::Mine, 1, 900).0,
        Ailment::Daze
    ));
    let (events, _) = defended(StructureKind::Mine, 3, 900);
    assert!(ailed_by(&events, Ailment::Daze) && ailed_by(&events, Ailment::Burn));
}

#[test]
fn the_mended_ship_cures_and_from_its_second_level_shoots() {
    let (events, _) = defended(StructureKind::Ship, 1, 400);
    assert!(!hurt_by(&events, Blow::Dart));
    let (_, mut combat) = defended(StructureKind::Ship, 1, 60);
    combat.hero.ails.catch(Ailment::Venom, 1.0, 400);
    watch(&mut combat, 2);
    assert_eq!(combat.hero.ails.shown(), None);
    let (events, _) = defended(StructureKind::Ship, 2, 400);
    assert!(hurt_by(&events, Blow::Dart));
}
