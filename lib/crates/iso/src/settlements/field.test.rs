use super::*;
use crate::entities::EntityCatalog;
use crate::entities::blueprint::*;
use crate::settlements::{Settlement, ZoneRole, parse_settlements};

fn entities() -> EntityCatalog {
    let blueprint = |id: &str| EntityBlueprint {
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
            height: 1,
            length: 1,
            width: 1,
            axis: EntityLengthAxis::X,
            collision: vec![1.0],
        },
        placement: EntityPlacement {
            surfaces: vec![TerrainMaterial::Grass],
            additional_surfaces: vec![],
            road_access: false,
            excluded_surfaces: vec![],
            by_hand: false,
        },
    };
    EntityCatalog {
        schema_version: crate::entities::validation::CATALOG_SCHEMA_VERSION,
        entities: ["hut", "mead_hall", "tree"]
            .into_iter()
            .map(blueprint)
            .collect(),
    }
}

fn wfc() -> crate::entities::wfc::WfcCatalog {
    crate::entities::wfc::parse_wfc(
        r#"{
            "schemaVersion": 2,
            "emptyWeight": 100.0,
            "weights": { "hut": 1.0, "mead_hall": 1.0, "tree": 1.0 }
        }"#,
        &entities(),
        None,
    )
    .expect("fixture wfc validates")
}

/// A field with a settlement on every site, whose parks grow as thickly as `greens` says.
fn field_with(greens: &str) -> WorldSettlements {
    let json = format!(
        r#"{{
          "schemaVersion": 2,
          "spacing": 60,
          "chance": 1.0,
          "layout": {{ "blocks": {{ "min": 3, "max": 3 }}, "block": 5, "street": 1, "edge": 2,
                       "exit": 4, "trim": 0.0, "frontPark": 0.0, "lots": {{ "min": 1, "max": 2 }} }},
          "wilderness": {{ "default": 1.0, "greens": 0.0, "weights": {{ "mead_hall": 0.0 }} }},
          "greens": {{ "spacing": 6.0, "tight": 2.0, "near": 3.0, "far": 9.0, "front": 2,
                       "patio": {{ "chance": 0.8, "min": 2, "max": 4, "reach": 2, "groveChance": 0.3 }} }},
          "zones": [
            {{ "id": "center", "role": "center", "greens": 0.0,
               "weights": {{ "tree": 1.0 }}, "lots": {{ "mead_hall": 1.0 }} }},
            {{ "id": "homes", "role": "residential", "share": 1.0, "greens": 0.5,
               "lots": {{ "hut": 1.0 }} }},
            {{ "id": "park", "role": "park", "share": 1.0, "greens": {greens},
               "weights": {{ "tree": 2.0 }} }},
            {{ "id": "edge", "role": "edge", "greens": 0.5 }},
            {{ "id": "street", "role": "street" }}
          ]
        }}"#
    );
    let catalog = parse_settlements(&json, &entities(), &wfc()).expect("the fixture validates");
    WorldSettlements::new(99, &catalog)
}

fn field() -> WorldSettlements {
    field_with("1.0")
}

/// The settlement of the site at the origin.
fn some_settlement(world: &WorldSettlements) -> std::sync::Arc<Settlement> {
    world
        .settlement_of_site(0, 0)
        .expect("every site hosts a settlement in the fixture")
}

fn zone(world: &WorldSettlements, role: ZoneRole) -> usize {
    world
        .config()
        .zone_of(role)
        .expect("the fixture has them all")
}

#[test]
fn outside_every_settlement_the_wilderness_profile_rules() {
    let world = field();
    let bounds = some_settlement(&world).bounds();
    let (x, y) = (
        bounds.min_x - world.config().layout.margin() - 1,
        bounds.min_y,
    );
    assert_eq!(world.zone_at(x, y), None);
    assert_eq!(world.zone_id_at(x, y), None);
    assert_eq!(world.profile_at(x, y), &world.catalog().wilderness);
}

#[test]
fn a_zone_is_known_by_the_id_the_content_gives_it() {
    let world = field();
    let settlement = some_settlement(&world);
    let middle = settlement.block_rect(1, 1);
    assert_eq!(world.zone_id_at(middle.min_x, middle.min_y), Some("center"));
    assert_eq!(
        world.zone_id_at(middle.min_x - 1, middle.min_y),
        Some("street")
    );
}

#[test]
fn a_zone_resolved_once_answers_the_same_profile_as_the_column() {
    let world = field();
    let settlement = some_settlement(&world);
    let grid = settlement.bounds();
    for x in grid.min_x - 5..grid.max_x + 5 {
        let zone = world.zone_at(x, grid.min_y + 3);
        assert_eq!(
            world.profile_of(zone).greens,
            world.profile_at(x, grid.min_y + 3).greens
        );
    }
}

#[test]
fn a_zone_that_grows_no_greenery_asks_for_no_spacing() {
    let world = field();
    let centre = Some(zone(&world, ZoneRole::Center));
    assert_eq!(world.greens_of(centre), 0.0);
    assert_eq!(world.greens_spacing(centre, 0.0), None);
    assert_eq!(world.greens_spacing(None, 0.0), None);
    let street = Some(zone(&world, ZoneRole::Street));
    assert_eq!(world.greens_spacing(street, 0.0), None);
}

#[test]
fn the_greenery_hugs_a_wall_and_opens_up_in_the_clearing() {
    let world = field();
    let park = Some(zone(&world, ZoneRole::Park));
    let beside = world.greens_spacing(park, 0.0).expect("greens");
    let middling = world.greens_spacing(park, 6.0).expect("greens");
    let open = world.greens_spacing(park, 20.0).expect("greens");
    assert_eq!(beside, 2.0);
    assert_eq!(open, 6.0);
    assert!(
        beside < middling && middling < open,
        "{beside} {middling} {open}"
    );
}

#[test]
fn a_denser_zone_tightens_the_spacing() {
    let world = field_with("2.0");
    let park = Some(zone(&world, ZoneRole::Park));
    assert_eq!(world.greens_spacing(park, 20.0), Some(3.0));
}

#[test]
fn settlements_are_only_built_on_grass_and_earth() {
    let ground = crate::terrain::terrain_generator(crate::terrain::TerrainConfig::default())
        .expect("the default terrain is valid");
    let world = field().on_ground(ground.clone());
    let sites = || (-4..4).flat_map(|x| (-4..4).map(move |y| (x, y)));
    let mut kept = 0;
    for (x, y) in sites() {
        let Some(settlement) = world.settlement_of_site(x, y) else {
            continue;
        };
        kept += 1;
        let surface = ground.column_at(settlement.center).surface;
        assert!(
            matches!(surface, TerrainMaterial::Grass | TerrainMaterial::Ground),
            "{surface:?} under the middle of a settlement"
        );
    }
    assert!(kept > 0 && kept < sites().count(), "{kept}");
}
