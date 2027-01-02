use crate::ai::{NpcKind, NpcLogic, basic};
use crate::entities::EntityCatalog;
use crate::grid::ChunkCoord;
use crate::player::PlayerGround;
use crate::projection::GridPoint;
use crate::terrain::TerrainMaterial;
use iso_engine_core::creatures::{Creature, Crowd, Presser};

/// One character of the game: a creature of the engine.
pub type Npc = Creature<NpcKind>;

/// The characters of the chunks that are live.
pub type Npcs = Crowd<NpcKind>;

/// Half the side of the body that throws the characters out, as tight as the player's own body.
const PRESSER_RADIUS: f64 = 0.13;

/// The body the characters are thrown out of: the player at `at`, with its feet at the level `feet`.
pub fn npc_presser(at: GridPoint, feet: f64) -> Presser {
    Presser {
        at,
        feet,
        radius: PRESSER_RADIUS,
    }
}

/// The NPC logics `catalog` uses, once each, in the order they first appear.
pub fn logics_in(catalog: &EntityCatalog) -> Vec<NpcLogic> {
    let mut found: Vec<NpcLogic> = Vec::new();
    for logic in catalog
        .entities
        .iter()
        .filter_map(|blueprint| blueprint.npc)
    {
        if !found.contains(&logic) {
            found.push(logic);
        }
    }
    found
}

/// The animals `catalog` declares: every entity with an `npc` logic whose id names one the game knows.
pub fn kinds_in(catalog: &EntityCatalog) -> Vec<NpcKind> {
    let mut found: Vec<NpcKind> = Vec::new();
    for kind in catalog
        .entities
        .iter()
        .filter(|blueprint| blueprint.npc.is_some())
        .filter_map(|blueprint| NpcKind::of_entity(&blueprint.id))
    {
        if !found.contains(&kind) {
            found.push(kind);
        }
    }
    found
}

/// The characters born in `chunk` of the world of `seed`: for each animal `catalog` declares.
pub fn spawn_npcs<G: PlayerGround<TerrainMaterial>>(
    seed: u64,
    chunk: ChunkCoord,
    ground: &G,
    catalog: &EntityCatalog,
) -> Vec<Npc> {
    spawn_npcs_in(seed, chunk, ground, catalog, &|_, _| false)
}

/// [`spawn_npcs`] for a world with settlements: `in_village` says whether a column is inside one.
pub fn spawn_npcs_in<G: PlayerGround<TerrainMaterial>>(
    seed: u64,
    chunk: ChunkCoord,
    ground: &G,
    catalog: &EntityCatalog,
    in_village: &dyn Fn(i32, i32) -> bool,
) -> Vec<Npc> {
    let mut born = Vec::new();
    for kind in kinds_in(catalog) {
        match kind.logic() {
            NpcLogic::Basic => born.extend(basic::spawn(seed, chunk, ground, kind, in_village)),
        }
    }
    born
}

#[cfg(test)]
#[path = "spawn.test.rs"]
mod tests;
