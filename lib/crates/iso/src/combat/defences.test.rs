//! Tests for what the flame tower, the spire and the barricade do.

use super::*;
use crate::combat::blows::tests::{hurt_by, raid, watch};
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
    assert!(combat.raiders().iter().any(|raider| raider.burns()));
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
