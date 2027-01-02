# AI

This domain says what each animal of Armada is like: its logic (`NpcLogic`), how it walks (`NpcGait`), how big it is, how it may look and where it is born. The engine moves them (`iso_engine_core::creatures`, [mod.md](../../../../../engine/crates/iso-engine-core/src/creatures/mod.md)): `NpcKind` is its `Species`, and `NpcGait`, `NpcFlee`, `NpcHop` and `NpcLookRule` are its configuration types. Paces are in columns per second. Every gait leaves the engine's `bump` and `settle` at their defaults: when the player walks into an animal, it is thrown out of the player's body the way a helper is. Their bodies are kept close to the drawn animal (the deer's side is 0.3 columns before its scale) so that the throw starts only when the two really touch.

Everything is deterministic data: there is no state or randomness of its own. Adding an animal means adding a module with its `Animal` in `basic.rs` and its variant in `NpcKind`.

The animals of the **`basic`** logic neither climb nor take stairs, and turn round when their way is closed in the middle of a stroll:

- **Crab**: born on the beach's dry sand, up to 3 per chunk. It scuttles sideways on a short leash.
- **Rabbit**: born on grass, up to 2 per chunk. It never leaves its level and takes small hops now and then.
- **Chicken** and **hen**: born inside villages, up to 2 of each per chunk. They stop to peck and bolt from a player who runs next to them.
- **Deer**: born on grass with at least 4 trees around (the engine's `Cover`), one per chunk.

## Public API

### `kind.rs`

- [`NpcLogic`](kind.rs) — Which logic drives an NPC: the value of the `npc` key of an entity.
- [`NpcKind`](kind.rs) — Which animal an NPC is: the entity of the catalog that declares it, driven by its logic.
  - [`NpcKind::of_entity`](kind.rs) — The animal the catalog entity `id` stands for, if the game knows one by that name.
  - [`NpcKind::logic`](kind.rs), [`NpcKind::animal`](kind.rs) — Its logic, and everything that tells it from the others.
  - `wander`, `body` and `looks`, of the engine's `Species` — Its gait, the side and height of its body, and its tints and sizes.

### `basic.rs`

- [`Animal`](basic.rs) — Everything that tells one animal of the `basic` logic from another: gait, body, look, ground, births (the engine's `BirthRule`) and how much forest it needs.
- Modules [`crab`](basic.rs), [`rabbit`](basic.rs), [`chicken`](basic.rs) and [`deer`](basic.rs) — The constants of each animal: speed, rest, stroll, hop, flight and number per chunk.
- [`spawn`](basic.rs) — The animals of a `kind` born in a chunk, on their ground (a `PlayerGround` of `TerrainMaterial`) and, when they are village animals, inside one. The forest is checked last, because it is the dearest.
