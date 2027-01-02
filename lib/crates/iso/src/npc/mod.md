# NPC

This domain holds the non-player characters: which animals of the catalog are born in each chunk and the set of those alive.

**Engine.** How they move lives in the isometric engine, `iso_engine_core::creatures` ([mod.md](../../../../../engine/crates/iso-engine-core/src/creatures/mod.md)): the wandering, the stairs, the climbs, the drops, the hops, the flight, the bodies and the looks. `Npc` is its `Creature` and `Npcs` its `Crowd`, both of the species [`NpcKind`](../ai/mod.md); `NpcMotion`, `NpcMove`, `NpcStep`, `NpcGait`, `NpcFlee`, `NpcHop` and `NpcLookRule` are names for its types. What each animal is like is in the `ai` domain.

Each catalog entity decides its logic with `"npc": "basic"` in `entities.json` (`NpcLogic`); without that key it has no NPC behaviour, and the WFC and placement ignore it. Which animal it is is decided by the entity's `id` (`NpcKind::of_entity`).

Everything is deterministic: who is born comes from the seed, the chunk and its ground, and each character decides with its own stream, seeded with its id. They only advance in the fixed step. **They are not saved**: when a chunk comes back, its characters are born again at home, looking the same.

The player goes through them, as it does through the helpers, and it is the character that is thrown out of the player's body (`npc_presser`, 0.13 columns of half side) the way a helper is: away from it, sliding clear and settling back onto its cell, with the `bump` of its gait. Nobody enters the player's tile, because the client gives it to `Npcs::step` as taken. Running near the skittish ones scares them (`Npcs::set_threat`).

It draws nothing and knows no sprites: the view lives in the client (`src/npc`).

## Public API

### `spawn.rs`

- [`Npc`](spawn.rs) — One character of the game: a creature of the engine.
- [`Npcs`](spawn.rs) — The characters of the chunks that are live.
- [`npc_presser`](spawn.rs) — The body the characters make way for: the player's, with a half side of 0.13, as tight as the player's body.
- [`spawn_npcs`](spawn.rs) — The characters born in `chunk`: for each animal the catalog declares, the ones its birth rule gives. The ground is a `PlayerGround<TerrainMaterial>`. The same seed, chunk, ground and catalog always give the same ones.
- [`spawn_npcs_in`](spawn.rs) — [`spawn_npcs`] for a world with settlements: `in_village` says whether a column is inside one.
- [`logics_in`](spawn.rs) — The NPC logics `catalog` uses, once each, in the order they first appear.
- [`kinds_in`](spawn.rs) — The animals `catalog` declares: every entity with an `npc` logic whose id names one the game knows.
