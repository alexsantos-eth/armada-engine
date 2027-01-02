use super::*;
use crate::ai::basic::crab::{ID_BIT, PER_CHUNK};
use crate::ai::basic::tests::ground_from;
use crate::grid::{CHUNK_SIZE, WorldCoord};
use crate::terrain::TerrainMaterial;

const HOME: ChunkCoord = ChunkCoord { cx: 0, cy: 0 };

fn flat() -> impl PlayerGround<TerrainMaterial> {
    let row = "0".repeat(CHUNK_SIZE as usize);
    let rows: Vec<&str> = (0..CHUNK_SIZE).map(|_| row.as_str()).collect();
    ground_from(&rows)
}

fn beach() -> impl PlayerGround<TerrainMaterial> {
    let row = ".".repeat(CHUNK_SIZE as usize);
    let rows: Vec<&str> = (0..CHUNK_SIZE).map(|_| row.as_str()).collect();
    ground_from(&rows)
}

fn to_chunk(cell: WorldCoord) -> ChunkCoord {
    crate::grid::to_chunk_coord(cell)
}

/// A catalog of a rock and a crab, the crab declaring `npc` when given one.
fn catalog(npc: Option<&str>) -> EntityCatalog {
    let entity = |id: &str, npc: Option<&str>| {
        let npc = npc.map_or(String::new(), |logic| format!(r#""npc": "{logic}","#));
        format!(
            r#"{{"id": "{id}", {npc} "asset": {{"sprite": "/a.png"}},
            "shape": {{"height": 1, "length": 1, "collision": [0]}},
            "placement": {{"surfaces": ["sand"]}}}}"#
        )
    };
    let json = format!(
        r#"{{"schemaVersion": 1, "entities": [{}, {}]}}"#,
        entity("rock", None),
        entity("crab", npc)
    );
    serde_json::from_str(&json).expect("a valid catalog")
}

#[test]
fn an_entity_with_the_basic_logic_is_born_on_the_sand_only() {
    let catalog = catalog(Some("basic"));
    let born = spawn_npcs(1, HOME, &beach(), &catalog);
    assert!(!born.is_empty() && born.len() <= PER_CHUNK);
    for npc in &born {
        assert_eq!(npc.species, NpcKind::Crab);
        assert_ne!(npc.id & ID_BIT, 0);
        assert_eq!(npc.cell, npc.home);
        assert_eq!(to_chunk(npc.home), HOME);
    }
    assert!(spawn_npcs(1, HOME, &flat(), &catalog).is_empty());
}

#[test]
fn without_the_npc_key_nobody_is_born() {
    assert!(spawn_npcs(1, HOME, &beach(), &catalog(None)).is_empty());
}

#[test]
fn a_logic_declared_twice_is_born_once() {
    let mut twice = catalog(Some("basic"));
    twice.entities[0].npc = Some(NpcLogic::Basic);
    assert_eq!(logics_in(&twice), vec![NpcLogic::Basic]);
    assert_eq!(
        spawn_npcs(1, HOME, &beach(), &twice).len(),
        spawn_npcs(1, HOME, &beach(), &catalog(Some("basic"))).len()
    );
}

#[test]
fn nobody_is_born_on_water_or_without_ground() {
    let row = "~".repeat(CHUNK_SIZE as usize);
    let rows: Vec<&str> = (0..CHUNK_SIZE).map(|_| row.as_str()).collect();
    let catalog = catalog(Some("basic"));
    assert!(spawn_npcs(1, HOME, &ground_from(&rows), &catalog).is_empty());
    assert!(spawn_npcs(1, HOME, &ground_from(&[]), &catalog).is_empty());
}

#[test]
fn the_same_seed_and_chunk_give_the_same_characters() {
    let catalog = catalog(Some("basic"));
    let ids = |seed, chunk| -> Vec<u64> {
        spawn_npcs(seed, chunk, &beach(), &catalog)
            .iter()
            .map(|npc| npc.id)
            .collect()
    };
    assert_eq!(ids(9, HOME), ids(9, HOME));
    assert_ne!(ids(9, HOME), ids(10, HOME));
}

/// A catalog of a crab and a rabbit, each declaring the `basic` logic.
fn meadow_catalog(rabbit_id: &str) -> EntityCatalog {
    let entity = |id: &str, surface: &str| {
        format!(
            r#"{{"id": "{id}", "npc": "basic", "asset": {{"sprite": "/a.png"}},
            "shape": {{"height": 1, "length": 1, "collision": [0]}},
            "placement": {{"surfaces": ["{surface}"]}}}}"#
        )
    };
    let json = format!(
        r#"{{"schemaVersion": 1, "entities": [{}, {}]}}"#,
        entity("crab", "sand"),
        entity(rabbit_id, "grass")
    );
    serde_json::from_str(&json).expect("a valid catalog")
}

#[test]
fn every_animal_of_a_logic_is_born_on_its_own_ground() {
    use crate::ai::basic::rabbit;
    let catalog = meadow_catalog("rabbit");
    assert_eq!(kinds_in(&catalog), vec![NpcKind::Crab, NpcKind::Rabbit]);
    assert_eq!(logics_in(&catalog), vec![NpcLogic::Basic]);
    let born: Vec<Npc> = (0..8)
        .flat_map(|seed| spawn_npcs(seed, HOME, &flat(), &catalog))
        .collect();
    assert!(!born.is_empty());
    for npc in &born {
        assert_eq!(npc.species, NpcKind::Rabbit);
        assert_ne!(npc.id & rabbit::ID_BIT, 0);
        assert_eq!(npc.id & ID_BIT, 0);
    }
    for seed in 0..8 {
        assert!(spawn_npcs(seed, HOME, &flat(), &catalog).len() <= rabbit::PER_CHUNK);
        assert!(
            spawn_npcs(seed, HOME, &beach(), &catalog)
                .iter()
                .all(|npc| npc.species == NpcKind::Crab)
        );
    }
}

#[test]
fn an_npc_entity_the_game_does_not_know_gives_nobody() {
    let catalog = meadow_catalog("griffin");
    assert_eq!(kinds_in(&catalog), vec![NpcKind::Crab]);
    assert!((0..8).all(|seed| spawn_npcs(seed, HOME, &flat(), &catalog).is_empty()));
}

/// A catalog of the village chicken and hen, each declaring the `basic` logic.
fn farm_catalog() -> EntityCatalog {
    let entity = |id: &str| {
        format!(
            r#"{{"id": "{id}", "npc": "basic", "asset": {{"sprite": "/a.png"}},
            "shape": {{"height": 1, "length": 1, "collision": [0]}},
            "placement": {{"surfaces": ["grass"]}}}}"#
        )
    };
    let json = format!(
        r#"{{"schemaVersion": 1, "entities": [{}, {}]}}"#,
        entity("chicken"),
        entity("hen")
    );
    serde_json::from_str(&json).expect("a valid catalog")
}

#[test]
fn chickens_are_born_inside_a_village_only() {
    use crate::ai::basic::chicken;
    let catalog = farm_catalog();
    assert_eq!(kinds_in(&catalog), vec![NpcKind::Chicken, NpcKind::Hen]);
    // Open country: no chicken, however green the grass.
    assert!((0..8).all(|seed| spawn_npcs(seed, HOME, &flat(), &catalog).is_empty()));
    let town = |_: i32, _: i32| true;
    let born: Vec<Npc> = (0..8)
        .flat_map(|seed| spawn_npcs_in(seed, HOME, &flat(), &catalog, &town))
        .collect();
    assert!(!born.is_empty());
    assert!(born.iter().any(|npc| npc.species == NpcKind::Chicken));
    assert!(born.iter().any(|npc| npc.species == NpcKind::Hen));
    for npc in &born {
        let bit = if npc.species == NpcKind::Chicken {
            chicken::CHICKEN_ID_BIT
        } else {
            chicken::HEN_ID_BIT
        };
        assert_ne!(npc.id & bit, 0);
        assert!(npc.wander.flee.is_some());
    }
    for seed in 0..8 {
        let of = |kind| {
            spawn_npcs_in(seed, HOME, &flat(), &catalog, &town)
                .iter()
                .filter(|npc| npc.species == kind)
                .count()
        };
        assert!(of(NpcKind::Chicken) <= chicken::PER_CHUNK);
        assert!(of(NpcKind::Hen) <= chicken::PER_CHUNK);
    }
}

#[test]
fn a_chicken_is_born_where_the_village_is_and_not_beyond_its_edge() {
    let catalog = farm_catalog();
    let edge = |x: i32, _: i32| x < CHUNK_SIZE / 2;
    let born: Vec<Npc> = (0..16)
        .flat_map(|seed| spawn_npcs_in(seed, HOME, &flat(), &catalog, &edge))
        .collect();
    assert!(!born.is_empty());
    assert!(born.iter().all(|npc| npc.home.x < CHUNK_SIZE / 2));
}

#[test]
fn a_rabbit_wears_its_own_coats() {
    use crate::ai::basic::rabbit;
    for id in 0..500 {
        let look = Npc::new(NpcKind::Rabbit, id, WorldCoord { x: 0, y: 0 }, 0).look();
        assert!(rabbit::TINTS.contains(&look.tint));
        assert!(look.scale >= rabbit::SCALE_RANGE.0 && look.scale <= rabbit::SCALE_RANGE.1);
    }
}

#[test]
fn a_crab_scuttles_on_its_leash_and_makes_way_for_the_player() {
    let ground = beach();
    let home = WorldCoord { x: 8, y: 8 };
    let mut npcs = Npcs::default();
    npcs.sync(&[HOME], |_| vec![Npc::new(NpcKind::Crab, 3, home, 0)]);
    let leash = crate::ai::basic::crab::LEASH;
    for _ in 0..2_000 {
        npcs.step(&ground, |_| false, 1);
        let crab = npcs.iter().next().expect("the crab");
        assert!((crab.cell.x - 8).abs() <= leash && (crab.cell.y - 8).abs() <= leash);
    }
    let at = npcs.iter().next().expect("the crab").position();
    npcs.set_presser(Some(npc_presser(at, 0.0)));
    npcs.step(&ground, |_| false, 1);
    assert!(
        npcs.iter()
            .all(|crab| crab.shove.map(|presser| presser.at) == Some(at))
    );
}
