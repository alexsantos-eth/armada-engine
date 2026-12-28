//! Tests for the player as a fighter: wounds, experience and upgrades.

use super::*;

#[test]
fn a_new_player_is_whole_and_throws_stones() {
    let hero = Hero::default();
    assert_eq!(hero.share(), 1.0);
    assert_eq!(hero.ranks(), vec![(Upgrade::Sling, 1)]);
    assert!(!hero.is_choosing());
    assert!(hero.offer(3).is_empty());
}

#[test]
fn a_blow_leaves_a_moment_of_grace() {
    let mut hero = Hero::default();
    assert_eq!(hero.wound(10.0), Some(10.0));
    assert_eq!(hero.wound(10.0), None);
    for _ in 0..HERO_GRACE {
        hero.age();
    }
    assert_eq!(hero.wound(200.0), Some(200.0));
    assert_eq!(hero.health, 0.0);
    for _ in 0..HERO_GRACE {
        hero.unhurt += 1;
    }
    assert_eq!(hero.wound(1.0), None, "the fallen take no more");
}

#[test]
fn wounds_close_after_a_while_without_blows() {
    let mut hero = Hero::default();
    hero.wound(20.0);
    for _ in 0..MEND_AFTER {
        hero.age();
    }
    assert_eq!(hero.health, 80.0);
    for _ in 0..200 {
        hero.age();
    }
    assert_eq!(hero.health, hero.full_health());
}

#[test]
fn experience_brings_levels_and_each_asks_for_an_upgrade() {
    let mut hero = Hero::default();
    assert_eq!(hero.learn(xp_for(1) - 1), 0);
    assert!(hero.xp_share() > 0.7);
    assert_eq!(hero.learn(1 + xp_for(2)), 2);
    assert_eq!((hero.level, hero.xp), (3, 0));
    let offer = hero.offer(9);
    assert_eq!(offer.len(), OFFER_SIZE);
    assert_eq!(
        hero.offer(9),
        offer,
        "the offer does not change until it is spent"
    );
    assert!(hero.pick(offer[0]));
    assert!(hero.is_choosing(), "the second level still waits");
    assert_ne!(hero.offer(9), Vec::new());
    hero.forget_pending();
    assert!(!hero.pick(offer[0]));
}

#[test]
fn a_full_upgrade_is_offered_no_more() {
    let full: Vec<_> = UPGRADES.into_iter().skip(1).map(|one| (one, 9)).collect();
    let mut hero = Hero::restored(1, 0, &full);
    assert_eq!(hero.rank(Upgrade::Might), UPGRADE_MAX);
    hero.learn(xp_for(1));
    assert_eq!(hero.offer(1), vec![Upgrade::Sling]);
    assert!(!hero.pick(Upgrade::Might));
    assert!(hero.pick(Upgrade::Sling));
}

#[test]
fn upgrades_change_what_they_say() {
    let plain = Hero::default();
    let all: Vec<_> = UPGRADES.into_iter().map(|one| (one, 2)).collect();
    let mut hero = Hero::restored(4, 1, &all);
    assert!(hero.might() > plain.might() && hero.haste() < plain.haste());
    assert!(hero.reach() > plain.reach() && hero.magnet() > plain.magnet());
    assert!(hero.masonry(StructureKind::DartTower) > plain.masonry(StructureKind::DartTower));
    assert_eq!(hero.masonry(StructureKind::Beacon), 1.0);
    assert_eq!(hero.full_health(), HERO_HEALTH + 50.0);
    assert!(hero.wound(10.0).unwrap() < 10.0);
}

#[test]
fn more_health_comes_already_filled() {
    let mut hero = Hero::default();
    hero.learn(xp_for(1));
    hero.wound(50.0);
    assert!(hero.pick(Upgrade::Vigor));
    assert_eq!(hero.health, 75.0);
}

#[test]
fn every_upgrade_has_its_own_key() {
    let keys: std::collections::HashSet<_> = UPGRADES.iter().map(|one| one.key()).collect();
    assert_eq!(keys.len(), UPGRADES.len());
}
