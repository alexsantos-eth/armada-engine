# Settlements

Where Armada's villages are, how they are cut into blocks and streets, and **what grows on each of their zones**. It is the
layer between the terrain and the WFC: without it the solver would spread buildings all over the world with one global weight.

- **The mechanism is the engine's** ([`iso_engine_core::settlements`](https://github.com/alexsantos-eth/iso-engine/blob/main/crates/iso-engine-core/src/settlements/mod.md)):
  the sites, the grid of blocks with its shapes, streets, lots, gates, the verge in front of each street, the roads from one
  village to the next and the order in which a lot tries its buildings (`Picks`). It is a pure function of the seed.
- **The content is Armada's**: `data/settlements.json`, read by `parse_settlements`. It sets the engine's `SettlementConfig`
  (`SettlementCatalog::config`) and, for each zone, the wfc multipliers, the buildings of its lots and its greenery.

`WorldSettlements` puts both together. Everything the engine answers can be asked of it directly (`zones_over`, `blocks_over`,
`paving_over`, `lots_in`, `settlement_at`, `start`…), because it dereferences to the engine's.

With `on_ground` the villages are laid over the world's terrain: a block without dry land (grass or earth) under its corners or
its centre is trimmed, and a site whose central block is not dry land hosts no village.

This domain places nothing and does not change the terrain. Who uses it:

- `world::placement_task` turns the bare earth of `blocks_over` into grass and paves `paving_over`, with no road over earth.
- `entities::lots` raises a building on each of `lots_in`; `entities::signposts` raises a post beside each of `Settlement::gates`.
- The wfc solver reads `profile_of`, and `entities::greenery` reads `greens_of` and `greens_spacing`: inside a village the biome
  plants no tree.

**Buildings that are never missing (`musts`).** `data/settlements.json` names in `musts` the blueprints every village with room
has at least once (today `market_stall` and `smithy`). The engine keeps the level lot nearest the centre for each (`Lot::must`),
and `start` only picks villages that have them all, so **the player always appears next to a village with a shop and a smithy**.

A new zone goes in `zones` with its `role` and `share`. The details of today's content are in
[SETTLEMENT-ZONES.md](../../../../docs/SETTLEMENT-ZONES.md).

## Public API

### `catalog.rs`

#### Functions and methods

- [`parse_settlements`](catalog.rs) — Parses and validates the settlement content against the entity catalog it places and the wfc catalog whose families and weights its zones rewrite. A key that names neither a blueprint nor a family is a load error, not a rule that never applies.
  - Signature: `pub fn parse_settlements( json: &str, entities: &EntityCatalog, wfc: &WfcCatalog, ) -> Result<SettlementCatalog, SettlementError> {`

- [`multiplier`](catalog.rs) — The multiplier for the blueprint at `index` in the entity catalogue this was parsed with.
  - Signature: `pub fn multiplier(&self, index: usize) -> f64 {`

- [`lot`](catalog.rs) — The weight the lots of this zone give the blueprint at `index`; `0` never raises it.
  - Signature: `pub fn lot(&self, index: usize) -> f64 {`

- [`SettlementCatalog::plot`](catalog.rs) — The weight with which the free columns of a 2×2 plot dress themselves with the blueprint at `index`.
  - Signature: `pub fn plot(&self, index: usize) -> f64 {`

#### Constants

- [`SETTLEMENTS_SCHEMA_VERSION`](catalog.rs) — The schema version of the settlement content this validator accepts.
  - Declaration: `pub const SETTLEMENTS_SCHEMA_VERSION: u32 = 2;`

#### Types

- [`SettlementCatalog`](catalog.rs) — The validated content: the engine's configuration, the profile of the wild, the vegetation rules and the zones in file order, the same order as `config.zones`.
  - Declaration: `pub struct SettlementCatalog { pub schema_version: u32, pub config: SettlementConfig, pub wilderness: ZoneProfile, pub greens: GreensRules, pub zones: Vec<SettlementZone>, }`

- [`SettlementZone`](catalog.rs) — The id of a zone and what it grows. Its role, its share and whether it is uniform are in `config.zones`, at the same place.
  - Declaration: `pub struct SettlementZone { pub id: String, pub profile: ZoneProfile, }`

- [`ZoneProfile`](catalog.rs) — What a zone grows: a multiplier per blueprint over its wfc weight, the weight of each building on its lots (both resolved when parsing; a family key expands to its members and a blueprint one wins over its family) and `greens`.
  - Declaration: `pub struct ZoneProfile { pub greens: f64, multipliers: Vec<f64>, lots: Vec<f64>, }`

- [`GreensRules`](catalog.rs) — How a village's vegetation clusters around what already stands: `spacing`, `tight`, the `near`–`far` range, `front` and the `patio` of each building.
  - Declaration: `pub struct GreensRules { pub spacing: f64, pub tight: f64, pub near: f64, pub far: f64, pub front: i32, pub patio: PatioRules, }`

- [`PatioRules`](catalog.rs) — The cluster each building hangs from its back side: `chance`, `min`–`max` plants, `reach` and `grove_chance`.
  - Declaration: `pub struct PatioRules { pub chance: f64, pub min: u32, pub max: u32, pub reach: i32, pub grove_chance: f64, }`

- [`SettlementError`](catalog.rs) — Everything the content can declare wrong: unreadable JSON (an unknown role included), another schema, empty or repeated ids, a must that is no entity, `greens`, `default` or weights not finite or negative, incoherent vegetation or yard rules, keys that name neither a blueprint nor a family, and `Unlayable`, with what the engine says of the layout, the roles and the shares.
  - Declaration: `pub enum SettlementError { ... }`

### `field.rs`

#### Functions and methods

- [`new`](field.rs) — Builds the settlement field for `catalog` in the world of `seed`.
  - Signature: `pub fn new(seed: u64, catalog: &SettlementCatalog) -> Self {`

- [`on_ground`](field.rs) — The same field laid over the terrain `generator` raises: a block whose corners or centre are not dry land (grass or earth) is trimmed, and a site whose central block is not hosts no village. It only takes away; it never moves a village it keeps.
  - Signature: `pub fn on_ground(mut self, generator: TerrainGenerator) -> Self {`

- [`catalog`](field.rs) — The content this field was built from.
  - Signature: `pub fn catalog(&self) -> &SettlementCatalog {`

- [`zone_id_at`](field.rs) — The id of the zone owning column `(x, y)`, or `None` out in the wild.
  - Signature: `pub fn zone_id_at(&self, x: i32, y: i32) -> Option<&str> {`

- [`profile_at`](field.rs) — What grows on column `(x, y)`: its zone's profile, or the wilderness profile outside.
  - Signature: `pub fn profile_at(&self, x: i32, y: i32) -> &ZoneProfile {`

- [`profile_of`](field.rs) — What an already resolved zone grows; `None` is the wilderness outside every settlement.
  - Signature: `pub fn profile_of(&self, zone: Option<usize>) -> &ZoneProfile {`

- [`greens_of`](field.rs) — How thickly an already resolved zone grows its greenery; `0` plants none.
  - Signature: `pub fn greens_of(&self, zone: Option<usize>) -> f64 {`

- [`greens_spacing`](field.rs) — The gap the vegetation of `zone` keeps at `distance` columns from the nearest building, interpolated between `tight` and `spacing` and divided by the zone's density; `None` when the zone plants nothing.
  - Signature: `pub fn greens_spacing(&self, zone: Option<usize>, distance: f64) -> Option<f64> {`

#### Types

- [`WorldSettlements`](field.rs) — The engine's settlements of a world with the content that grows on them. Immutable and rebuilt from the seed; its clones, the ones the placement threads take, share the villages already worked out.
  - Declaration: `pub struct WorldSettlements { laid: engine::WorldSettlements, catalog: Arc<SettlementCatalog>, }`
