//! Tests for what the upgrades do on their own: the storm and the trail of embers.

use super::*;
use crate::combat::arena::tests::{MEADOW, hero_at};
use crate::combat::blows::tests::{hurt_by, raid, watch};
use crate::combat::catalog::tests::content;

#[test]
fn the_storm_falls_on_those_close_by_and_oftener_with_its_rank() {
    let bolts = |rank: u8| {
        let events = watch(&mut raid(&[(Upgrade::Storm, rank)], 6), 900);
        assert_eq!(rank > 0, hurt_by(&events, Blow::Bolt));
        for event in events.iter().cloned() {
            if let CombatEvent::Lightning { at, .. } = event {
                assert!(distance(at, GridPoint { x: 0.0, y: 0.0 }) <= STORM_RANGE);
            }
        }
        let falls = |event: &&CombatEvent| matches!(event, CombatEvent::Lightning { .. });
        events.iter().filter(falls).count()
    };
    assert_eq!(bolts(0), 0);
    let first = bolts(1);
    assert!(first > 0 && bolts(5) > first);
}

/// Walks 200 ticks in a wide circle; the most embers seen at once and whether they burnt anyone.
fn walked(rank: u8) -> (usize, bool) {
    let catalog = content();
    let mut combat = raid(&[(Upgrade::Trail, rank)], 6);
    let (mut most, mut burnt) = (0, false);
    for tick in 0..700 {
        let turn = f64::from(tick) * 0.04;
        combat.step(
            &catalog,
            &MEADOW,
            hero_at(3.0 * turn.cos(), 3.0 * turn.sin()),
        );
        combat.choose(0);
        most = most.max(combat.embers().len());
        burnt |= combat
            .raiders()
            .iter()
            .any(|raider| raider.ails.has(Ailment::Burn) && !combat.wisp().is_away());
        for ember in combat.embers() {
            assert!(ember.glow() > 0.0 && ember.glow() <= 1.0);
        }
    }
    (most, burnt)
}

#[test]
fn a_walk_leaves_embers_that_set_fire_to_whoever_follows() {
    let (most, burnt) = walked(5);
    assert!(most > 5 && most <= EMBERS_MAX && burnt);
}

#[test]
fn standing_still_leaves_a_single_ember() {
    let mut combat = raid(&[(Upgrade::Trail, 1)], 1);
    watch(&mut combat, 20);
    assert_eq!(combat.embers().len(), 1);
}
