//! Tests for those who live in a camp and help the player.

use super::*;
use crate::combat::ailments::Ailment;
use crate::combat::arena::Blow;
use crate::combat::arena::tests::{MEADOW, hero_at};
use crate::combat::blows::tests::{hurt_by, raid, watch};
use crate::combat::catalog::tests::content;
use crate::combat::structures::BUILD_TICKS;

const CAMP: WorldCoord = WorldCoord { x: 3, y: 0 };

/// A fight with a camp raised to `level` a few columns away, and its helpers already out.
fn camped(level: u8) -> Combat {
    let catalog = content();
    let mut combat = Combat::new(3);
    assert!(combat.build(&catalog, StructureKind::Camp, CAMP, 0));
    for _ in 1..level {
        assert!(combat.raise(&catalog, CAMP));
    }
    watch(&mut combat, BUILD_TICKS + 30);
    combat
}

fn kinds(combat: &Combat) -> Vec<HelperKind> {
    combat.helpers().iter().map(|helper| helper.kind).collect()
}

/// Steps a fight `ticks` with the player at `(x, 0)`.
fn follow(combat: &mut Combat, x: f64, ticks: u32) {
    let catalog = content();
    for _ in 0..ticks {
        combat.step(&catalog, &MEADOW, hero_at(x, 0.0));
    }
}

#[test]
fn each_level_of_a_camp_brings_one_more_and_they_leave_with_it() {
    for level in 1..=3 {
        assert_eq!(
            kinds(&camped(level)),
            HELPER_KINDS[..usize::from(level)].to_vec()
        );
    }
    let mut combat = camped(3);
    combat.retain_structures(|_| false);
    let events = watch(&mut combat, 1);
    assert!(combat.helpers().is_empty());
    let left = |event: &&CombatEvent| matches!(event, CombatEvent::HelperMoved { .. });
    assert_eq!(events.iter().filter(left).count(), 3);
}

#[test]
fn no_more_than_a_few_follow_the_player() {
    let catalog = content();
    let mut combat = Combat::new(3);
    for x in 0..4 {
        let cell = WorldCoord { x: x * 2, y: 4 };
        assert!(combat.build(&catalog, StructureKind::Camp, cell, 0));
        for _ in 1..3 {
            combat.raise(&catalog, cell);
        }
    }
    watch(&mut combat, BUILD_TICKS + 5);
    assert_eq!(combat.helpers().len(), HELPERS_MAX);
}

#[test]
fn they_walk_by_the_player_and_catch_up_when_left_far_behind() {
    let mut combat = camped(3);
    let near = |combat: &Combat, x: f64| {
        combat
            .helpers()
            .iter()
            .all(|helper| distance(helper.at, GridPoint { x, y: 0.0 }) < PLACE + SETS_OFF + 0.6)
    };
    follow(&mut combat, 0.0, 60);
    assert!(near(&combat, 0.0));
    follow(&mut combat, 5.0, 5);
    assert!(!near(&combat, 5.0), "they walk there");
    follow(&mut combat, 5.0, 80);
    assert!(near(&combat, 5.0));
    follow(&mut combat, 60.0, 2);
    assert!(near(&combat, 60.0), "they are there at once");
}

#[test]
fn two_of_them_never_stand_on_the_same_spot() {
    let combat = camped(3);
    let spots = combat.helpers();
    for one in 0..spots.len() {
        for other in one + 1..spots.len() {
            assert!(distance(spots[one].at, spots[other].at) > 0.3);
        }
    }
}

#[test]
fn the_slinger_throws_at_the_raiders() {
    let catalog = content();
    let mut combat = raid(&[], 3);
    assert!(combat.build(&catalog, StructureKind::Camp, CAMP, 0));
    let mut thrown = false;
    let mut events = Vec::new();
    for _ in 0..500 {
        events.append(&mut watch(&mut combat, 1));
        thrown |= combat.helpers().iter().any(|helper| {
            events.iter().any(|event| {
                matches!(event, CombatEvent::Threw { at, .. } if distance(*at, helper.at) < 0.05)
            })
        });
    }
    assert!(thrown && hurt_by(&events, Blow::Stone));
}

#[test]
fn the_healer_cures_wounds_and_ailments() {
    let mut combat = camped(2);
    combat.hero.wound(30.0);
    combat.hero.ails.catch(Ailment::Venom, 0.5, 400);
    let hurt = combat.hero.health;
    let events = watch(&mut combat, 60);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, CombatEvent::Cured { .. }))
    );
    assert!(combat.hero.health > hurt && combat.hero.ails.shown().is_none());
}

#[test]
fn the_mason_walks_to_a_cracked_structure_and_closes_it() {
    let mut combat = camped(3);
    let catalog = content();
    let cell = WorldCoord { x: -5, y: 0 };
    assert!(combat.build(&catalog, StructureKind::Barricade, cell, 0));
    watch(&mut combat, BUILD_TICKS + 1);
    let wall = combat.structures.len() - 1;
    combat.structures[wall].health *= 0.5;
    let mended = |event: &CombatEvent| *event == CombatEvent::Mended { cell };
    let mut ticks = 0;
    while !watch(&mut combat, 1).iter().any(mended) {
        ticks += 1;
        assert!(ticks < 200, "it never got there");
    }
    let mason = combat
        .helpers()
        .iter()
        .find(|one| one.kind == HelperKind::Mason);
    assert!(mason.is_some_and(|one| distance(one.at, combat.structures[wall].at()) < 2.0));
}
