//! Tests for what an explosion breaks.

use super::*;
use crate::entities::Entity;
use crate::items::catalog::tests::{catalog_json, entities};
use crate::items::parse_items;

const HERE: GridPoint = GridPoint { x: 5.0, y: 5.0 };

fn items() -> ItemCatalog {
    parse_items(catalog_json(), &entities()).unwrap()
}

fn spawn(id: &str, x: i32, y: i32, elevation: i32) -> Entity {
    let catalog = entities();
    let blueprint = catalog.entities.iter().find(|one| one.id == id).unwrap();
    Entity::new(x, y, blueprint, elevation)
}

fn broken(world: &[Entity], radius: f64, items: &ItemCatalog) -> Vec<Blasted> {
    blast_targets((HERE, 0.0), radius, world, items)
}

#[test]
fn it_breaks_what_is_near_and_drives_it_away() {
    let world = [
        spawn("tree", 6, 5, 0),
        spawn("rock_small", 5, 3, 0),
        spawn("tree", 9, 5, 0),
        spawn("tree", 5, 6, 4),
    ];
    let found = broken(&world, 2.2, &items());
    assert_eq!(found.len(), 2, "one is far and another high up");
    assert_eq!(found[0].target.anchor, WorldCoord { x: 6, y: 5 });
    assert!(found[0].push.x > 0.0 && found[0].push.y.abs() < 1e-9);
    assert!(found[1].push.y < 0.0);
    assert!(
        found[1].push.y.abs() < found[0].push.x,
        "weaker further out"
    );
}

#[test]
fn what_a_player_built_stands() {
    let mut items = items();
    items.dismantles("tree", Vec::new());
    assert!(broken(&[spawn("tree", 5, 5, 0)], 2.0, &items).is_empty());
}

#[test]
fn it_breaks_only_so_many_the_nearest_first() {
    let world: Vec<Entity> = (0..9).map(|x| spawn("tree", 5 + x, 5, 0)).collect();
    let found = broken(&world, 20.0, &items());
    assert_eq!(found.len(), BLAST_MAX_FELLED);
    assert_eq!(found[0].push, GridPoint { x: 0.0, y: 0.0 });
    assert!(found.iter().all(|one| one.target.anchor.x < 10));
}
