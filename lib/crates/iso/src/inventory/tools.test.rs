//! Tests for the toolbelt: which tools the player carries and the best one of each kind.

use super::*;
use crate::items::catalog::tests::{catalog_json, entities};
use crate::items::{ItemCatalog, ToolKind, parse_items};

fn items() -> ItemCatalog {
    parse_items(catalog_json(), &entities()).unwrap()
}

#[test]
fn a_new_player_carries_the_starting_tools() {
    let belt = starting_tools(&items());
    assert_eq!(belt.carried(), ["flint_axe", "stone_pickaxe"]);
}

#[test]
fn the_best_tier_of_a_kind_wins() {
    let mut belt = starting_tools(&items());
    assert_eq!(belt.best_tier(ToolKind::Pickaxe, &items()), Some(1));
    assert!(belt.gain("copper_pickaxe", &items()));
    assert_eq!(belt.best_tier(ToolKind::Pickaxe, &items()), Some(3));
    assert_eq!(belt.best_tier(ToolKind::Net, &items()), None);
}

#[test]
fn the_best_tool_of_a_kind_is_the_one_in_hand() {
    let mut belt = starting_tools(&items());
    assert_eq!(
        belt.best_of(ToolKind::Axe, &items())
            .map(|tool| tool.id.as_str()),
        Some("flint_axe")
    );
    assert!(belt.gain("copper_pickaxe", &items()));
    assert_eq!(
        belt.best_of(ToolKind::Pickaxe, &items())
            .map(|tool| tool.id.as_str()),
        Some("copper_pickaxe")
    );
    // A second unit of a lower tier does not take its place.
    assert!(belt.gain("stone_pickaxe", &items()));
    assert_eq!(
        belt.best_of(ToolKind::Pickaxe, &items())
            .map(|tool| tool.id.as_str()),
        Some("copper_pickaxe")
    );
    assert!(belt.best_of(ToolKind::Net, &items()).is_none());
}

#[test]
fn a_tool_must_exist_and_can_be_carried_more_than_once() {
    let mut belt = starting_tools(&items());
    assert!(!belt.gain("laser", &items()));
    assert_eq!(belt.carried().len(), 2);
    assert!(belt.gain("flint_axe", &items()));
    assert_eq!(belt.count("flint_axe"), 2);
    assert_eq!(belt.count("laser"), 0);
    // The distinct tools keep their order, each with its count.
    assert_eq!(belt.owned(), vec![("flint_axe", 2), ("stone_pickaxe", 1)]);
}
