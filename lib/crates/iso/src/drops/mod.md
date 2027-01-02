# Drops

This domain keeps the items lying on the ground. When something is felled, its yield does not go straight to the inventory: the entity's pieces that stand for it stay floating around where it was, and the player picks them up by walking over them. What does not fit in the inventory stays on the ground until there is room.

- **What falls** (`pieces.rs`, `Drops::spawn_pieces`): the entity's own kit pieces (`entity-parts.json`), not a generic heap. Each item in `items.json` declares in `pieces` the names of the pieces that stand for it (`wood`: `trunk`, `log`, `branch`…), and each model's `parts.json` marks with `collect` which of its pieces are picked up (by default the ones some item declares; `put(..., collect=False)` in `vox_models.py` leaves it as decoration, like the little fungi in `mushrooms`, where only the big mushrooms are picked up); `plan_pieces` chooses, per item, among the collectable pieces, up to `min(units, pieces of that kind, MAX_PIECE_DROPS)` pieces with a seeded [`RandomStream`](../../../../../engine/crates/iso-engine-core/src/random/mod.md), and **each piece is worth one unit**: an entity with two trunks gives two at most. Those pieces do not fade with the rest of the blast: they stay floating where they land (`rest_of`, at most `PIECE_SCATTER` columns away, and `PUSH_SCATTER` farther for each column a second an explosion drives them at, `Felled::push`) with their sprite (`Drop::piece`) and are picked up just the same. What no collectable piece stands for does not fall: a test (`items_catalog_test`) requires every harvestable entity to have a `collect` piece for each item it gives. There are no generic heaps with the item's icon.
- **Picking it up** (`Drops::collect`, in the fixed step): a heap that has just fallen waits `PICKUP_DELAY_TICKS`; then, when the feet are within `PICKUP_REACH` columns and `PICKUP_LEVEL_REACH` blocks, everything that fits goes into the inventory and the rest stays (`Collected::refused`).
- **Loose items** (`forage.rs`): besides what is felled, there are things scattered over the terrain. A few appear around when the world opens and, while exploring, a new one comes up every `LOOSE_EVERY` columns walked, off screen (`LOOSE_RING`), up to `LOOSE_MAX`; standing still brings none, and those left farther than `LOOSE_LOST` are forgotten. What can come up is given by `loose` of each item in `items.json` (surfaces and weight). They are drawn with the piece that `looks` in `entity-parts.json` gives them and are picked up like any other (`Drop::loose`).
- **Loot**: `Drops::leave` leaves an item on its own, without coming from an entity; loose items and enemies use it.
- **Saving**: its own versioned part in `systems.drops` (`DROPS_PART`, `DROPS_PART_VERSION`), with the next id so that it never repeats. On reopening, items the catalog no longer declares and heaps without a piece from older saves are left out.

Items on the ground live neither in the chunks nor in the entity catalog: they are not generated, do not collide and cast no baked shadow. The client draws them (`src/harvest/drop_view.rs`).

## Public API

### `ground.rs`

#### Functions and methods

- [`Drops::list`](ground.rs) — The heaps, oldest first.
  - Signature: `pub fn list(&self) -> &[Drop] {`
- [`Drops::collect`](ground.rs) — Lets `ticks` fixed ticks pass, then picks up every heap within [`PICKUP_REACH`] of `feet`.
  - Signature: `pub fn collect( &mut self, feet: Feet, inventory: &mut Inventory, items: &ItemCatalog, ticks: u32, ) -> Collected {`
- [`Drops::collect_magnetic`](ground.rs) — Like `collect`, with the magnet reaching `magnet` times its usual distance; the magnet does not drag what no slot admits, so with a full backpack the item stays where it is.
  - Signature: `pub fn collect_magnetic( &mut self, feet: Feet, inventory: &mut Inventory, items: &ItemCatalog, ticks: u32, magnet: f64, ) -> Collected {`

- [`with_drops`](ground.rs) — `systems` with the drops' part written into it; other parts are kept as they are.
  - Signature: `pub fn with_drops(mut systems: serde_json::Value, drops: &Drops) -> serde_json::Value {`
- [`saved_drops`](ground.rs) — The drops a save's `systems` records, leaving out those of items the catalog no longer has.
  - Signature: `pub fn saved_drops(systems: &serde_json::Value, items: &ItemCatalog) -> Option<Drops> {`
- [`Drops::spawn_pieces`](ground.rs) — Leaves each of `plan`'s picks floating where its piece of `parts` comes to rest when the blast.
  - Signature: `pub fn spawn_pieces( &mut self, felled: Felled<'_>, parts: &EntityParts, seed: u64, picks: &[PiecePick], ground: &dyn Fn(i32, i32) -> Option<Floor>, ) {`
- [`inked_sprite`](ground.rs) — The inked twin of a piece's sprite: `debris/p_<hash>` → `debris/i_<hash>`.
  - Signature: `pub fn inked_sprite(sprite: &str) -> String {`

#### Constants

  - Declaration: `pub const DROP_SCATTER: f64 = 0.35;`
- [`PICKUP_REACH`](ground.rs) — Farthest the player's feet may be from a heap, in columns, to pick it up.
  - Declaration: `pub const PICKUP_REACH: f64 = 0.55;`
- [`PICKUP_DELAY_TICKS`](ground.rs) — Fixed ticks a new heap lies on the ground before it can be picked up: long enough to see it land.
  - Declaration: `pub const PICKUP_DELAY_TICKS: u32 = 10;`
- [`PICKUP_LEVEL_REACH`](ground.rs) — Most blocks between a heap and the player's feet for it to be picked up.
  - Declaration: `pub const PICKUP_LEVEL_REACH: f64 = 1.5;`
- [`DROPS_PART`](ground.rs) / [`DROPS_PART_VERSION`](ground.rs) — Key and version of the heaps' part inside `systems`.
- [`PIECE_SCATTER`](ground.rs) — Farthest, in columns, a floating piece lies from the middle of what it came off.
  - Declaration: `pub const PIECE_SCATTER: f64 = 1.3;`
- [`PUSH_SCATTER`](ground.rs) — Columns farther a piece may lie for each column a second an explosion drives it at.
  - Declaration: `pub const PUSH_SCATTER: f64 = 0.4;`
- [`MAGNET_REACH`](ground.rs) — Columns from the player's feet within which a heap that is done waiting is drawn in.
  - Declaration: `pub const MAGNET_REACH: f64 = 1.6;`
- [`MAGNET_PULL`](ground.rs) — Columns a heap at the edge of the magnet moves per tick; it grows to [`MAGNET_PEAK`] at the feet.
  - Declaration: `pub const MAGNET_PULL: f64 = 0.04;`
- [`MAGNET_PEAK`](ground.rs) — Columns per tick a heap moves right by the feet.
  - Declaration: `pub const MAGNET_PEAK: f64 = 0.22;`

#### Types

- [`Drop`](ground.rs) — An object on the ground or a heap from an earlier save: id, item, quantity, where it is, on which block, where it came out of and how many ticks of waiting it has left.
- [`Felled`](ground.rs) — What was felled, as the drop needs it: instance id, anchor and block.
- [`StackGain`](ground.rs) — Units accepted into one inventory slot while collecting a heap.
- [`Collected`](ground.rs) — What a pick-up took by item and by destination slot, and whether something did not fit.
- [`Drops`](ground.rs) — Every heap on the ground.

- [`Left`](ground.rs), [`Drops::leave`](ground.rs) — An item left on the ground on its own.
- [`Drops::loose`](ground.rs), [`Drops::forget_loose`](ground.rs) — The loose items, and forgetting those left far behind.

### `forage.rs`

- [`Forage`](forage.rs) — Leaves loose items on the ground as the player explores: walking brings them, waiting does not.
- [`Spot`](forage.rs) — What the ground of a column offers a loose item.
- [`LOOSE_MAX`](forage.rs), [`LOOSE_RING`](forage.rs), [`LOOSE_LOST`](forage.rs), [`LOOSE_EVERY`](forage.rs) — How many, at what distance and how often.

### `pieces.rs`

#### Functions and methods

- [`PiecePlan::parts`](pieces.rs) — The indexes of the picked pieces.
  - Signature: `pub fn parts(&self) -> Vec<usize> {`
- [`plan_pieces`](pieces.rs) — Picks, for each item of `yields`, up to as many pieces of `parts` as it has units.
  - Signature: `pub fn plan_pieces( parts: &EntityParts, yields: &[HarvestYield], items: &ItemCatalog, seed: u64, ) -> PiecePlan {`

- [`PiecePlan::load`](pieces.rs) — Has the picked pieces carry all of `yields` between them; tells what no piece can carry.

#### Constants

- [`MAX_PIECE_DROPS`](pieces.rs) — Most pieces one felling leaves floating.
  - Declaration: `pub const MAX_PIECE_DROPS: usize = 8;`
