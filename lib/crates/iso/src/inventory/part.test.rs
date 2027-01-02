//! Tests for what a new player carries and for reading the saves the game already has.

use super::*;
use crate::items::catalog::tests::{catalog_json, entities};
use crate::items::{ItemCatalog, parse_items};
use serde_json::json;

fn items() -> ItemCatalog {
    parse_items(catalog_json(), &entities()).unwrap()
}

/// A save as versions of the game before the engine's inventory wrote it.
fn old_save() -> serde_json::Value {
    json!({
        "inventory": {
            "version": 1,
            "slots": [{ "item": "wood", "count": 7 }, null, { "item": "gold", "count": 2 }, null],
            "tools": ["flint_axe", "laser", "copper_pickaxe"],
        }
    })
}

#[test]
fn a_new_player_has_empty_slots_and_the_starting_tools() {
    let load = starting_load(STARTING_SLOTS, &items());
    assert_eq!(load.inventory.capacity(), 12);
    assert!(load.inventory.slots().iter().all(Option::is_none));
    assert_eq!(load.belt.carried(), ["flint_axe", "stone_pickaxe"]);
}

#[test]
fn a_save_of_an_older_version_of_the_game_is_read() {
    let restored = saved_load(&old_save(), 4, &items()).unwrap();
    assert_eq!(restored.carried.inventory.count("wood"), 7);
    assert_eq!(
        restored.carried.belt.carried(),
        ["flint_axe", "copper_pickaxe"]
    );
    assert_eq!(restored.dropped, ["gold", "laser"]);
}

#[test]
fn what_is_written_has_the_shape_of_the_older_saves() {
    let items = items();
    let mut load = starting_load(2, &items);
    load.inventory.add("wood", 7, &items);
    let written = INVENTORY_FORMAT.write(json!({}), &load);
    let expected = json!({
        "inventory": {
            "version": 1,
            "slots": [{ "item": "wood", "count": 7 }, null],
            "tools": ["flint_axe", "stone_pickaxe"],
        }
    });
    assert_eq!(written, expected);
}

#[test]
fn a_save_without_the_part_has_nothing_carried() {
    assert_eq!(saved_load(&json!({}), 4, &items()), None);
}
