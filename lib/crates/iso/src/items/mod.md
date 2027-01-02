# Items

This domain declares what the player can carry (items), the tools that harvest and the rules that say which entity of the world gives what when harvested. It is the content of `data/items.json` (`schemaVersion` 1), validated against the entity catalog on load: a blueprint the catalog lacks, a blueprint in two rules, a character (`npc`) as a target or an undeclared item are load errors.

Tools follow the GDD's tier table (`TOOL_SPEED_TENTHS`: x1, x2, x3.5, x6, x10, x18, x35, x60, x100, x500). A rule with `tool` asks for a tool of that kind of tier `tier` or higher; a rule without `tool` is harvested by hand (tier 0, speed x1). Speed is given in whole tenths so that the simulation stays deterministic without floats.

The domain keeps nothing and does not know the inventory: it is a pure catalog. The inventory lives in `iso::inventory` and harvesting in `iso::harvest`.

## Format of `items.json`

```json
{
  "schemaVersion": 1,
  "items": [{ "id": "wood", "name": "Madera", "stack": 50, "rarity": "common" }],
  "tools": [{ "id": "flint_axe", "name": "Hacha de pedernal", "kind": "axe", "tier": 1 }],
  "startingTools": ["flint_axe"],
  "harvest": [
    { "blueprints": ["tree"], "tool": "axe", "tier": 1, "ticks": 40,
      "yields": [{ "item": "wood", "amount": 3 }] }
  ]
}
```

- `stack`: most units per slot (≥ 1). `rarity`: `common`, `uncommon`, `rare`, `epic` or `legendary`. `pieces`: the kit piece names (`iso::debris`) that stand for the item when what gives it breaks: those pieces stay floating as the items to pick up. `color` (optional): six hex digits, the colour of the chips a strike on what gives it lets fly (`ItemDef::color`).
- `loose` (of an item, optional): `surfaces` and `weight`, so that it appears loose over the terrain (`iso::drops::Forage`).
- `kind`: `axe`, `pickaxe`, `net` or `hammer` (the mallet breaks up trophies and ruins). `upgrade` (optional): `to` (the next tool of its family, of a higher tier), `coins` and `needs` (materials); a workshop forges it with `iso::economy::upgrade_tool` (`ToolUpgrade`, error `InvalidUpgrade`). Almost every entity with collectable pieces has a rule: each item of a rule must have a `collect` piece in the entity (a test checks it), and what the player can build never gives more than it costs. `tier`: `1..=10`. `perk` (optional): `area` (fells the target's neighbours of the same family with it), `double` (doubles what each harvest of its family gives), `magnet` (the magnet of the heaps reaches twice as far) or `thrift` (building and levelling up cost three quarters). It works just by carrying the tool; the detail is in `iso::harvest::perks`.
- `ticks`: work by hand, in fixed ticks (20 per second); a tool of tier `n` divides it by its multiplier.
- Names carry no accents: Macroquad's default font does not draw them.

## Public API

### `catalog.rs`

#### Functions and methods

- [`tool_speed_tenths`](catalog.rs) — Gathering speed of `tier`, in tenths of the bare-hand speed; tier 0 is bare hands.
  - Signature: `pub fn tool_speed_tenths(tier: u8) -> u32 {`
- [`parse_items`](catalog.rs) — Parses and validates the item content against the entity catalog its rules name.
  - Signature: `pub fn parse_items(json: &str, entities: &EntityCatalog) -> Result<ItemCatalog, ItemsError> {`
- [`ItemCatalog::item`](catalog.rs) — The item with `id`.
  - Signature: `pub fn item(&self, id: &str) -> Option<&ItemDef> {`
- [`ItemCatalog::item_ids`](catalog.rs) — The ids of every item, sorted (the client loads one icon for each for the native HUD).
  - Signature: `pub fn item_ids(&self) -> Vec<&str> {`
- [`ItemCatalog::tool`](catalog.rs) — The tool with `id`.
  - Signature: `pub fn tool(&self, id: &str) -> Option<&ToolDef> {`
- [`ItemCatalog::starting_tools`](catalog.rs) — The tools a new player lands with, in file order. None today: the list is empty and the first ones are bought at the smithy.
  - Signature: `pub fn starting_tools(&self) -> &[String] {`
- [`ItemCatalog::harvest_rule`](catalog.rs) — How entities of `blueprint` are gathered, if they can be.
  - Signature: `pub fn harvest_rule(&self, blueprint: &str) -> Option<&HarvestRule> {`
- [`ItemCatalog::dismantles`](catalog.rs) — Declares what a blueprint built by the player gives back when they destroy it (`HarvestRule::built`); nobody harvests it, and it replaces the rule it had.
- [`ItemDef::color`](catalog.rs) — The colour of its chips as `0xRRGGBB`, if it declares one.
  - Signature: `pub fn color(&self) -> Option<u32> {`
- [`ItemRarity::slot_piece`](catalog.rs) — The name the kit's slot piece carries: `slot` for common, `slot_<name>` for the rest.
  - Signature: `pub fn slot_piece(self) -> &'static str {`
- [`ItemRarity::label_key`](catalog.rs) — The i18n key of its name (`rarity.common`…), which the backpack's card translates.
  - Signature: `pub fn label_key(self) -> &'static str {`
- [`ItemRarity::spark_tones`](catalog.rs) — The three tones of the sparks it throws when picked up (lit top, left side, right side), vivid versions.
  - Signature: `pub fn spark_tones(self) -> [u32; 3] {`
- [`ItemRarity::chime_intervals`](catalog.rs) — The semitones above the pickup chime's own note of the notes it gains, played as an arpeggio after it.
  - Signature: `pub fn chime_intervals(self) -> &'static [i32] {`
- [`ItemDef::label`](catalog.rs) — Its name in the current language; the catalog's own `name` when no translation has it.
  - Signature: `pub fn label(&self) -> String {`
- [`ToolDef::label`](catalog.rs) — Its name in the current language; the catalog's own `name` when no translation has it.
  - Signature: `pub fn label(&self) -> String {`
- [`ItemCatalog::tool_ids`](catalog.rs) — Every tool's id, sorted.
  - Signature: `pub fn tool_ids(&self) -> Vec<&str> {`
- [`ItemCatalog::first_tool`](catalog.rs) — The simplest tool of a family: the lowest tier (the first by id among equals).
  - Signature: `pub fn first_tool(&self, kind: ToolKind) -> Option<&ToolDef> {`

#### Constants

- [`ITEMS_SCHEMA_VERSION`](catalog.rs) — The item content schema this parser accepts.
  - Declaration: `pub const ITEMS_SCHEMA_VERSION: u32 = 1;`
- [`MAX_TOOL_TIER`](catalog.rs) — Highest tool tier, the last level of the tool progression.
  - Declaration: `pub const MAX_TOOL_TIER: u8 = 10;`
- [`TOOL_SPEED_TENTHS`](catalog.rs) — Gathering speed of each tool tier, in tenths of the bare-hand speed (tier 1 is index 0).
  - Declaration: `pub const TOOL_SPEED_TENTHS: [u32; MAX_TOOL_TIER as usize] = [10, 20, 35, 60, 100, 180, 350, 600, 1000, 5000];`

#### Types

- [`ItemRarity`](catalog.rs) — How rare an item is, which decides its price band in the economy and the colour of its slot.
  - Declaration: `pub enum ItemRarity { Common, Uncommon, Rare, Epic, Legendary }`
- [`ToolUpgrade`](catalog.rs) — What a workshop asks to turn a tool into the next of its family.
  - Declaration: `pub struct ToolUpgrade { pub to: String, pub coins: u32, pub needs: Vec<HarvestYield> }`
- [`ToolPerk`](catalog.rs) — What a tool does besides harvesting faster: `Area`, `Double`, `Magnet` or `Thrift`; `key` gives the word of its translation.
  - Declaration: `pub enum ToolPerk { Area, Double, Magnet, Thrift }`
- [`ToolDef::perk_label`](catalog.rs) — Its perk in the current language, if it has one.
  - Signature: `pub fn perk_label(&self) -> Option<String> {`

- [`ToolKind`](catalog.rs) — The family a tool belongs to; a harvest rule asks for one.
  - Declaration: `pub enum ToolKind { Axe, Pickaxe, Net, Hammer, Gadget }`
- [`ItemDef`](catalog.rs) — A carriable item: id, visible name, limit per slot and rarity.
  - Declaration: `pub struct ItemDef { pub id: String, pub name: String, pub stack: u32, pub rarity: ItemRarity }`
- [`ToolDef`](catalog.rs) — One tool: equipment kept apart from the inventory slots.
  - Declaration: `pub struct ToolDef { pub id: String, pub name: String, pub kind: ToolKind, pub tier: u8, pub perk: Option<ToolPerk> }`
- [`HarvestYield`](catalog.rs) — Units of one item a harvest gives.
  - Declaration: `pub type HarvestYield = ItemAmount;` (the engine's `item` and `amount`; `ItemCatalog` implements its `StackLimits`)
- [`HarvestRule`](catalog.rs) — How an entity is harvested: tool (or `None`, by hand), minimum tier, work in ticks by hand, what it gives, and whether it carries the hand icon (`marked`) or only says what something of the player's gives back, which nobody harvests (`built`: what is built and the crashed ship).
  - Declaration: `pub struct HarvestRule { pub tool: Option<ToolKind>, pub tier: u8, pub ticks: u32, pub yields: Vec<HarvestYield> }`
- [`ItemCatalog`](catalog.rs) — The validated content; lookups are by id, never by `HashMap` order.
  - Declaration: `pub struct ItemCatalog { ... }`
- [`ItemsError`](catalog.rs) — Everything the content can declare wrong: unreadable JSON, unsupported schema, empty or repeated ids, `stack` 0, a tier off the table (or a rule by hand with a tier), an undeclared starting tool, a blueprint unknown, repeated or that is a character, an unknown item, an empty or 0 yield, work 0, a colour that is not six hex digits.
  - Declaration: `pub enum ItemsError { ... }`
