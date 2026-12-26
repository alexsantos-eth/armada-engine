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
        NpcKind::Deer,
        NpcKind::Bird,
    ] {
        assert!(
            spawn(5, HOME, &ground, kind, &everywhere).is_empty(),
            "{kind:?}"
        );
    }
}

fn grove(trees: &[(usize, usize)]) -> Vec<String> {
    let mut rows: Vec<Vec<char>> = (0..CHUNK_SIZE)
        .map(|_| vec!['0'; CHUNK_SIZE as usize])
        .collect();
    for &(x, y) in trees {
        rows[y][x] = 'T';
    }
    rows.into_iter()
        .map(|row| row.into_iter().collect())
        .collect()
}

#[test]
fn a_deer_is_born_among_trees_and_not_in_an_open_meadow() {
    let meadow = rows("0");
    let meadow: Vec<&str> = meadow.iter().map(String::as_str).collect();
    let open = ground_from(&meadow);
    assert!((0..16).all(|seed| spawn(seed, HOME, &open, NpcKind::Deer, &nowhere).is_empty()));

    // A tree on every other cell: every home has cover within reach.
    let trees: Vec<(usize, usize)> = (0..CHUNK_SIZE as usize)
        .flat_map(|y| (0..CHUNK_SIZE as usize).map(move |x| (x, y)))
        .filter(|(x, y)| (x + y) % 2 == 0)
        .collect();
    let wood = grove(&trees);
    let wood: Vec<&str> = wood.iter().map(String::as_str).collect();
    let forest = ground_from(&wood);
    let born: Vec<Npc> = (0..32)
        .flat_map(|seed| spawn(seed, HOME, &forest, NpcKind::Deer, &nowhere))
        .collect();
    assert!(!born.is_empty());
    for npc in &born {
        assert_ne!(npc.id & deer::ID_BIT, 0);
    }
    assert!(
        (0..32).all(
            |seed| spawn(seed, HOME, &forest, NpcKind::Deer, &nowhere).len() <= deer::PER_CHUNK
        )
    );
}

#[test]
fn a_lone_tree_is_not_a_wood() {
    let lone = grove(&[(8, 8)]);
    let lone: Vec<&str> = lone.iter().map(String::as_str).collect();
    let ground = ground_from(&lone);
    assert!((0..32).all(|seed| spawn(seed, HOME, &ground, NpcKind::Deer, &nowhere).is_empty()));
}

#[test]
fn an_animal_is_built_at_run_time_the_way_it_is_at_compile_time() {
    let built = chicken::animal("npc-chicken-spawn", chicken::CHICKEN_ID_BIT);
    assert_eq!(built.spawn_label, chicken::CHICKEN.spawn_label);
    assert_eq!(built.id_bit, chicken::CHICKEN.id_bit);
    assert_eq!(built.per_chunk, chicken::PER_CHUNK);
    assert!(built.village);
}
