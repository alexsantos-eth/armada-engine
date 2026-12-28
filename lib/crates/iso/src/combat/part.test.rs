//! Tests for the fight inside a save.

use super::*;
use crate::combat::catalog::{StructureKind, tests::content};

#[test]
fn a_saved_fight_comes_back_as_it_was() {
    let catalog = content();
    let mut combat = Combat::restored(
        7,
        Hero::restored(4, 2, &[(Upgrade::Orbit, 2)]),
        6,
        Vec::new(),
    );
    let cell = WorldCoord { x: 3, y: -2 };
    combat.build(&catalog, StructureKind::BoulderTower, cell, 1);
    combat.raise(&catalog, cell);
    let systems = with_combat(serde_json::json!({ "economy": 1 }), &combat, &catalog);
    assert_eq!(systems["economy"], 1);
    let back = saved_combat(&systems, &catalog, 7).unwrap();
    assert_eq!(back.raids.wave, 6);
    assert_eq!((back.hero.level, back.hero.xp), (4, 2));
    assert_eq!(back.hero.ranks(), combat.hero.ranks());
    let mut whole = combat.structures()[0].clone();
    whole.rising = 0;
    assert_eq!(
        back.structures(),
        [whole],
        "what stood does not go up again"
    );
}

#[test]
fn a_save_without_the_part_or_of_another_version_has_none() {
    let catalog = content();
    assert!(saved_combat(&serde_json::json!({}), &catalog, 1).is_none());
    let mut systems = with_combat(serde_json::Value::Null, &Combat::new(1), &catalog);
    systems[COMBAT_PART]["version"] = 99.into();
    assert!(saved_combat(&systems, &catalog, 1).is_none());
}

#[test]
fn a_structure_the_content_no_longer_knows_is_left_out() {
    let catalog = content();
    let mut combat = Combat::new(1);
    combat.build(
        &catalog,
        StructureKind::Beacon,
        WorldCoord { x: 0, y: 0 },
        0,
    );
    let mut systems = with_combat(serde_json::json!({}), &combat, &catalog);
    systems[COMBAT_PART]["structures"][0]["blueprint"] = "castle".into();
    let back = saved_combat(&systems, &catalog, 1).unwrap();
    assert!(back.structures().is_empty());
}
