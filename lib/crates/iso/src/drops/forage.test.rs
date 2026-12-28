//! Tests for the items that lie loose on the ground.

use super::*;
use crate::combat::catalog::tests::world_items;

/// The pieces the game ships with.
fn looks() -> PartsCatalog {
    crate::debris::parse_parts(include_str!("../../../../content/json/entity-parts.json")).unwrap()
}

/// Walks `columns` along x over `surface`, a step at a time.
fn walked(columns: i32, surface: Option<TerrainMaterial>) -> Drops {
    let (items, looks) = (world_items(), looks());
    let mut drops = Drops::default();
    let mut forage = Forage::new(7);
    for step in 0..=columns * 4 {
        let at = GridPoint {
            x: f64::from(step) / 4.0,
            y: 0.0,
        };
        forage.step(at, &mut drops, (&items, &looks), &|_, _| {
            surface.map(|surface| Spot {
                surface,
                elevation: 1.0,
            })
        });
    }
    drops
}

#[test]
fn the_world_opens_with_things_to_pick_up() {
    let drops = walked(0, Some(TerrainMaterial::Grass));
    let count = drops.loose().count();
    assert!(count > LOOSE_MAX / 2 && count <= LOOSE_MAX, "{count}");
    let items = world_items();
    for one in drops.loose() {
        let loose = items.item(&one.item).and_then(|item| item.loose.as_ref());
        assert!(loose.is_some_and(|loose| loose.surfaces.contains(&TerrainMaterial::Grass)));
        assert!(one.at.x.hypot(one.at.y) >= LOOSE_OPENING - 1.0 && one.elevation == 1.0);
    }
}

#[test]
fn walking_brings_new_ones_and_forgets_those_left_behind() {
    let drops = walked(60, Some(TerrainMaterial::Sand));
    let count = drops.loose().count();
    assert!(count > 3 && count <= LOOSE_MAX, "{count}");
    assert!(
        drops
            .loose()
            .all(|one| (one.at.x - 60.0).hypot(one.at.y) <= LOOSE_LOST + LOOSE_EVERY)
    );
}

#[test]
fn nothing_lies_where_there_is_no_room() {
    assert_eq!(walked(20, None).loose().count(), 0);
}
