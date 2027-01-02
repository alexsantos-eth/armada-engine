# Inventory

What the player carries. The slots, the belt, what fits, what is paid and how it is saved belong to the engine ([`inventory`](../../../../../engine/crates/iso-engine-core/src/inventory/mod.md)), and this module passes them on: `Inventory`, `ItemStack`, `ItemAmount`, `Belt`, `Carried`. Here is what is Armada's: how many slots a player lands with, the tools and how they rank.

- **Slots and belt.** The split follows the GDD: on death the resources in the slots are lost and the tools of the belt are kept. How many units of an item share a slot is its `stack` in `items.json`: the catalog implements the engine's `StackLimits`.
- **Tools (`tools.rs`).** The belt holds ids; the trait `Tools` adds what the rules ask of them: the best of a kind, its tier and whether any has a perk.
- **Save (`part.rs`).** `INVENTORY_FORMAT` is the part `systems.inventory`, version 1, next to the seed's `world` part. It has the same shape as before the engine kept it, so older saves are read. On reopening, an item or tool the catalog no longer declares is discarded and reported.

The inventory does not decide what is harvested or when: that is `iso::harvest`.

## Public API

### `part.rs`

- [`STARTING_SLOTS`](part.rs) — Slots a player lands with, before any suit adds pockets.
- [`INVENTORY_FORMAT`](part.rs) — Where a save keeps what the player carries; `INVENTORY_FORMAT.write` puts it in a save's `systems`.
- [`starting_load`](part.rs) — What a new player lands with: `capacity` empty slots and the starting tools.
- [`saved_load`](part.rs) — The load a save's `systems` records, in an inventory of `capacity` slots.

### `tools.rs`

- [`Tools`](tools.rs) — What the rules of the tools ask of the belt: `gain` (only what the catalog declares), `best_of` (the highest tier of a kind, the one gained first among equals), `best_tier` and `has_perk`.
- [`starting_tools`](tools.rs) — The tools a new player lands with.
