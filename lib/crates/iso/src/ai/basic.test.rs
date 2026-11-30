//! Tests for the `basic` logic: where each animal is born and what tells it from the others.

use super::*;
use crate::grid::WorldCoord;
use crate::npc::wander::tests::ground_from;

const HOME: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

fn rows(ch: &str) -> Vec<String> {
    (0..CHUNK_SIZE)
        .map(|_| ch.repeat(CHUNK_SIZE as usize))
        .collect()
}

fn nowhere(_: i32, _: i32) -> bool {
    false
}

fn everywhere(_: i32, _: i32) -> bool {
    true
}

#[test]
fn crabs_are_born_on_the_sand_and_never_on_grass() {
    let sand = rows(".");
    let sand: Vec<&str> = sand.iter().map(String::as_str).collect();
    let born = spawn(1, HOME, &ground_from(&sand), NpcKind::Crab, &nowhere);
    assert!(!born.is_empty() && born.len() <= crab::PER_CHUNK);
    for npc in &born {
        assert_ne!(npc.id & crab::ID_BIT, 0);
        assert_eq!(npc.cell, npc.home);
    }
    let grass = rows("0");
    let grass: Vec<&str> = grass.iter().map(String::as_str).collect();
    assert!(spawn(1, HOME, &ground_from(&grass), NpcKind::Crab, &nowhere).is_empty());
}

#[test]
fn the_same_seed_gives_the_same_births_and_another_seed_other_ones() {
    let sand = rows(".");
    let sand: Vec<&str> = sand.iter().map(String::as_str).collect();
    let ground = ground_from(&sand);
    let homes = |seed| -> Vec<WorldCoord> {
        spawn(seed, HOME, &ground, NpcKind::Crab, &nowhere)
            .iter()
            .map(|npc| npc.home)
            .collect()
    };
    assert_eq!(homes(7), homes(7));
    assert!((1..20).any(|seed| homes(seed) != homes(7)));
}

#[test]
fn villagers_are_born_only_inside_a_settlement() {
    let grass = rows("0");
    let grass: Vec<&str> = grass.iter().map(String::as_str).collect();
    let ground = ground_from(&grass);
    assert!(spawn(3, HOME, &ground, NpcKind::Chicken, &nowhere).is_empty());
    let born = spawn(3, HOME, &ground, NpcKind::Chicken, &everywhere);
    assert!(!born.is_empty() && born.len() <= chicken::PER_CHUNK);
    assert!(born.iter().all(|npc| npc.id & chicken::CHICKEN_ID_BIT != 0));
}

#[test]
fn a_hen_and_a_chicken_differ_only_in_their_stream_and_id_bit() {
    assert_ne!(chicken::CHICKEN.spawn_label, chicken::HEN.spawn_label);
    assert_ne!(chicken::CHICKEN.id_bit, chicken::HEN.id_bit);
    assert_eq!(chicken::CHICKEN.gait, chicken::HEN.gait);
    assert_eq!(chicken::CHICKEN.body, chicken::HEN.body);
}

#[test]
fn nobody_is_born_on_water() {
    let water = rows("~");
    let water: Vec<&str> = water.iter().map(String::as_str).collect();
    let ground = ground_from(&water);
    for kind in [
        NpcKind::Crab,
        NpcKind::Rabbit,
        NpcKind::Chicken,
        NpcKind::Hen,
    ] {
        assert!(
            spawn(5, HOME, &ground, kind, &everywhere).is_empty(),
            "{kind:?}"
        );
    }
}
