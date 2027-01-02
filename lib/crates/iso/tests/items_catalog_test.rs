use iso::harvest::{HarvestInput, HarvestStatus, HarvestTarget, Harvester};
use iso::inventory::Tools;
use iso::inventory::{Carried, STARTING_SLOTS};
use iso::items::{ItemCatalog, parse_items};

fn items() -> ItemCatalog {
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../../data/entities.json"))
            .expect("the entity catalog is valid JSON");
    parse_items(include_str!("../../../data/items.json"), &entities)
        .expect("the shipped item content validates")
}

fn gather(blueprint: &str, carried: &Carried, items: &ItemCatalog) -> HarvestStatus {
    let target = HarvestTarget {
        id: format!("{blueprint}@0,0"),
        anchor: iso::grid::WorldCoord { x: 0, y: 0 },
        blueprint: blueprint.to_owned(),
        elevation: 0,
        nearest: iso::grid::WorldCoord { x: 1, y: 0 },
        gap: 0.0,
        in_reach: true,
    };
    let mut harvester = Harvester::default();
    let mut status = HarvestStatus::Idle;
    for _ in 0..1_000 {
        status = harvester.step(
            HarvestInput {
                held: true,
                target: Some(&target),
                ticks: 1,
            },
            carried,
            items,
        );
        if !matches!(status, HarvestStatus::Working { .. }) {
            break;
        }
    }
    status
}

#[test]
fn a_new_player_gathers_by_hand_and_the_rest_with_the_first_tools() {
    let items = items();
    let mut carried = iso::inventory::starting_load(STARTING_SLOTS, &items);
    let gathers =
        |carried: &Carried, blueprint: &str, item: &str| match gather(blueprint, carried, &items) {
            HarvestStatus::Done { yields, .. } => yields[0].item == item,
            _ => false,
        };
    assert!(items.starting_tools().is_empty());
    for (blueprint, item) in [
        ("tall_grass", "fiber"),
        ("bush", "leaf"),
        ("mushrooms", "mushroom"),
    ] {
        assert!(gathers(&carried, blueprint, item), "{blueprint}");
    }
    for (tool, blueprint, item) in [
        ("flint_axe", "tree", "wood"),
        ("stone_pickaxe", "rock_small", "stone"),
    ] {
        assert!(!gathers(&carried, blueprint, item), "{blueprint}");
        assert!(carried.belt.gain(tool, &items));
        assert!(gathers(&carried, blueprint, item), "{blueprint}");
    }
}

#[test]
fn ore_and_large_groves_wait_for_better_tools() {
    let items = items();
    let carried = iso::inventory::starting_load(STARTING_SLOTS, &items);
    for blueprint in ["ore_vein", "grove_x"] {
        assert!(
            matches!(
                gather(blueprint, &carried, &items),
                HarvestStatus::Blocked { .. }
            ),
            "{blueprint} should need a better tool"
        );
    }
}

#[test]
fn every_gatherable_entity_has_a_collectable_piece_for_each_item_it_yields() {
    let entities: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../../data/entities.json")).unwrap();
    let items = items();
    let parts =
        iso::debris::parse_parts(include_str!("../../../content/json/entity-parts.json")).unwrap();
    for entity in &entities.entities {
        let Some(rule) = items.harvest_rule(&entity.id) else {
            continue;
        };
        let built = parts
            .of_sprite(&entity.asset.sprite)
            .unwrap_or_else(|| panic!("{} has no parts", entity.id));
        for gained in &rule.yields {
            let names = &items.item(&gained.item).unwrap().pieces;
            assert!(
                built
                    .parts
                    .iter()
                    .any(|part| part.collect && names.contains(&part.piece)),
                "{} has no collectable piece for {}",
                entity.id,
                gained.item
            );
        }
    }
}
