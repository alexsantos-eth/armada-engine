//! Tests for what the raiders leave that works when it is touched.

use super::*;
use crate::combat::arena::tests::{MEADOW, hero_at};
use crate::combat::blows::tests::{hurt_by, raid, watch};
use crate::combat::catalog::tests::content;
use crate::combat::hero::Hero;

const HERE: GridPoint = GridPoint { x: 0.0, y: 0.0 };

#[test]
fn a_roll_falls_on_every_boon_by_its_share() {
    assert_eq!(BoonKind::rolled(0.0), BoonKind::Fruit);
    assert_eq!(BoonKind::rolled(0.6), BoonKind::Magnet);
    assert_eq!(BoonKind::rolled(0.95), BoonKind::Bomb);
    assert_eq!(BoonKind::rolled(1.0), BoonKind::Fruit);
    let shares: f64 = BOONS.iter().map(|(_, share)| share).sum();
    assert!((shares - 1.0).abs() < 1e-9);
    assert!(
        BOONS
            .iter()
            .all(|(kind, _)| kind.key().starts_with("boon_"))
    );
}

#[test]
fn a_fruit_comes_to_the_player_and_mends_them() {
    let mut hero = Hero::restored(1, 0, &[]);
    hero.wound(60.0);
    let mut combat = Combat::restored(1, hero, 1, Vec::new());
    let hurt = combat.hero.share();
    let venom = crate::combat::Ailment::Venom;
    combat.hero.ails.catch(venom, 0.0, 4000);
    combat.leave_boon(BoonKind::Fruit, GridPoint { x: 1.5, y: 0.0 }, 0.0);
    assert!(
        watch(&mut combat, BOON_HANGS - 1).is_empty(),
        "it lands first"
    );
    let events = watch(&mut combat, 30);
    assert!(events.contains(&CombatEvent::BoonTaken {
        kind: BoonKind::Fruit
    }));
    assert!(combat.boons().is_empty() && combat.hero.share() > hurt + 0.3);
    assert!(!combat.hero.ails.has(venom), "it cures too");
}

#[test]
fn a_magnet_calls_the_sparks_from_afar() {
    let mut combat = Combat::new(1);
    combat.sparks.drop(GridPoint { x: 14.0, y: 0.0 }, 0.0, 1);
    combat.leave_boon(BoonKind::Magnet, HERE, 0.0);
    watch(&mut combat, 200);
    assert!(combat.sparks().list().is_empty());
}

#[test]
fn a_bomb_hits_everyone_in_sight() {
    let mut combat = raid(&[], 8);
    while combat.nearest(HERE, BOMB_RADIUS, usize::MAX).len() < 3 {
        watch(&mut combat, 1);
    }
    combat.leave_boon(BoonKind::Bomb, HERE, 0.0);
    assert!(hurt_by(&watch(&mut combat, 20), Blow::Bomb));
}

#[test]
fn a_boon_nobody_wants_fades_and_the_oldest_makes_room() {
    let mut combat = Combat::new(1);
    let far = GridPoint { x: 9.0, y: 0.0 };
    for _ in 0..BOONS_MAX + 2 {
        combat.leave_boon(BoonKind::Fruit, far, 0.0);
    }
    assert_eq!(combat.boons().len(), BOONS_MAX);
    assert_eq!(combat.boons()[0].strength(), 1.0);
    let catalog = content();
    for _ in 0..BOON_TICKS - BOON_FADES / 2 {
        combat.step(&catalog, &MEADOW, hero_at(0.0, 0.0));
        combat.raids.requeue(crate::combat::RaiderKind::Grunt);
        combat.boons.truncate(1);
    }
    assert!(combat.boons()[0].strength() < 0.6);
    assert_eq!(combat.boons()[0].shown(0.5), far);
}
