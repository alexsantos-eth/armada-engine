//! Tests for the raiders, the structures and what they cost.

use super::*;
use crate::inventory::Inventory;
use crate::items::parse_items;

const CONTENT: &str = include_str!("../../../../data/combat.json");

pub(crate) fn world_entities() -> EntityCatalog {
    serde_json::from_str(include_str!("../../../../data/entities.json")).unwrap()
}

pub(crate) fn world_items() -> ItemCatalog {
    parse_items(
        include_str!("../../../../data/items.json"),
        &world_entities(),
    )
    .unwrap()
}

/// The content the game ships with.
pub(crate) fn content() -> CombatCatalog {
    parse_combat(CONTENT, &world_items(), &world_entities()).unwrap()
}

fn broken(from: &str, to: &str) -> CombatError {
    assert!(CONTENT.contains(from), "the content says {from}");
    parse_combat(
        &CONTENT.replacen(from, to, 1),
        &world_items(),
        &world_entities(),
    )
    .unwrap_err()
}

#[test]
fn the_content_declares_every_raider_and_structure() {
    let catalog = content();
    for kind in RAIDER_KINDS {
        assert_eq!(catalog.raider(kind).id, kind);
    }
    for kind in STRUCTURE_KINDS {
        assert_eq!(catalog.structure(kind).id, kind);
        assert!(catalog.level(kind, 1).is_some());
        assert!(catalog.level(kind, 0).is_none());
        assert!(catalog.level(kind, 9).is_none());
    }
    assert_eq!(catalog.raiders().len(), RAIDER_KINDS.len());
}

#[test]
fn a_blueprint_tells_its_structure_and_level() {
    let catalog = content();
    assert_eq!(
        catalog.of_blueprint("dart_tower_2"),
        Some((StructureKind::DartTower, 2))
    );
    assert_eq!(
        catalog.of_blueprint("beacon_1"),
        Some((StructureKind::Beacon, 1))
    );
    assert_eq!(catalog.of_blueprint("market_stall"), None);
}

#[test]
fn each_level_of_a_tower_beats_the_one_below() {
    let catalog = content();
    for kind in STRUCTURE_KINDS {
        for pair in catalog.structure(kind).levels.windows(2) {
            assert!(pair[1].health > pair[0].health && pair[1].cooldown <= pair[0].cooldown);
            if kind == StructureKind::Barricade {
                assert!(pair[1].thorns > pair[0].thorns);
                continue;
            }
            assert!(pair[1].range > pair[0].range && pair[1].damage > pair[0].damage);
            assert!(pair[1].chain >= pair[0].chain && pair[1].burn >= pair[0].burn);
        }
    }
}

#[test]
fn wrong_content_is_turned_down_with_its_reason() {
    assert!(matches!(broken("{", "["), CombatError::Json(_)));
    assert_eq!(
        broken("\"schemaVersion\": 1", "\"schemaVersion\": 7"),
        CombatError::Schema(7)
    );
    assert_eq!(
        broken("\"id\": \"runner\"", "\"id\": \"grunt\""),
        CombatError::Roster
    );
    assert_eq!(
        broken("\"health\": 10,", "\"health\": 0,"),
        CombatError::Number("Grunt".to_owned())
    );
    assert_eq!(
        broken("\"cooldown\": 15", "\"cooldown\": 0"),
        CombatError::Number("dart_tower".to_owned())
    );
    assert_eq!(
        broken("\"item\": \"wood\"", "\"item\": \"cheese\""),
        CombatError::UnknownItem("cheese".to_owned())
    );
    assert_eq!(
        broken(
            "\"blueprint\": \"dart_tower_1\"",
            "\"blueprint\": \"castle\""
        ),
        CombatError::UnknownBlueprint("castle".to_owned())
    );
}

#[test]
fn every_error_reads_as_a_sentence() {
    for error in [
        CombatError::Json("x".to_owned()),
        CombatError::Schema(3),
        CombatError::Roster,
        CombatError::Number("x".to_owned()),
        CombatError::UnknownItem("x".to_owned()),
        CombatError::UnknownBlueprint("x".to_owned()),
    ] {
        assert!(error.to_string().contains(' '));
    }
}

#[test]
fn paying_takes_the_whole_cost_or_nothing() {
    let items = world_items();
    let mut inventory = Inventory::new(8);
    let cost = content()
        .level(StructureKind::DartTower, 1)
        .unwrap()
        .cost
        .clone();
    inventory.add("wood", cost[0].amount, &items);
    assert!(!affords(&inventory, &cost));
    assert!(!pay(&mut inventory, &cost));
    assert_eq!(inventory.count("wood"), cost[0].amount);
    inventory.add("fiber", cost[1].amount + 1, &items);
    assert!(pay(&mut inventory, &cost));
    assert_eq!((inventory.count("wood"), inventory.count("fiber")), (0, 1));
}

#[test]
fn a_thrifty_hand_pays_three_quarters_rounded_up() {
    let cost = [Cost {
        item: "wood".to_owned(),
        amount: 5,
    }];
    assert_eq!(price_of(&cost, false), cost);
    assert_eq!(price_of(&cost, true)[0].amount, 4);
}

#[test]
fn every_raider_may_leave_something_and_the_king_always_does() {
    let catalog = content();
    for kind in RAIDER_KINDS {
        let raider = catalog.raider(kind);
        assert!(!raider.loot.is_empty() && raider.boon > 0.0);
    }
    let king = catalog.raider(RaiderKind::King);
    assert!(king.boon >= 1.0 && king.loot.iter().all(|loot| loot.chance >= 1.0));
}

#[test]
fn a_raider_cannot_leave_what_is_no_item() {
    assert_eq!(
        broken(
            "\"item\": \"horn\", \"amount\": 1",
            "\"item\": \"tooth\", \"amount\": 1"
        ),
        CombatError::UnknownItem("tooth".to_owned())
    );
}

#[test]
fn taking_a_structure_down_gives_back_most_of_all_its_levels() {
    let catalog = content();
    let mut items = world_items();
    catalog.teach_dismantling(&mut items);
    for kind in STRUCTURE_KINDS {
        for (index, level) in catalog.structure(kind).levels.iter().enumerate() {
            let spent: u32 = catalog.structure(kind).levels[..=index]
                .iter()
                .flat_map(|one| &one.cost)
                .map(|cost| cost.amount)
                .sum();
            let rule = items.harvest_rule(&level.blueprint).expect("a rule");
            let back: u32 = rule.yields.iter().map(|one| one.amount).sum();
            assert!(rule.built && back < spent && back * 2 > spent, "{kind:?}");
        }
    }
    let first = catalog.refund(StructureKind::DartTower, 1);
    assert_eq!(
        first,
        vec![
            Cost {
                item: "wood".into(),
                amount: 6
            },
            Cost {
                item: "fiber".into(),
                amount: 3
            }
        ]
    );
}

#[test]
fn it_counts_how_many_times_a_price_is_covered() {
    let cost = |item: &str, amount: u32| Cost {
        item: item.to_owned(),
        amount,
    };
    let items = world_items();
    let mut bag = Inventory::new(4);
    let _ = bag.add("wood", 25, &items);
    let _ = bag.add("stone", 9, &items);
    assert_eq!(times_affordable(&bag, &[cost("wood", 6)]), 4);
    assert_eq!(
        times_affordable(&bag, &[cost("wood", 6), cost("stone", 4)]),
        2
    );
    assert_eq!(times_affordable(&bag, &[cost("fiber", 1)]), 0);
}
