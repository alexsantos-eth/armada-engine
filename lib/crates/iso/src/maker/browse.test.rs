use super::*;
use crate::entities::{EntityAsset, EntityBlueprint, EntityCatalog, EntityPlacement, EntityShape};

fn blueprint(id: &str, folder: &str) -> EntityBlueprint {
    EntityBlueprint {
        npc: None,
        id: id.to_owned(),
        asset: EntityAsset {
            sprite: format!("/assets/{folder}/{id}.png"),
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
            axis: Default::default(),
            collision: vec![0.5],
        },
        placement: EntityPlacement {
            surfaces: vec![],
            additional_surfaces: vec![],
            road_access: false,
            excluded_surfaces: vec![],
            by_hand: false,
        },
    }
}

fn catalog() -> EntityCatalog {
    EntityCatalog {
        schema_version: 1,
        entities: vec![
            blueprint("hut_moss", "house"),
            blueprint("mead_hall_x", "building"),
            blueprint("mead_hall_y", "building"),
            blueprint("tree_2", "tree"),
            blueprint("palm", "beach"),
            blueprint("rabbit", "rabbit"),
            blueprint("mystery", "nowhere"),
        ],
    }
}

#[test]
fn a_blueprint_belongs_to_the_category_of_its_art_folder() {
    let catalog = catalog();
    let keys: Vec<&str> = catalog
        .entities
        .iter()
        .map(|blueprint| ENTITY_CATEGORIES[category_of(blueprint)].key)
        .collect();
    assert_eq!(
        keys,
        [
            "houses", "houses", "houses", "trees", "beach", "animated", "animated"
        ]
    );
}

#[test]
fn an_empty_search_lists_everything_but_the_second_axis_of_a_pair() {
    assert_eq!(
        browse_entities(&catalog(), "", None),
        vec![0, 1, 3, 4, 5, 6]
    );
}

#[test]
fn a_search_matches_every_word_in_the_id_ignoring_case_and_underscores() {
    let catalog = catalog();
    assert_eq!(browse_entities(&catalog, "MEAD hall", None), vec![1]);
    assert_eq!(browse_entities(&catalog, "hut_moss", None), vec![0]);
    assert_eq!(
        browse_entities(&catalog, "hut tree", None),
        Vec::<usize>::new()
    );
}

#[test]
fn a_search_also_matches_the_label_of_the_category() {
    assert_eq!(browse_entities(&catalog(), "houses", None), vec![0, 1]);
    assert_eq!(browse_entities(&catalog(), "houses hut", None), vec![0]);
}

#[test]
fn a_category_narrows_the_list() {
    let catalog = catalog();
    assert_eq!(browse_entities(&catalog, "", Some(3)), Vec::<usize>::new());
    assert_eq!(browse_entities(&catalog, "", Some(1)), vec![3]);
    assert_eq!(
        browse_entities(&catalog, "palm", Some(1)),
        Vec::<usize>::new()
    );
}

#[test]
fn the_second_axis_of_a_pair_is_listed_as_the_first() {
    let catalog = catalog();
    assert_eq!(listed_index(&catalog, 2), 1);
    assert_eq!(listed_index(&catalog, 1), 1);
    assert_eq!(listed_index(&catalog, 0), 0);
    assert_eq!(listed_index(&catalog, 99), 99);
}

#[test]
fn an_id_is_written_to_be_read() {
    assert_eq!(display_name("hut_moss"), "Hut moss");
    assert_eq!(display_name("x"), "X");
    assert_eq!(display_name(""), "");
}
