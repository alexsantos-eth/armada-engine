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

fn row(wood: u32) -> BuildRow {
    let mut inventory = Inventory::new(8);
    let (_, items) = items();
    for item in ["wood", "fiber"] {
        let _ = inventory.add(item, wood, &items);
    }
    build_row(
        StructureKind::DartTower,
        &catalog(),
        (&inventory, false),
        |id| Some(id.to_owned()),
    )
}

#[test]
fn a_row_marks_what_the_player_lacks() {
    let poor = row(4);
    assert!(!poor.ready);
    let covered: Vec<bool> = poor.prices.iter().map(|price| price.covered).collect();
    assert_eq!(covered, [false, true]);
    assert!(row(8).ready);
    assert_eq!(poor.sprite, "dart_tower_1");
}

#[test]
fn a_thrifty_hand_sees_a_lower_price() {
    let price = |cheap| {
        let inventory = Inventory::new(8);
        let row = build_row(
            StructureKind::DartTower,
            &catalog(),
            (&inventory, cheap),
            |_| None,
        );
        row.prices.iter().map(|price| price.amount).sum::<u32>()
    };
    assert!(price(true) < price(false));
}

#[test]
fn a_row_always_builds_another_one() {
    let rich = row(40);
    assert_eq!(
        rich.take,
        RowTake::Place(Plan::Defence(StructureKind::DartTower))
    );
    assert!(rich.ready && rich.count > 1 && rich.tag.is_empty());
}

#[test]
fn every_shelf_and_every_entry_has_a_face_and_a_name() {
    let catalog = building();
    let find = |id: &str| Some(id.to_owned());
    let shelves = shelf_rows(
        &catalog,
        (|_: &_| true, |shelf| shelf as u32, |_: &str| false),
        find,
    );
    assert_eq!(shelves.len(), catalog.groups().len() + 1);
    for (index, shelf) in shelves.iter().enumerate() {
        assert_eq!(shelf.take, RowTake::Open(index));
        assert!(!(shelf.sprite.is_empty() && shelf.icon.is_none()) && shelf.ready);
        assert!(!shelf.name.contains("building."), "{}", shelf.name);
    }
    let purse = Inventory::new(4);
    for group in catalog.groups() {
        for entry in &group.entries {
            let row = entry_row(
                (group, true),
                entry,
                (&purse, false),
                (find, |_: &str| false),
            );
            assert!(
                !(row.sprite.is_empty() && row.icon.is_none()),
                "{}",
                entry.id
            );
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
    let row = |allowed| {
        entry_row(
            (houses, allowed),
            hut,
            (&purse, false),
            (|_| None, |_: &str| false),
        )
    };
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

#[test]
fn a_gadget_is_made_once_and_then_marked_as_had() {
    let catalog = building();
    let (group, entry) = catalog.entry("compass").unwrap();
    let mut purse = Inventory::new(8);
    let (_, items) = items();
    let none = |_: &str| None;
    let poor = entry_row(
        (group, true),
        entry,
        (&purse, false),
        (none, |_: &str| false),
    );
    assert_eq!(poor.take, RowTake::Craft("compass".into()));
    assert!(!poor.ready && poor.icon.as_deref() == Some("compass"));
    for cost in &entry.cost {
        let _ = purse.add(&cost.item, cost.amount, &items);
    }
    let rich = entry_row(
        (group, true),
        entry,
        (&purse, false),
        (none, |_: &str| false),
    );
    assert!(rich.ready && rich.count == 1);
    let had = entry_row(
        (group, true),
        entry,
        (&purse, false),
        (none, |_: &str| true),
    );
    assert!(!had.ready && had.count == 0 && !had.about.is_empty());
}

#[test]
fn a_price_tells_carried_over_needed() {
    let price = Price {
        item: "wood".to_owned(),
        have: 2,
        amount: 5,
        covered: false,
    };
    assert_eq!(price.tally(), "2/5");
}
