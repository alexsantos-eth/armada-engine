use super::*;
use crate::entities::blueprint::*;
use crate::entities::validation::CATALOG_SCHEMA_VERSION;
use crate::grid::{WorldCoord, WorldRect};
use crate::settlements::{WorldSettlements, ZoneRole, parse_settlements};
use crate::terrain::TerrainMaterial;

fn blueprint(id: &str, length: i32, axis: EntityLengthAxis) -> EntityBlueprint {
    EntityBlueprint {
        npc: None,
        id: id.to_owned(),
        asset: EntityAsset {
            sprite: format!("/assets/{id}.svg"),
            reflection: None,
            color_replacements: None,
            sway: None,
            contact_shadow: None,
            draw_under_player: false,
            fire: false,
            effect: None,
            light: None,
        },
        shape: EntityShape {
            whole_collision: false,
            arms: Vec::new(),
            height: 2,
            length,
            width: 1,
            axis,
            collision: vec![1.0; length as usize],
        },
        placement: EntityPlacement {
            surfaces: vec![TerrainMaterial::Grass; length as usize],
            additional_surfaces: vec![],
            road_access: true,
            excluded_surfaces: vec![],
            by_hand: false,
        },
    }
}

fn catalog() -> EntityCatalog {
    EntityCatalog {
        schema_version: CATALOG_SCHEMA_VERSION,
        entities: vec![
            blueprint("hut", 1, EntityLengthAxis::X),
            blueprint("cottage", 1, EntityLengthAxis::X),
            blueprint("mead_hall_x", 2, EntityLengthAxis::X),
            blueprint("mead_hall_y", 2, EntityLengthAxis::Y),
        ],
    }
}

fn settlements(catalog: &EntityCatalog) -> WorldSettlements {
    settlements_with(catalog, false)
}

fn settlements_with(catalog: &EntityCatalog, uniform: bool) -> WorldSettlements {
    settlements_weighing(catalog, uniform, r#""hut": 1.0, "cottage": 1.0"#)
}

fn settlements_weighing(catalog: &EntityCatalog, uniform: bool, homes: &str) -> WorldSettlements {
    settlements_dressed(catalog, uniform, homes, "")
}

fn settlements_dressed(
    catalog: &EntityCatalog,
    uniform: bool,
    homes: &str,
    plot: &str,
) -> WorldSettlements {
    let weights: String = catalog
        .entities
        .iter()
        .map(|blueprint| format!(r#""{}": 1.0"#, blueprint.id))
        .collect::<Vec<_>>()
        .join(", ");
    let wfc = crate::entities::wfc::parse_wfc(
        &format!(
            r#"{{ "schemaVersion": 2, "emptyWeight": 10.0,
             "weights": {{ {weights} }},
             "families": {{ "mead_hall": ["mead_hall_x", "mead_hall_y"] }} }}"#
        ),
        catalog,
        None,
    )
    .expect("fixture wfc validates");
    let json = format!(
        r#"{{
      "schemaVersion": 2, "spacing": 60, "chance": 1.0,
      "layout": {{ "blocks": {{ "min": 3, "max": 3 }}, "block": 5, "street": 1, "edge": 2,
                  "exit": 4, "trim": 0.0, "frontPark": 0.0, "lots": {{ "min": 3, "max": 3 }} }},
      "plot": {{ {plot} }},
      "wilderness": {{ "default": 1.0 }},
      "greens": {{ "spacing": 6.0, "tight": 2.0, "near": 3.0, "far": 9.0, "front": 2,
                  "patio": {{ "chance": 0.0, "min": 0, "max": 0, "reach": 1, "groveChance": 0.0 }} }},
      "zones": [
        {{ "id": "center", "role": "center", "lots": {{ "mead_hall": 1000.0, "cottage": 1.0 }} }},
        {{ "id": "homes", "role": "residential", "share": 1.0, "uniform": {uniform},
           "lots": {{ {homes} }} }},
        {{ "id": "park", "role": "park", "share": 0.0 }},
        {{ "id": "edge", "role": "edge" }},
        {{ "id": "street", "role": "street" }}
      ]
    }}"#
    );
    WorldSettlements::new(
        11,
        &parse_settlements(&json, catalog, &wfc).expect("fixture settlements validate"),
    )
}

fn grass(area: WorldRect) -> Vec<TerrainColumn> {
    (area.min_x..=area.max_x)
        .flat_map(|x| {
            (area.min_y..=area.max_y).map(move |y| TerrainColumn {
                coord: WorldCoord { x, y },
                elevation: 0,
                surface: TerrainMaterial::Grass,
                walkable: true,
            })
        })
        .collect()
}

fn site_area(field: &WorldSettlements) -> WorldRect {
    let spacing = field.config().spacing;
    WorldRect {
        min_x: 0,
        min_y: 0,
        max_x: spacing - 1,
        max_y: spacing - 1,
    }
}

fn raise(columns: &[TerrainColumn], field: &WorldSettlements) -> Vec<Entity> {
    let mut placed = SpatialIndex::new();
    raise_lots(
        columns,
        &catalog(),
        &mut placed,
        LotsContent {
            settlements: field,
            seed: 3,
        },
    )
}

/// The building a lot raised: the entity whose anchor column lies in the lot's plot.
fn building_of<'a>(lot: &Lot, built: &'a [Entity]) -> Option<&'a Entity> {
    built.iter().find(|entity| {
        (lot.anchor.x..lot.anchor.x + lot.span).contains(&entity.x())
            && (lot.anchor.y..lot.anchor.y + lot.span).contains(&entity.y())
    })
}

#[test]
fn every_lot_raises_one_building_in_its_plot() {
    let catalog = catalog();
    let field = settlements(&catalog);
    let area = site_area(&field);
    let lots = field.lots_in(area);
    let built = raise(&grass(area), &field);
    assert_eq!(built.len(), lots.len());
    for lot in &lots {
        assert!(building_of(lot, &built).is_some(), "{lot:?}");
    }
}

#[test]
fn a_building_stands_at_the_back_of_its_plot() {
    let catalog = catalog();
    let field = settlements(&catalog);
    let area = site_area(&field);
    let built = raise(&grass(area), &field);
    for lot in field.lots_in(area) {
        assert_eq!(lot.span, 2, "{lot:?}");
        let entity = building_of(&lot, &built).expect("every lot is raised");
        let (nx, ny) = (entity.size().0, entity.size().1);
        assert_eq!(
            (entity.x() + nx, entity.y() + ny),
            (lot.anchor.x + 2, lot.anchor.y + 2),
            "{} in {lot:?}",
            entity.type_()
        );
    }
}

#[test]
fn a_lot_raises_only_what_its_zone_weighs() {
    let catalog = catalog();
    let field = settlements(&catalog);
    let area = site_area(&field);
    let centre = field.config().zone_of(ZoneRole::Center);
    let built = raise(&grass(area), &field);
    for lot in field.lots_in(area) {
        let entity = building_of(&lot, &built).expect("every lot is raised");
        if Some(lot.zone) == centre {
            assert!(
                entity.type_().starts_with("mead_hall") || entity.type_() == "cottage",
                "{}",
                entity.type_()
            );
        } else {
            assert!(
                ["hut", "cottage"].contains(&entity.type_()),
                "{}",
                entity.type_()
            );
        }
    }
}

#[test]
fn a_building_that_does_not_fit_gives_way_to_the_next_one_its_zone_weighs() {
    let catalog = catalog();
    let field = settlements(&catalog);
    let centre = field.config().zone_of(ZoneRole::Center);
    let lot = field
        .lots_in(site_area(&field))
        .into_iter()
        .find(|lot| Some(lot.zone) == centre)
        .expect("the centre raises a lot");
    let mut columns = grass(site_area(&field));
    for column in columns.iter_mut().filter(|column| {
        column.coord
            == WorldCoord {
                x: lot.anchor.x,
                y: lot.anchor.y + 1,
            }
            || column.coord
                == WorldCoord {
                    x: lot.anchor.x + 1,
                    y: lot.anchor.y,
                }
    }) {
        column.surface = TerrainMaterial::Water;
        column.elevation = -1;
        column.walkable = false;
    }
    let built = raise(&columns, &field);
    let hall = building_of(&lot, &built).expect("the lot still raises a building");
    assert_eq!(hall.type_(), "cottage");
}

#[test]
fn a_lot_on_water_raises_nothing() {
    let catalog = catalog();
    let field = settlements(&catalog);
    let area = site_area(&field);
    let lots = field.lots_in(area);
    let flooded = WorldCoord {
        x: lots[0].anchor.x + 1,
        y: lots[0].anchor.y + 1,
    };
    let mut columns = grass(area);
    for column in columns.iter_mut().filter(|column| column.coord == flooded) {
        column.surface = TerrainMaterial::Water;
        column.elevation = -1;
        column.walkable = false;
    }
    let built = raise(&columns, &field);
    assert_eq!(built.len(), lots.len() - 1);
    assert!(building_of(&lots[0], &built).is_none());
}

#[test]
fn raising_the_same_chunk_twice_raises_the_same_buildings() {
    let catalog = catalog();
    let field = settlements(&catalog);
    let columns = grass(site_area(&field));
    assert!(raise(&columns, &field) == raise(&columns, &field));
}

#[test]
fn nothing_is_raised_where_no_settlement_stands() {
    let catalog = catalog();
    let field = settlements(&catalog);
    let spacing = field.config().spacing;
    let bounds = field
        .lots_in(site_area(&field))
        .iter()
        .map(|lot| lot.anchor.x)
        .min()
        .expect("lots");
    let wild = WorldRect {
        min_x: 0,
        min_y: 0,
        max_x: bounds - 6,
        max_y: spacing - 1,
    };
    assert!(raise(&grass(wild), &field).is_empty());
}

/// The building type of every lot, grouped by block.
fn types_by_block(
    field: &WorldSettlements,
    built: &[Entity],
) -> std::collections::BTreeMap<(i32, i32), Vec<String>> {
    let homes = field.config().zone_of(ZoneRole::Residential);
    let mut blocks = std::collections::BTreeMap::new();
    for lot in field.lots_in(site_area(field)) {
        if Some(lot.zone) != homes {
            continue;
        }
        let entity = building_of(&lot, built).expect("every lot is raised");
        blocks
            .entry((lot.block.x, lot.block.y))
            .or_insert_with(Vec::new)
            .push(entity.type_().to_owned());
    }
    blocks
}

#[test]
fn a_uniform_zone_raises_one_building_type_across_each_block() {
    let catalog = catalog();
    let field = settlements_with(&catalog, true);
    let built = raise(&grass(site_area(&field)), &field);
    let blocks = types_by_block(&field, &built);
    assert!(!blocks.is_empty());
    for (block, types) in &blocks {
        assert!(
            types.iter().all(|kind| kind == &types[0]),
            "{block:?}: {types:?}"
        );
    }
}

#[test]
fn a_mixed_zone_varies_its_buildings_within_a_block() {
    let catalog = catalog();
    let field = settlements_with(&catalog, false);
    let built = raise(&grass(site_area(&field)), &field);
    let blocks = types_by_block(&field, &built);
    assert!(
        blocks
            .values()
            .any(|types| types.iter().any(|kind| kind != &types[0])),
        "{blocks:?}"
    );
}

#[test]
fn a_two_by_two_building_fills_its_plot() {
    let mut catalog = catalog();
    let mut manor = blueprint("manor", 2, EntityLengthAxis::X);
    manor.shape.width = 2;
    manor.shape.collision = vec![1.0; 4];
    manor.placement.surfaces = vec![TerrainMaterial::Grass; 4];
    catalog.entities.push(manor);
    let field = settlements_weighing(&catalog, true, r#""manor": 1000.0, "hut": 1.0"#);
    let area = site_area(&field);
    let mut placed = SpatialIndex::new();
    let built = raise_lots(
        &grass(area),
        &catalog,
        &mut placed,
        LotsContent {
            settlements: &field,
            seed: 3,
        },
    );
    let lots = field.lots_in(area);
    let manors: Vec<&Entity> = built.iter().filter(|e| e.type_() == "manor").collect();
    assert!(!manors.is_empty());
    for entity in manors {
        assert!(
            lots.iter()
                .any(|lot| lot.anchor.x == entity.x() && lot.anchor.y == entity.y()),
            "a manor stands on the corner of its plot"
        );
    }
}

/// The catalogue with a fence, a tree and a market stall to dress and fill plots with.
fn dressing_catalog() -> EntityCatalog {
    let mut catalog = catalog();
    for (id, height) in [("fence", 1), ("tall_tree", 2), ("market_stall", 1)] {
        let mut extra = blueprint(id, 1, EntityLengthAxis::X);
        extra.shape.height = height;
        catalog.entities.push(extra);
    }
    catalog
}

fn raise_in(catalog: &EntityCatalog, field: &WorldSettlements) -> Vec<Entity> {
    let mut placed = SpatialIndex::new();
    raise_lots(
        &grass(site_area(field)),
        catalog,
        &mut placed,
        LotsContent {
            settlements: field,
            seed: 3,
        },
    )
}

#[test]
fn the_columns_a_building_leaves_free_are_dressed_inside_its_plot() {
    let catalog = dressing_catalog();
    let field = settlements_dressed(&catalog, false, r#""hut": 1.0"#, r#""fence": 1.0"#);
    let built = raise_in(&catalog, &field);
    let fences: Vec<&Entity> = built.iter().filter(|e| e.type_() == "fence").collect();
    assert!(!fences.is_empty());
    let lots = field.lots_in(site_area(&field));
    for fence in fences {
        assert!(
            lots.iter().any(|lot| {
                (lot.anchor.x..lot.anchor.x + lot.span).contains(&fence.x())
                    && (lot.anchor.y..lot.anchor.y + lot.span).contains(&fence.y())
            }),
            "({}, {})",
            fence.x(),
            fence.y()
        );
    }
}

#[test]
fn nothing_taller_than_a_block_stands_on_the_front_column_of_a_plot() {
    let catalog = dressing_catalog();
    let field = settlements_dressed(
        &catalog,
        false,
        r#""hut": 1.0"#,
        r#""tall_tree": 1000.0, "fence": 0.001"#,
    );
    let built = raise_in(&catalog, &field);
    let lots = field.lots_in(site_area(&field));
    assert!(built.iter().any(|e| e.type_() == "tall_tree"));
    for lot in &lots {
        assert!(
            built
                .iter()
                .filter(|e| (e.x(), e.y()) == (lot.anchor.x, lot.anchor.y))
                .all(|e| e.height() <= 1),
            "{lot:?}"
        );
    }
}

#[test]
fn a_block_raises_at_most_two_shops_however_many_its_zone_offers() {
    let catalog = dressing_catalog();
    let field = settlements_dressed(&catalog, true, r#""market_stall": 1000.0, "hut": 1.0"#, "");
    let built = raise_in(&catalog, &field);
    let homes = field.config().zone_of(ZoneRole::Residential);
    let mut shops = std::collections::BTreeMap::new();
    for lot in field.lots_in(site_area(&field)) {
        if Some(lot.zone) != homes {
            continue;
        }
        let entity = building_of(&lot, &built).expect("every lot is raised");
        *shops.entry((lot.block.x, lot.block.y)).or_insert(0) +=
            usize::from(entity.type_() == "market_stall");
    }
    assert!(!shops.is_empty());
    assert!(
        shops.values().all(|&count| count <= MAX_SHOPS_PER_BLOCK),
        "{shops:?}"
    );
    assert!(
        shops.values().any(|&count| count == MAX_SHOPS_PER_BLOCK),
        "{shops:?}"
    );
}

#[test]
fn the_shop_cap_holds_whichever_chunk_asks() {
    let catalog = dressing_catalog();
    let field = settlements_dressed(&catalog, true, r#""market_stall": 1000.0, "hut": 1.0"#, "");
    let whole = raise_in(&catalog, &field);
    let area = site_area(&field);
    let half = WorldRect {
        max_x: (area.min_x + area.max_x) / 2,
        ..area
    };
    let mut placed = SpatialIndex::new();
    let part = raise_lots(
        &grass(half),
        &catalog,
        &mut placed,
        LotsContent {
            settlements: &field,
            seed: 3,
        },
    );
    for entity in &part {
        assert!(whole.contains(entity), "{}", entity.type_());
    }
}
