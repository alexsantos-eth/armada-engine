//! Tests for the build list.

use iso::items::ItemCatalog;

use super::*;

fn items() -> (iso::entities::EntityCatalog, ItemCatalog) {
    let entities = serde_json::from_str(include_str!("../../data/entities.json")).unwrap();
    let items = iso::items::parse_items(include_str!("../../data/items.json"), &entities).unwrap();
    (entities, items)
}

/// The game's own combat content.
pub(crate) fn catalog() -> CombatCatalog {
    let (entities, items) = items();
    iso::combat::parse_combat(include_str!("../../data/combat.json"), &items, &entities).unwrap()
}

/// The game's own building list.
pub(crate) fn building() -> BuildingCatalog {
    let (entities, items) = items();
    iso::building::parse_building(include_str!("../../data/building.json"), &items, &entities)
        .unwrap()
}

fn row(beside: Option<&Structure>, wood: u32) -> BuildRow {
    let mut inventory = Inventory::new(8);
    let (_, items) = items();
    for item in ["wood", "fiber"] {
        let _ = inventory.add(item, wood, &items);
    }
    build_row(
        StructureKind::DartTower,
        &catalog(),
        beside,
        (&inventory, false),
        |id| Some(id.to_owned()),
    )
}

#[test]
fn a_row_marks_what_the_player_lacks() {
    let poor = row(None, 4);
    assert!(!poor.ready);
    let covered: Vec<bool> = poor.prices.iter().map(|price| price.covered).collect();
    assert_eq!(covered, [false, true]);
    assert!(row(None, 8).ready);
    assert_eq!(poor.sprite, "dart_tower_1");
}

#[test]
fn a_thrifty_hand_sees_a_lower_price() {
    let price = |cheap| {
        let inventory = Inventory::new(8);
        let row = build_row(
            StructureKind::DartTower,
            &catalog(),
            None,
            (&inventory, cheap),
            |_| None,
        );
        row.prices.iter().map(|price| price.amount).sum::<u32>()
    };
    assert!(price(true) < price(false));
}

#[test]
fn beside_a_tower_the_row_raises_it() {
    let cell = WorldCoord { x: 3, y: 4 };
    let mut tower = Structure::built(&catalog(), StructureKind::DartTower, cell, 0);
    let next = row(Some(&tower), 0);
    assert_eq!(next.take, RowTake::Raise(StructureKind::DartTower, cell));
    assert_eq!(next.sprite, "dart_tower_2");
    assert!(!next.tag.is_empty());
    tower.level = 3;
    let top = row(Some(&tower), 90);
    assert!(top.prices.is_empty() && !top.ready);
    assert_eq!(top.sprite, "dart_tower_3");
}

#[test]
fn every_shelf_and_every_entry_has_a_face_and_a_name() {
    let catalog = building();
    let find = |id: &str| Some(id.to_owned());
    let shelves = shelf_rows(&catalog, (|_: &_| true, |shelf| shelf as u32), find);
    assert_eq!(shelves.len(), catalog.groups().len() + 1);
    assert!(shelves.len() <= BUILD_ROWS, "all the shelves fit a page");
    for (index, shelf) in shelves.iter().enumerate() {
        assert_eq!(shelf.take, RowTake::Open(index));
        assert!(!shelf.sprite.is_empty() && shelf.ready);
        assert!(!shelf.name.contains("building."), "{}", shelf.name);
    }
    let purse = Inventory::new(4);
    for group in catalog.groups() {
        for entry in &group.entries {
            let row = entry_row((group, true), entry, (&purse, false), find);
            assert!(!row.sprite.is_empty(), "{}", entry.id);
            assert!(!row.name.contains("building."), "{}", row.name);
            assert!(!row.prices.is_empty() && !row.ready);
        }
    }
}

#[test]
fn a_shelf_says_what_it_needs_and_keeps_its_rows_shut() {
    let (_, items) = items();
    let catalog = building();
    let (houses, hut) = catalog.entry("hut").unwrap();
    let mut purse = Inventory::new(20);
    for cost in &hut.cost {
        let _ = purse.add(&cost.item, cost.amount, &items);
    }
    let row = |allowed| entry_row((houses, allowed), hut, (&purse, false), |_| None);
    assert!(row(true).ready && row(true).about.is_empty());
    assert!(!row(false).ready && !row(false).about.is_empty());
}

#[test]
fn the_pages_go_round_and_the_way_back_leaves_the_shelf() {
    let all: Vec<usize> = (0..15).collect();
    let mut shelf = Shelf {
        open: Some(2),
        page: 0,
    };
    assert_eq!(Shelf::pages(all.len()), 3);
    assert_eq!(shelf.page_of(&all), [0, 1, 2, 3, 4, 5]);
    shelf.turn(BuildPress::Less, all.len());
    assert_eq!(shelf.page_of(&all), [12, 13, 14]);
    shelf.turn(BuildPress::More, all.len());
    assert_eq!(shelf.page, 0);
    shelf.turn(BuildPress::Back, all.len());
    assert_eq!(shelf, Shelf::default());
    assert_eq!(Shelf::pages(0), 1);
}
