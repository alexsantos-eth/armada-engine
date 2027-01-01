# AI

This domain says what each animal is like: its logic (`NpcLogic`), how it walks (`NpcGait`), how big it is, how it may look and where it is born. The wandering that moves them and the set of living ones are in the `npc` domain, which reads from here.

Everything is deterministic data: there is no state or randomness of its own (who is born is rolled with the engine's [`RandomStream`](../../../../../engine/crates/iso-engine-core/src/random/mod.md)). Who is born in a chunk comes from the seed, the chunk and its ground, just as in `npc`. Adding an animal means adding a module with its `Animal` in `basic.rs` and its variant in `NpcKind`.

The rules read the world through the engine's `actors::Ground` (`iso::player::PlayerGround`): for example, an animal that lives in the `woods` counts the tall things of `obstacles_at` around its home before being born there.

## Public API

### `kind.rs`

- [`NpcLogic`](kind.rs) — Which logic drives an NPC: the value of the `npc` key of an entity.
- [`NpcGait`](kind.rs) — How a logic moves: its pace, its leash, its rests and its strolls, and what ground it may take.
- [`NpcFlee`](kind.rs) — A scare: the animal bolts from a running player within `radius` cells.
- [`NpcHop`](kind.rs) — A hop off the ground over level ground, only for show: the step lands where a walk would.
- [`NpcLookRule`](kind.rs) — How one character looks: tints and size range of its logic.
- [`NpcKind`](kind.rs) — Which animal an NPC is: the entity of the catalog that declares it, driven by its logic.
  - [`NpcKind::of_entity`](kind.rs) — The animal the catalog entity `id` stands for, if the game knows one by that name.
  - [`NpcKind::logic`](kind.rs), [`NpcKind::animal`](kind.rs), [`NpcKind::gait`](kind.rs), [`NpcKind::body_size`](kind.rs), [`NpcKind::look_rule`](kind.rs) — Its logic, its birth rules, its gait, its body size and its look rule.

### `basic.rs`

- [`Animal`](basic.rs) — Everything that tells one animal of the `basic` logic from another: birth id, where it is born, how much forest it needs.
- [`WOODS_REACH`](basic.rs) — How far from a home, in cells along either axis, the cover of the woods is counted.
- Modules [`crab`](basic.rs), [`rabbit`](basic.rs), [`chicken`](basic.rs) and [`deer`](basic.rs) — The constants of each animal: step, rest, stroll, hop, flight and number per chunk.
- [`spawn`](basic.rs) — The animals of a `kind` born in a chunk, on their ground and, when they are village animals, inside one. The checks go from cheapest to dearest: that it fits in the tile, the ground or the village, and last the forest, which stops counting as soon as it reaches the trees it asks for.
