# Inventory

This domain models what the player carries: a fixed row of slots (`Inventory`), each with a stack of a single item, and a tool belt (`Toolbelt`) apart from the slots. The split follows the GDD: on death the resources in the slots are lost and the tools are kept.

`Carried` groups both and is what is saved: its part in `systems.inventory` of the save (`INVENTORY_PART`, version `INVENTORY_PART_VERSION`), next to the seed's `world` part. The state does not live as fields of `World`: each system writes and reads its own versioned part. On reopening, an item or tool the catalog no longer declares is discarded and reported; a stack above its item's limit is trimmed.

The inventory does not decide what is harvested or when: that is `iso::harvest`. Stacks are filled before opening empty slots and emptied from the last slot.

## Public API

### `slots.rs`

#### Functions and methods

- [`Inventory::new`](slots.rs) — An empty inventory of `capacity` slots.
  - Signature: `pub fn new(capacity: usize) -> Self {`
- [`Inventory::restore`](slots.rs) — Rebuilds a saved inventory: it loses the stacks beyond the capacity, empties (and returns) those of items the catalog does not have and trims those over their limit.
  - Signature: `pub fn restore( capacity: usize, saved: Vec<Option<ItemStack>>, items: &ItemCatalog, ) -> (Self, Vec<String>) {`
- [`Inventory::capacity`](slots.rs) — Number of slots.
  - Signature: `pub fn capacity(&self) -> usize {`
- [`Inventory::slots`](slots.rs) — The slots in order.
  - Signature: `pub fn slots(&self) -> &[Option<ItemStack>] {`
- [`Inventory::count`](slots.rs) — Units of `item` across every slot.
  - Signature: `pub fn count(&self, item: &str) -> u32 {`
- [`Inventory::add`](slots.rs) — Puts up to `amount` units of `item` away, topping up its stacks before opening empty slots.
  - Signature: `pub fn add(&mut self, item: &str, amount: u32, items: &ItemCatalog) -> u32 {`
- [`Inventory::add_with_slots`](slots.rs) — Like [Self::add], reporting each slot and the number of units that went into it.
- [`Inventory::fits`](slots.rs) — Whether every one of `yields` fits at once.
  - Signature: `pub fn fits(&self, yields: &[HarvestYield], items: &ItemCatalog) -> bool {`
- [`Inventory::take`](slots.rs) — Takes `amount` units of `item`, from the last slots first, and says whether there were enough.
  - Signature: `pub fn take(&mut self, item: &str, amount: u32) -> bool {`

#### Constants

- [`STARTING_SLOTS`](slots.rs) — Slots a player lands with, before any suit adds pockets.
  - Declaration: `pub const STARTING_SLOTS: usize = 12;`

#### Types

- [`ItemStack`](slots.rs) — Units of one item in one slot.
  - Declaration: `pub struct ItemStack { pub item: String, pub count: u32 }`
- [`Inventory`](slots.rs) — A fixed row of slots; an empty slot is `None`.
  - Declaration: `pub struct Inventory { ... }`

### `toolbelt.rs`

#### Functions and methods

- [`Toolbelt::starting`](toolbelt.rs) — The tools a new player lands with.
  - Signature: `pub fn starting(items: &ItemCatalog) -> Self {`
- [`Toolbelt::restore`](toolbelt.rs) — Rebuilds a saved toolbelt, forgetting the tools the catalog lacks and returning their ids.
  - Signature: `pub fn restore(saved: Vec<String>, items: &ItemCatalog) -> (Self, Vec<String>) {`
- [`Toolbelt::tools`](toolbelt.rs) — The carried tool ids, once per unit.
  - Signature: `pub fn tools(&self) -> &[String] {`
- [`Toolbelt::take`](toolbelt.rs) — Removes one unit of the tool `id`, and says whether there was one.
  - Signature: `pub fn take(&mut self, id: &str) -> bool {`
- [`Toolbelt::give`](toolbelt.rs) — Adds one unit of the tool `id`, and says whether the catalog declares it.
  - Signature: `pub fn give(&mut self, id: &str, items: &ItemCatalog) -> bool {`
- [`Toolbelt::best`](toolbelt.rs) — The best tool carried of `kind`: the highest tier, the one gained first among equals.
  - Signature: `pub fn best<'a>(&self, kind: ToolKind, items: &'a ItemCatalog) -> Option<&'a ToolDef> {`
- [`Toolbelt::best_tier`](toolbelt.rs) — The highest tier carried of `kind`.
  - Signature: `pub fn best_tier(&self, kind: ToolKind, items: &ItemCatalog) -> Option<u8> {`
- [`Toolbelt::has_perk`](toolbelt.rs) — Whether a carried tool of `kind` has `perk`; `None` for `kind` asks any family.
  - Signature: `pub fn has_perk(&self, perk: ToolPerk, kind: Option<ToolKind>, items: &ItemCatalog) -> bool {`

- [`Toolbelt::count`](toolbelt.rs) — How many units of the tool `id` are carried.
  - Signature: `pub fn count(&self, id: &str) -> u32 {`
- [`Toolbelt::owned`](toolbelt.rs) — The distinct tools carried with how many of each, in the order each was first gained.
  - Signature: `pub fn owned(&self) -> Vec<(&str, u32)> {`

#### Types

- [`Toolbelt`](toolbelt.rs) — The carried tools, one id per unit, in the order they were gained.
  - Declaration: `pub struct Toolbelt { ... }`

### `part.rs`

#### Functions and methods

- [`Carried::starting`](part.rs) — What a new player lands with: empty slots and the starting tools.
  - Signature: `pub fn starting(capacity: usize, items: &ItemCatalog) -> Self {`
- [`with_carried`](part.rs) — `systems` with the inventory part written into it; other parts are kept as they are.
  - Signature: `pub fn with_carried(mut systems: serde_json::Value, carried: &Carried) -> serde_json::Value {`
- [`saved_carried`](part.rs) — The load a save's `systems` records, in an inventory of `capacity` slots.
  - Signature: `pub fn saved_carried( systems: &serde_json::Value, capacity: usize, items: &ItemCatalog, ) -> Option<RestoredCarried> {`

#### Constants

- [`INVENTORY_PART`](part.rs) — The key of the inventory's part inside a save's `systems`.
  - Declaration: `pub const INVENTORY_PART: &str = "inventory";`
- [`INVENTORY_PART_VERSION`](part.rs) — The version of the inventory part this engine writes and reads.
  - Declaration: `pub const INVENTORY_PART_VERSION: u32 = 1;`

#### Types

- [`Carried`](part.rs) — Everything the player carries.
  - Declaration: `pub struct Carried { pub inventory: Inventory, pub toolbelt: Toolbelt }`
- [`RestoredCarried`](part.rs) — A carried load read back from a save, with the ids it had to leave out.
  - Declaration: `pub struct RestoredCarried { pub carried: Carried, pub dropped: Vec<String> }`
