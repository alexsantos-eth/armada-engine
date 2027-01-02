//! Tests for the tool perks: doubled yields, the area neighbours and the magnet reach.

use super::*;
use crate::entities::{Entity, EntityCatalog};
use crate::items::catalog::tests::{catalog_json, entities};
use crate::items::{ItemCatalog, parse_items};

fn items() -> ItemCatalog {
    let mut value: serde_json::Value = serde_json::from_str(catalog_json()).unwrap();
    let tools = value["tools"].as_array_mut().unwrap();
    tools.push(serde_json::json!(
        { "id": "bone_axe", "name": "Hacha de hueso", "kind": "axe", "tier": 2, "perk": "area" }
    ));
    tools.push(serde_json::json!(
        { "id": "double_pick", "name": "Pico doble", "kind": "pickaxe", "tier": 1, "perk": "double" }
    ));
    tools.push(serde_json::json!(
        { "id": "trap", "name": "Trampa", "kind": "net", "tier": 1, "perk": "magnet" }
    ));
    parse_items(&value.to_string(), &entities()).unwrap()
}

fn carrying(items: &ItemCatalog, tools: &[&str]) -> Carried {
    let mut carried = crate::inventory::starting_load(4, items);
    for tool in tools {
        assert!(carried.belt.gain(tool, items));
    }
    carried
}

fn spawn(catalog: &EntityCatalog, id: &str, x: i32, y: i32, elevation: i32) -> Entity {
    let blueprint = catalog.entities.iter().find(|b| b.id == id).unwrap();
    Entity::new(x, y, blueprint, elevation)
}

fn target(world: &[Entity], index: usize) -> HarvestTarget {
    let entity = &world[index];
    let anchor = WorldCoord {
        x: entity.x(),
        y: entity.y(),
    };
    HarvestTarget {
        id: entity.id().to_owned(),
        anchor,
        blueprint: entity.type_().to_owned(),
        elevation: entity.elevation(),
        nearest: anchor,
        gap: 0.0,
        in_reach: true,
    }
}

#[test]
fn yields_double_only_for_the_family_of_the_tool() {
    let items = items();
    let plain = carrying(&items, &[]);
    let doubled = carrying(&items, &["double_pick"]);
    assert_eq!(perk_yields("rock_small", &plain, &items)[0].amount, 2);
    assert_eq!(perk_yields("rock_small", &doubled, &items)[0].amount, 4);
    assert_eq!(perk_yields("tree", &doubled, &items)[0].amount, 3);
    assert!(perk_yields("rabbit", &doubled, &items).is_empty());
}

#[test]
fn the_magnet_reaches_twice_as_far_with_a_magnet_tool() {
    let items = items();
    assert_eq!(magnet_factor(&carrying(&items, &[]), &items), 1.0);
    assert_eq!(
        magnet_factor(&carrying(&items, &["trap"]), &items),
        MAGNET_FACTOR
    );
}

#[test]
fn an_area_tool_fells_the_near_neighbours_of_its_family_nearest_first() {
    let items = items();
    let catalog = entities();
    let world = [
        spawn(&catalog, "tree", 0, 0, 0),
        spawn(&catalog, "tree_2", 2, 0, 0),
        spawn(&catalog, "tree", 1, 1, 0),
        spawn(&catalog, "tree", 5, 0, 0),
        spawn(&catalog, "rock_small", 1, 0, 0),
        spawn(&catalog, "tree", 1, -1, 3),
    ];
    let carried = carrying(&items, &["bone_axe"]);
    let found = area_targets(&target(&world, 0), &world, &carried, &items);
    let ids: Vec<&str> = found.iter().map(|each| each.id.as_str()).collect();
    assert_eq!(ids, ["tree@1,1", "tree_2@2,0"]);
}

#[test]
fn without_an_area_tool_or_for_a_hand_target_nothing_falls_along() {
    let items = items();
    let catalog = entities();
    let world = [
        spawn(&catalog, "tree", 0, 0, 0),
        spawn(&catalog, "tree", 1, 1, 0),
        spawn(&catalog, "tall_grass", 1, 0, 0),
        spawn(&catalog, "tall_grass", 0, 1, 0),
    ];
    let plain = carrying(&items, &[]);
    assert!(area_targets(&target(&world, 0), &world, &plain, &items).is_empty());
    let axe = carrying(&items, &["bone_axe"]);
    assert!(area_targets(&target(&world, 2), &world, &axe, &items).is_empty());
    assert!(area_targets(&target(&world, 0), &world, &plain, &items).is_empty());
}

#[test]
fn an_area_blow_stops_at_the_cap() {
    let items = items();
    let catalog = entities();
    let mut world = vec![spawn(&catalog, "tree", 0, 0, 0)];
    for x in 1..=2 {
        for y in -1..=1 {
            world.push(spawn(&catalog, "tree", x, y, 0));
        }
    }
    let carried = carrying(&items, &["bone_axe"]);
    let found = area_targets(&target(&world, 0), &world, &carried, &items);
    assert_eq!(found.len(), AREA_MAX_EXTRA);
}

#[test]
fn a_neighbour_the_tools_cannot_gather_is_left_standing() {
    let catalog = entities();
    let world = [
        spawn(&catalog, "tree", 0, 0, 0),
        spawn(&catalog, "tree", 1, 0, 0),
    ];
    let mut value: serde_json::Value = serde_json::from_str(catalog_json()).unwrap();
    value["harvest"][0]["tier"] = serde_json::json!(5);
    value["tools"]
        .as_array_mut()
        .unwrap()
        .push(serde_json::json!(
            { "id": "bone_axe", "name": "Hacha", "kind": "axe", "tier": 2, "perk": "area" }
        ));
    let hard = parse_items(&value.to_string(), &entities()).unwrap();
    let carried = carrying(&hard, &["bone_axe"]);
    assert!(area_targets(&target(&world, 0), &world, &carried, &hard).is_empty());
}
