//! Tests for the catalog of animals: which entity is which and what each one brings.

use super::*;

const ALL: [NpcKind; 5] = [
    NpcKind::Crab,
    NpcKind::Rabbit,
    NpcKind::Chicken,
    NpcKind::Hen,
    NpcKind::Deer,
];

#[test]
fn an_entity_id_names_its_animal() {
    assert_eq!(NpcKind::of_entity("crab"), Some(NpcKind::Crab));
    assert_eq!(NpcKind::of_entity("rabbit"), Some(NpcKind::Rabbit));
    assert_eq!(NpcKind::of_entity("chicken"), Some(NpcKind::Chicken));
    assert_eq!(NpcKind::of_entity("hen"), Some(NpcKind::Hen));
    assert_eq!(NpcKind::of_entity("deer"), Some(NpcKind::Deer));
    assert_eq!(NpcKind::of_entity("rock"), None);
    assert_eq!(NpcKind::of_entity(""), None);
}

#[test]
fn every_animal_runs_the_basic_logic() {
    for kind in ALL {
        assert_eq!(kind.logic(), NpcLogic::Basic);
    }
    assert_eq!(NpcLogic::default(), NpcLogic::Basic);
}

#[test]
fn the_logic_is_read_from_its_snake_case_name() {
    let logic: NpcLogic = serde_json::from_str("\"basic\"").unwrap();
    assert_eq!(logic, NpcLogic::Basic);
    assert!(serde_json::from_str::<NpcLogic>("\"Basic\"").is_err());
}

#[test]
fn each_animal_has_a_real_gait_body_and_look() {
    for kind in ALL {
        let gait = kind.gait();
        assert!(gait.step > 0.0 && gait.leash > 0, "{kind:?}");
        assert!(gait.rest_ticks.0 > 0 && gait.rest_ticks.0 <= gait.rest_ticks.1);
        assert!(gait.stroll_cells.0 > 0 && gait.stroll_cells.0 <= gait.stroll_cells.1);
        let (side, height) = kind.body_size();
        assert!(side > 0.0 && height > 0.0);
        let look = kind.look_rule();
        assert!(!look.tints.is_empty());
        assert!(look.scale.0 > 0.0 && look.scale.0 <= look.scale.1);
    }
}

#[test]
fn the_look_and_the_gait_come_from_the_animal() {
    for kind in ALL {
        let animal = kind.animal();
        assert_eq!(kind.gait(), animal.gait);
        assert_eq!(kind.body_size(), animal.body);
        assert_eq!(kind.look_rule().scale, animal.scale_range);
    }
}

#[test]
fn no_two_animals_share_an_id_bit() {
    for (n, one) in ALL.iter().enumerate() {
        for other in &ALL[n + 1..] {
            assert_ne!(one.animal().id_bit, other.animal().id_bit);
        }
    }
}

#[test]
fn only_the_rabbit_hops_and_only_the_villagers_flee() {
    assert!(NpcKind::Rabbit.gait().hop.is_some());
    assert!(NpcKind::Crab.gait().hop.is_none());
    assert!(NpcKind::Chicken.gait().flee.is_some());
    assert!(NpcKind::Hen.gait().flee.is_some());
    assert!(NpcKind::Crab.gait().flee.is_none());
    assert!(NpcKind::Deer.gait().flee.is_some());
    assert!(NpcKind::Crab.gait().sideways);
    assert!(NpcKind::Chicken.animal().village && !NpcKind::Crab.animal().village);
}

#[test]
fn only_the_deer_minds_a_player_who_walks_and_lives_in_the_woods() {
    let walking = |kind: NpcKind| kind.gait().flee.map_or(0, |flee| flee.walking_radius);
    assert!(walking(NpcKind::Deer) > 0);
    assert_eq!(walking(NpcKind::Chicken), 0);
    assert_eq!(walking(NpcKind::Hen), 0);
    let deer = NpcKind::Deer.gait().flee.expect("a deer flees");
    let chicken = NpcKind::Chicken.gait().flee.expect("a chicken flees");
    assert!(deer.radius > chicken.radius && deer.step > chicken.step);
    assert!(NpcKind::Deer.animal().woods > 0 && NpcKind::Rabbit.animal().woods == 0);
}
