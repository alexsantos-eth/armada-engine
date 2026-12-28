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
    assert_eq!(next.raises, Some(cell));
    assert_eq!(next.sprite, "dart_tower_2");
    assert!(!next.tag.is_empty());
    tower.level = 3;
    let top = row(Some(&tower), 90);
    assert!(top.prices.is_empty() && !top.ready);
    assert_eq!(top.sprite, "dart_tower_3");
}

#[test]
fn the_first_cells_are_the_ones_ahead_and_none_pins_the_player() {
    let at = GridPoint { x: 0.2, y: 0.0 };
    let cells = cells_ahead(at, GridPoint { x: 1.0, y: 0.0 });
    assert!(cells[0].x > 0 && cells[0].y == 0, "{:?}", cells[0]);
    for cell in &cells {
        let far = (f64::from(cell.x) - at.x).hypot(f64::from(cell.y) - at.y);
        assert!(far >= BUILD_GAP, "{cell:?}");
    }
}
