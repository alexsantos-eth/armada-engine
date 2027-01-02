# Harvest

This domain decides what the player can harvest from where they stand and carries the work of harvesting it. It is Phase 1 of the GDD: taking resources from the world (trees, rocks, plants) and filling the inventory with them.

- **Reach** (`reach.rs`): of the entities with a rule in `items.json`, the one that leaves the smallest gap (`gap`) between the player's body and the nearest collision square of a tile of its footprint, measured along the axis where they are farthest apart, like collision (`PLAYER_RADIUS` plus half a collision side). It is chosen up to `HARVEST_SIGHT` columns of gap and `HARVEST_LEVEL_REACH` blocks of height; the target says which tile that is (`nearest`). It is within reach (`in_reach`) only when the gap fits in `HARVEST_CONTACT_SLACK`: the player strikes as close as collision allows. Otherwise, with the key held, harvesting stays in `Approaching` and the client walks the player towards that tile (`approach_walk`), slowing down along `HARVEST_APPROACH_EASE` to `HARVEST_APPROACH_CREEP` so as to arrive without bumping or bouncing. The lower id wins a tie, so the order entities arrive in does not matter.
- **What is built** (`HarvestRule::built`): what the player raised is never chosen; its rule only says what it gives back when they destroy it with its button.
- **Work** (`harvester.rs`): while the harvest key is held over the same target, each fixed tick adds the speed of the best tool of the required kind in the belt (`Tools::best_of`, `tool_speed_tenths`). Releasing the key pauses the work; changing target or losing it from reach starts from zero. Without the required tool or tier the target is blocked and does not advance; a full inventory does not block it: the yield falls to the ground (`iso::drops`) and what does not fit waits there.
- When done (`HarvestStatus::Done`), the caller takes the entity out of the world (`ChunkManager::remove_entity_at`), asks the shadows to erase its own: only the columns where it could fall (`shadow_area`, `HARVEST_SHADOW_SPAN`) are baked again, in small patches copied over each chunk's map (`iso::lighting::patch`), without baking whole chunks again, and leaves the pieces that stand for the yield floating on the ground (`iso::drops::plan_pieces` and `Drops::spawn_pieces`); the removed entity travels with its chunk in the save, so it does not come back on reopening.

- **Strikes** (`harvester.rs`): while working, the player strikes at a fixed pace, whatever the tool: one strike every `HARVEST_STRIKE_TICKS` ticks, landing on tick `HARVEST_STRIKE_AT` (the impact pose of the player's `gather` sheet and of the `chop_<tool>` sheets is at that point). `Harvester::swing` says which tick of the strike it is on and `Harvester::strikes` counts the strikes given, never going back, so that the view notices a new one and shakes the entity and lets chips fly.
- **Chips** (`chips.rs`): shapes of the player's dust (`DustShape`) with the colour of the item the target gives (`strike_chips`, and `felled_chips`, more and wider, when it falls), and the point of the target the hands land on (`strike_point`, `STRIKE_LIFT`).

- **Perks** (`perks.rs`): a tool in `items.json` may have a `perk` (`area`, `double` or `magnet`) and it works just by carrying it. `double` (`perk_yields`) doubles what each harvest of its family gives (`Harvester` already returns the doubled yield in `Done`). `area` (`area_targets`) fells, along with the target, up to `AREA_MAX_EXTRA` neighbours of its same family and within the tool's reach that are within `AREA_RADIUS` columns of the anchor and one block of height; the client fells them just like the main one. `magnet` (`magnet_factor`) multiplies by `MAGNET_FACTOR` how far the magnet of the heaps reaches (`Drops::collect_magnetic`).
- **Explosions** (`blast.rs`): `blast_targets` picks what an explosion breaks: up to `BLAST_MAX_FELLED` entities with a harvest rule within its radius and `BLAST_LEVEL_REACH` blocks, nearest first, whatever tool they ask for, never what a player built. Each comes with the speed its pieces are driven away at (`BLAST_PUSH`).

Work in progress is not saved: a half-done target starts from zero after reloading. Fauna (NPC) is not harvested yet: characters are born from the seed and are not saved, so the catalog rejects it.

## Public API

### `reach.rs`

#### Functions and methods

- [`pick_harvest_target`](reach.rs) — The nearest harvestable of `entities` within [`HARVEST_SIGHT`] of `feet`; never what a player built.
  - Signature: `pub fn pick_harvest_target<'a>( feet: Feet, entities: impl IntoIterator<Item = &'a Entity>, items: &ItemCatalog, ) -> Option<HarvestTarget> {`

- [`approach_walk`](reach.rs) — The walk that takes the player in a straight line to the target's nearest tile: at full pace from afar, slowing down to `HARVEST_APPROACH_CREEP` over the last `HARVEST_APPROACH_EASE` of gap; still when already there.
  - Signature: `pub fn approach_walk(target: &HarvestTarget, feet: GridPoint) -> GridPoint {`
- [`shadow_area`](reach.rs) — The columns around a harvested entity at `anchor` its baked shadow may have fallen.
  - Signature: `pub fn shadow_area(anchor: WorldCoord) -> crate::grid::WorldRect {`

#### Constants

- [`HARVEST_SIGHT`](reach.rs) — Farthest the player may be from touching an entity for it to be picked at all, in columns.
  - Declaration: `pub const HARVEST_SIGHT: f64 = 3.5;`
- [`HARVEST_SHADOW_SPAN`](reach.rs) — Columns around a harvested entity's anchor its baked shadow may fall on.
  - Declaration: `pub const HARVEST_SHADOW_SPAN: i32 = 8;`
- [`HARVEST_CONTACT_SLACK`](reach.rs) — Columns of gap left between the player's body and the entity's at which it strikes.
  - Declaration: `pub const HARVEST_CONTACT_SLACK: f64 = 0.08;`
- [`HARVEST_APPROACH_EASE`](reach.rs) — Gap, in columns, over which the approach slows from a full walk down to a creep.
  - Declaration: `pub const HARVEST_APPROACH_EASE: f64 = 0.6;`
- [`HARVEST_APPROACH_CREEP`](reach.rs) — Slowest share of a full walk the approach eases down to.
  - Declaration: `pub const HARVEST_APPROACH_CREEP: f64 = 0.25;`
- [`HARVEST_LEVEL_REACH`](reach.rs) — Most blocks an entity's base may sit above or below the player's feet.
  - Declaration: `pub const HARVEST_LEVEL_REACH: f64 = 2.0;`

#### Types

- [`Feet`](reach.rs) — Where the player's feet are: the column point (column centres are integers) and its height.
  - Declaration: `pub struct Feet { pub at: GridPoint, pub elevation: f64 }`
- [`HarvestTarget`](reach.rs) — A harvestable entity: instance id, anchor, blueprint and the block it rests on.
  - Declaration: `pub struct HarvestTarget { pub id: String, pub anchor: WorldCoord, pub blueprint: String, pub elevation: i32, pub nearest: WorldCoord, pub gap: f64, pub in_reach: bool }`

### `harvester.rs`

#### Functions and methods

- [`HarvestStatus::target`](harvester.rs) — The target in reach, whatever is happening to it; `None` when idle.
  - Signature: `pub fn target(&self) -> Option<&HarvestTarget> {`
- [`Harvester::swing`](harvester.rs) — Ticks into the current blow of the swing, `0..HARVEST_STRIKE_TICKS`; `0` is the top.
  - Signature: `pub fn swing(&self) -> u32 {`
- [`Harvester::strikes`](harvester.rs) — Blows landed since this harvester was made; never goes back, so a view can tell a new one.
  - Signature: `pub fn strikes(&self) -> u64 {`

- [`Harvester::step`](harvester.rs) — Advances the harvest `input.ticks` ticks with what the player `carried`.
  - Signature: `pub fn step( &mut self, input: HarvestInput<'_>, carried: &Carried, items: &ItemCatalog, ) -> HarvestStatus {`

- [`tool_in_hand`](harvester.rs) — The tool the player swings against a blueprint: the best one carried of the kind its rule asks for; `None` when it is harvested by hand or it is not carried.
  - Signature: `pub fn tool_in_hand<'a>( blueprint: &str, carried: &Carried, items: &'a ItemCatalog, ) -> Option<&'a ToolDef> {`

#### Constants

- [`HARVEST_STRIKE_TICKS`](harvester.rs) — Fixed ticks of one feedback cycle: wind up, strike, follow through.
  - Declaration: `pub const HARVEST_STRIKE_TICKS: u32 = 6;`
- [`HARVEST_STRIKE_AT`](harvester.rs) — Tick of the swing on which the blow lands; the gather sheet's strike pose matches it.
  - Declaration: `pub const HARVEST_STRIKE_AT: u32 = 3;`

#### Types

- [`HarvestBlock`](harvester.rs) — Why a target cannot be harvested: the tool is missing (`NeedsTool { kind, tier }`).
  - Declaration: `pub enum HarvestBlock { NeedsTool { kind: ToolKind, tier: u8 } }`
- [`HarvestStatus`](harvester.rs) — What the harvest did in this step: `Idle`, `Ready`, `Approaching` (key held, target out of reach: walk towards it), `Blocked`, `Working { progress, total }` (tenths of a tick by hand; also when paused, with the key released) or `Done { target, yields }`.
  - Declaration: `pub enum HarvestStatus { Idle, Ready { .. }, Blocked { .. }, Working { .. }, Done { .. } }`
- [`HarvestInput`](harvester.rs) — One fixed step's input to the harvest.
  - Declaration: `pub struct HarvestInput<'a> { pub held: bool, pub target: Option<&'a HarvestTarget>, pub ticks: u32 }`
- [`Harvester`](harvester.rs) — The work done on the current target; kept while the key is let go, dropped when the target changes.
  - Declaration: `pub struct Harvester { ... }`

### `chips.rs`

#### Functions and methods

- [`darker`](chips.rs) — `color` darkened to 60 %, the shaded side of a chip.
  - Signature: `pub fn darker(color: u32) -> u32 {`
- [`strike_chips`](chips.rs) — The burst of one blow: a few small chips thrown back towards the player and up.
  - Signature: `pub fn strike_chips(color: u32) -> DustShape {`
- [`strike_chips_of`](chips.rs) — [`strike_chips`] of an item that may not declare a colour; without one, plain dust.
  - Signature: `pub fn strike_chips_of(color: Option<u32>) -> DustShape {`
- [`felled_chips`](chips.rs) — The burst of the last blow, when the target gives way: more chips, wider and longer.
  - Signature: `pub fn felled_chips(color: u32) -> DustShape {`
- [`strike_point`](chips.rs) — Where a blow on the target anchored at `cell` lands, for a player whose feet are at `feet`.
  - Signature: `pub fn strike_point(cell: WorldCoord, feet: GridPoint) -> GridPoint {`

#### Constants

- [`STRIKE_REACH`](chips.rs) — Share of the way from the target's cell towards the player at which a blow lands.
  - Declaration: `pub const STRIKE_REACH: f64 = 0.35;`
- [`STRIKE_LIFT`](chips.rs) — Blocks above the target's base at which a blow lands: about the height of the hands.
  - Declaration: `pub const STRIKE_LIFT: f64 = 0.45;`

### `blast.rs`

#### Functions and methods

- [`blast_targets`](blast.rs) — What an explosion at `at` of `radius` columns breaks, nearest first; never what a player built.
  - Signature: `pub fn blast_targets<'a>( (at, level): (GridPoint, f64), radius: f64, entities: impl IntoIterator<Item = &'a Entity>, items: &ItemCatalog, ) -> Vec<Blasted> {`

#### Constants

- [`BLAST_MAX_FELLED`](blast.rs) — Most entities one explosion breaks.
  - Declaration: `pub const BLAST_MAX_FELLED: usize = 5;`
- [`BLAST_LEVEL_REACH`](blast.rs) — Most blocks the base of an entity may be over or under an explosion that breaks it.
  - Declaration: `pub const BLAST_LEVEL_REACH: f64 = 1.5;`
- [`BLAST_PUSH`](blast.rs) — Columns a second an explosion drives the pieces away from it, in its middle and at its edge.
  - Declaration: `pub const BLAST_PUSH: (f64, f64) = (3.4, 1.6);`

#### Types

- [`Blasted`](blast.rs) — An entity an explosion breaks and the speed its pieces leave with.
  - Declaration: `pub struct Blasted { pub target: HarvestTarget, pub push: GridPoint }`

### `perks.rs`

#### Functions and methods

- [`perk_yields`](perks.rs) — The yields of gathering `blueprint`, doubled when a carried tool of its family has the double perk.
  - Signature: `pub fn perk_yields(blueprint: &str, carried: &Carried, items: &ItemCatalog) -> Vec<HarvestYield> {`
- [`magnet_factor`](perks.rs) — The reach multiplier of the drop magnet: [`MAGNET_FACTOR`] with a magnet tool carried, else one.
  - Signature: `pub fn magnet_factor(carried: &Carried, items: &ItemCatalog) -> f64 {`
- [`area_targets`](perks.rs) — The neighbours of `primary` an area tool fells with it, nearest first, at most [`AREA_MAX_EXTRA`].
  - Signature: `pub fn area_targets<'a>( primary: &HarvestTarget, entities: impl IntoIterator<Item = &'a Entity>, carried: &Carried, items: &ItemCatalog, ) -> Vec<HarvestTarget> {`

#### Constants

- [`AREA_RADIUS`](perks.rs) — Farthest, in columns, a neighbour may stand from the felled anchor to fall with it.
  - Declaration: `pub const AREA_RADIUS: f64 = 2.5;`
- [`AREA_MAX_EXTRA`](perks.rs) — Most neighbours one blow of an area tool fells besides the target.
  - Declaration: `pub const AREA_MAX_EXTRA: usize = 4;`
- [`MAGNET_FACTOR`](perks.rs) — How many times farther the magnet of a tool reaches than the bare one.
  - Declaration: `pub const MAGNET_FACTOR: f64 = 2.0;`
