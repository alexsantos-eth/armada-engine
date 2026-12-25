//! Tests for an entity going up out of its debris.

use super::*;
use iso::debris::Part;

fn tree() -> EntityParts {
    let part = |at: [f64; 3], sprite: &str| Part {
        piece: "leaf_block".into(),
        at,
        sprite: sprite.into(),
        shift: [0.0, 0.0],
        collect: true,
    };
    EntityParts {
        tiles: [1, 1, 2],
        parts: vec![
            part([0.0, 0.0, 0.0], "debris/p_a"),
            part([56.0, 0.0, 170.0], "debris/p_b"),
        ],
    }
}

fn assembly() -> Assembly {
    let catalog: iso::entities::EntityCatalog =
        serde_json::from_str(include_str!("../../data/entities.json")).unwrap();
    let blueprint = catalog.entities.iter().find(|b| b.id == "tree_2").unwrap();
    let entity = Entity::new(4, 7, blueprint, 2);
    Assembly::new(entity, &tree(), [4.5, 7.5], 2.0, 9)
}

#[test]
fn the_trunk_flies_first_and_the_crown_follows() {
    let mut build = assembly();
    assert_eq!(build.placed().len(), 1);
    build.age(build.length);
    assert_eq!(build.placed().len(), 2);
}

#[test]
fn the_pieces_end_where_the_entity_stood() {
    let mut build = assembly();
    build.age(build.length + 1.0);
    assert!(build.done());
    let placed = build.placed();
    assert_eq!(placed[0].at[2], 2.0);
    assert_eq!(placed[1].at[2], 2.0 + 2.0);
    assert!(
        placed
            .iter()
            .all(|piece| piece.alpha == 1.0 && piece.scale == 1.0)
    );
}

#[test]
fn it_is_not_done_before_its_last_piece_lands() {
    let mut build = assembly();
    build.age(build.length - 1.0);
    assert!(!build.done());
    assert_eq!(build.into_entity().type_(), "tree_2");
}
