# Settlements

This domain decides **where there is a village, how it is cut into blocks and streets, and what each column inside it means**. It is the layer between the terrain and the WFC: without it the solver would spread buildings all over the world with one global weight.

The field is a pure function of the seed and the absolute coordinates: it is not saved to disk, it is computed again on load, and a chunk comes out the same alone as next to its neighbours, because nothing it decides depends on the order of discovery. That is why a street crosses from one chunk to another without breaks.

Candidate sites sit on a grid of `spacing` columns; each one hosts a village with probability `chance`. The village is a **grid** of `cols × rows` square blocks (`layout.blocks`, of side `layout.block`) separated by streets of `layout.street` columns, shifted within its cell without leaving it: the content requires `spacing` to be larger than the widest village with its margins (`LayoutRules::max_extent`), so each column only asks the site of its own cell.

Each zone plays a **role** (`ZoneRole`): the middle block is `Center`; the rest are shared out between the `Residential` and `Park` zones by their `share`, but the blocks on the camera's side (row or column 0, low `x`/`y`) are a park with probability `frontPark`; each corner of a grid of 3×3 or more is trimmed with probability `trim` and becomes `Edge`. Streets (`Street`) surround every standing block, an `Edge` strip of `layout.edge` columns surrounds the grid, and each side opens an inner street that goes on for `layout.exit` columns towards the field. So the village is visited from the front and never closes the player in.

Not every block is square: `layout.shapes` hands out blocks with a corner of half a side trimmed (`BlockShape::Notched`), with a row of one side trimmed (`Shrunk`), joined with their `+x` or `+y` neighbour swallowing the street between them (`MergedX`, `MergedY`; the neighbour takes its zone and stays square) or split by an alley that joins the streets on both sides (`Split`). What is trimmed becomes street, and the central square is always square.

With a zone of role `Verge` (optional and unique), every block tile whose `+x` or `+y` neighbour is a street goes to that zone: it is what the camera sees in front of the street, and the content only lets low decoration grow there, so nothing tall covers whoever walks along the street.

A park has a lot on every tile of its zone of one colour of the chequerboard, so that it comes out dense. Each of the other blocks, the square included, has between `layout.lots.min` and `layout.lots.max` **lots** of 2×2 tiles (`Lot::span`), on a grid of two from the block's corner and shuffled per block (`LayoutRules::slots` is the most a square block takes): each lot touches a street and the building stands at the back, with the rest of the lot dressed with fences, flowers and so on (`plot`). With `layout.innerLots`, a residential block keeps filling inwards when it runs out of lots along the street, while the square and the other roles keep only the outline. The `lots` weights of each zone say what each lot raises (in a park, groves and decoration); a `uniform` zone picks a single kind per block, so some blocks are a whole market or a row of workshops. The `weights` still multiply the wfc weight of what the solver fills in around them.

The zone also says **how much village vegetation** grows in it (`greens`): inside a village the biome plants no tree, and the vegetation is planted by the pass of `iso::entities::greenery` with the content's `greens` rules.

With `on_ground` the field is laid over the world's terrain: a block without dry land under its corners or its centre is trimmed, and a site whose central block is not dry land hosts no village.

Streets measure `layout.street` columns (2 in the content): two blocks wide. At the end of each of the four exits there is a **signpost** (`Settlement::signposts`, `WorldSettlements::signposts_in`): a post by the road whose arrow points to the village; the direction comes from the geometry of the exit, without state in the world, and `iso::entities::raise_signposts` raises the matching blueprint `signpost_<px|mx|py|my>`.

This domain places nothing and does not change the terrain (it only asks it): it answers which zone covers a column, which columns are street and where the lots are. Paving is done by `iso::paths::pave` (with `streets_over`), houses are raised by `iso::entities::lots::raise_lots` (with `lots_in`), the wfc solver reads `profile_of` and the vegetation pass reads `greens_of` and `greens_spacing`.

**Buildings that are never missing (`musts`).** `data/settlements.json` names in `musts` the blueprints every village with room has at least once (today `market_stall` and `smithy`). When cutting the village, `grant_musts` gives each one the lot nearest the centre, outside the square, whose ground is level (`Lot::must`), and `iso::entities::lots` tries that blueprint before those of the weights. `spawn_gate` only picks villages that have them all (`Settlement::has_musts`) and searches up to `SPAWN_SITE_RINGS` rings of sites, so **the player always appears next to a village with a shop and a smithy**.


## Public API

### `catalog.rs`

#### Functions and methods

- [`parse_settlements`](catalog.rs) — Parses and validates the settlement content against the entity catalog it places and the wfc catalog whose families and weights its zones rewrite. A key that names neither a blueprint nor a family is a load error, not a rule that never applies.
  - Signature: `pub fn parse_settlements( json: &str, entities: &EntityCatalog, wfc: &WfcCatalog, ) -> Result<SettlementCatalog, SettlementError> {`

- [`multiplier`](catalog.rs) — The multiplier for the blueprint at `index` in the entity catalogue this was parsed with.
  - Signature: `pub fn multiplier(&self, index: usize) -> f64 {`

- [`lot`](catalog.rs) — The weight the lots of this zone give the blueprint at `index`; `0` never raises it.
  - Signature: `pub fn lot(&self, index: usize) -> f64 {`

- [`pitch`](catalog.rs) — Columns from one block to the next: a block and the street after it.
  - Signature: `pub fn pitch(&self) -> i32 {`

- [`margin`](catalog.rs) — Columns the settlement reaches past its outer streets: the wider of edge and exit.
  - Signature: `pub fn margin(&self) -> i32 {`

- [`max_extent`](catalog.rs) — Columns the widest settlement spans along one axis, margins included.
  - Signature: `pub fn max_extent(&self) -> i32 {`

- [`slots`](catalog.rs) — The plots a block may hold, as offsets of their low corner from the block's: 2×2 plots on a lattice of two.
  - Signature: `pub fn slots(&self) -> Vec<(i32, i32)> {`

- [`verge`](catalog.rs) — The index of the verge zone, when the content declares one.
  - Signature: `pub fn verge(&self) -> Option<usize> {`

- [`zone_of`](catalog.rs) — The index of the first zone playing `role`; validation keeps one of every role.
  - Signature: `pub fn zone_of(&self, role: ZoneRole) -> usize {`
- [`SettlementCatalog::plot`](catalog.rs) — The weight with which the free columns of a 2×2 plot dress themselves with the blueprint at `index`.
  - Signature: `pub fn plot(&self, index: usize) -> f64 {`

#### Constants

- [`SETTLEMENTS_SCHEMA_VERSION`](catalog.rs) — The schema version of the settlement content this validator accepts.
  - Declaration: `pub const SETTLEMENTS_SCHEMA_VERSION: u32 = 2;`

- [`ZoneRole::ALL`](catalog.rs) — Every role, in the order a catalogue is checked for them.
  - Declaration: `pub const ALL: [ZoneRole; 5]`

#### Types

- [`SettlementCatalog`](catalog.rs) — The validated content: `spacing`, `chance`, the grid's rules, the profile of the wild, the vegetation rules and the zones in file order.
  - Declaration: `pub struct SettlementCatalog { pub schema_version: u32, pub spacing: i32, pub chance: f64, pub layout: LayoutRules, pub wilderness: ZoneProfile, pub greens: GreensRules, pub musts: Vec<usize>, pub zones: Vec<SettlementZone>, }`

- [`LayoutRules`](catalog.rs) — How a village is cut: range of blocks per axis, side of a block, width of a street, edge strip, length of the exits, share of trimmed corners, share of front blocks that are a park and range of lots per block (never more than `slots`).
  - Declaration: `pub struct LayoutRules { pub blocks_min: i32, pub blocks_max: i32, pub block: i32, pub street: i32, pub edge: i32, pub exit: i32, pub trim: f64, pub front_park: f64, pub lots_min: u32, pub lots_max: u32, pub shapes: ShapeShares, }`

- [`ShapeShares`](catalog.rs) — What share of blocks loses a corner (`notch`), a row (`shrink`), joins its neighbour (`merge`) or is split by an alley (`split`); each in `[0, 1]` and together no more than one. Optional: without `shapes` every block is square.
  - Declaration: `pub struct ShapeShares { pub notch: f64, pub shrink: f64, pub merge: f64, pub split: f64, }`

- [`ZoneRole`](catalog.rs) — The part of the grid a zone covers: `Center`, `Residential`, `Park`, `Edge`, `Street` or `Verge` (optional). Centre, edge, street and verge are unique; residential and park admit several zones, which share the blocks out by `share`.
  - Declaration: `pub enum ZoneRole { Center, Residential, Park, Edge, Street, Verge }`

- [`SettlementZone`](catalog.rs) — A semantic zone: its id, its role, its `share` against the other residential and park zones, whether it is `uniform` (a single kind of building per block) and what it grows.
  - Declaration: `pub struct SettlementZone { pub id: String, pub role: ZoneRole, pub share: f64, pub uniform: bool, pub profile: ZoneProfile, }`

- [`ZoneProfile`](catalog.rs) — What a zone grows: a multiplier per blueprint over its wfc weight, the weight of each building on its lots (both resolved when parsing; a family key expands to its members and a blueprint one wins over its family) and `greens`.
  - Declaration: `pub struct ZoneProfile { pub greens: f64, multipliers: Vec<f64>, lots: Vec<f64>, }`

- [`GreensRules`](catalog.rs) — How a village's vegetation clusters around what already stands: `spacing`, `tight`, the `near`–`far` range, `front` and the `patio` of each building.
  - Declaration: `pub struct GreensRules { pub spacing: f64, pub tight: f64, pub near: f64, pub far: f64, pub front: i32, pub patio: PatioRules, }`

- [`PatioRules`](catalog.rs) — The cluster each building hangs from its back side: `chance`, `min`–`max` plants, `reach` and `grove_chance`.
  - Declaration: `pub struct PatioRules { pub chance: f64, pub min: u32, pub max: u32, pub reach: i32, pub grove_chance: f64, }`

- [`SettlementError`](catalog.rs) — Everything the content can declare wrong: unsupported schema, unreadable JSON (an unknown role included), a catalog without zones, empty or repeated ids, a role without a zone or a unique role repeated, `spacing` not positive, `chance` outside `(0, 1]`, an impossible grid (blocks under three columns, shapes with shares outside `[0, 1]` or adding up to more than one, empty streets, ranges the wrong way round, shares outside `[0, 1]`, more lots than edge tiles), a `spacing` that would let two villages overlap, `share`, `greens`, `default` or weights not finite or negative, incoherent vegetation or yard rules, and keys that name neither a blueprint nor a family.
  - Declaration: `pub enum SettlementError { ... }`

### `field.rs`

#### Functions and methods

- [`new`](field.rs) — Builds the settlement field for `catalog` in the world of `seed`, deriving one stream per decision (site, offset, size, trimming, front park, sharing out, lots and exits).
  - Signature: `pub fn new(seed: u64, catalog: &SettlementCatalog) -> Self {`

- [`on_ground`](field.rs) — The same field laid over the terrain `generator` raises: a block whose corners or centre are not dry land (grass or earth) is trimmed, and a site whose central block is not hosts no village. It only takes away; it never moves a village it keeps.
  - Signature: `pub fn on_ground(mut self, generator: TerrainGenerator) -> Self {`

- [`catalog`](field.rs) — The content this field was built from.
  - Signature: `pub fn catalog(&self) -> &SettlementCatalog {`

- [`settlement_at`](field.rs) — The village covering column `(x, y)`, or `None` in the open field. Each village stays inside its cell, so only the column's site is asked.
  - Signature: `pub fn settlement_at(&self, x: i32, y: i32) -> Option<Settlement> {`

- [`zone_at`](field.rs) — The index of the zone owning column `(x, y)`, or `None` when it lies outside the settlement.
  - Signature: `pub fn zone_at(&self, x: i32, y: i32) -> Option<usize> {`

- [`zone_id_at`](field.rs) — The id of the zone owning column `(x, y)`, or `None` out in the wild.
  - Signature: `pub fn zone_id_at(&self, x: i32, y: i32) -> Option<&str> {`

- [`zones_over`](field.rs) — The zone of every column of `coords`, in the same order, resolving each site once; the answer is that of `zone_at` column by column.
  - Signature: `pub fn zones_over(&self, coords: &[WorldCoord]) -> Vec<Option<usize>> {`

- [`streets_over`](field.rs) — Whether each column of `coords` is a street or an exit, in the same order.
  - Signature: `pub fn streets_over(&self, coords: &[WorldCoord]) -> Vec<bool> {`

- [`blocks_over`](field.rs) — Whether each column of `coords` falls in a standing block (square, residential, park or its verge): the bare earth the placement pass turns into grass before raising the lots.
  - Signature: `pub fn blocks_over(&self, coords: &[WorldCoord]) -> Vec<bool> {`

- [`lots_in`](field.rs) — Every lot whose anchor falls inside `area`, settlement by settlement in site order.
  - Signature: `pub fn lots_in(&self, area: WorldRect) -> Vec<Lot> {`

- [`profile_at`](field.rs) — What grows on column `(x, y)`: its zone's profile, or the wilderness profile outside.
  - Signature: `pub fn profile_at(&self, x: i32, y: i32) -> &ZoneProfile {`

- [`profile_of`](field.rs) — What an already resolved zone grows; `None` is the wilderness outside every settlement.
  - Signature: `pub fn profile_of(&self, zone: Option<usize>) -> &ZoneProfile {`

- [`greens_of`](field.rs) — How thickly an already resolved zone grows its greenery; `0` plants none.
  - Signature: `pub fn greens_of(&self, zone: Option<usize>) -> f64 {`

- [`greens_spacing`](field.rs) — The gap the vegetation of `zone` keeps at `distance` columns from the nearest building, interpolated between `tight` and `spacing` and divided by the zone's density; `None` when the zone plants nothing.
  - Signature: `pub fn greens_spacing(&self, zone: Option<usize>, distance: f64) -> Option<f64> {`

- [`cols`](field.rs) / [`rows`](field.rs) — The village's blocks along `x` and along `y`.
  - Signature: `pub fn cols(&self) -> i32 {` / `pub fn rows(&self) -> i32 {`

- [`bounds`](field.rs) — The grid with its outer streets, margins excluded.
  - Signature: `pub fn bounds(&self) -> WorldRect {`

- [`block_rect`](field.rs) — The columns of block `(i, j)`, streets excluded.
  - Signature: `pub fn block_rect(&self, i: i32, j: i32) -> WorldRect {`

- [`block_zone`](field.rs) — The zone dealt to block `(i, j)`, or `None` when it was trimmed or lies off the grid.
  - Signature: `pub fn block_zone(&self, i: i32, j: i32) -> Option<usize> {`

- [`block_shape`](field.rs) — The outline of block `(i, j)`; a block off the grid or trimmed away is square.
  - Signature: `pub fn block_shape(&self, i: i32, j: i32) -> BlockShape {`

- [`lots`](field.rs) — The building plots of this settlement, block by block.
  - Signature: `pub fn lots(&self) -> &[Lot] {`

- [`Settlement::zone_at`](field.rs) — The zone of the column inside this village: the block (or its verge, when it faces a street by `+x` or `+y`), the street around it, the exit or the edge strip; `None` outside.
  - Signature: `pub fn zone_at(&self, x: i32, y: i32) -> Option<usize> {`
- [`Settlement::gates`](field.rs) — The outer end of each road running out of the settlement, in the order west, east, north, south.
  - Signature: `pub fn gates(&self) -> [WorldCoord; 4] {`
- [`Settlement::signposts`](field.rs) — One signpost at the outer end of each road running out of the settlement, on the verge of the road.
  - Signature: `pub fn signposts(&self) -> Vec<Signpost> {`
- [`Settlement::is_widening`](field.rs) — Whether `(x, y)` is the column the main road takes from its verge: the one on its low `y` side.
  - Signature: `pub fn is_widening(&self, x: i32, y: i32) -> bool {`
- [`WorldSettlements::spawn_gate`](field.rs) — A column on a road of the settlement nearest the origin that has all it must, where a new player stands.
  - Signature: `pub fn spawn_gate(&self) -> Option<WorldCoord> {`
- [`WorldSettlements::widenings_over`](field.rs) — Whether each column of `coords` is a column the main road of its settlement takes from the verge beside it.
  - Signature: `pub fn widenings_over(&self, coords: &[WorldCoord]) -> Vec<bool> {`
- [`WorldSettlements::signposts_in`](field.rs) — Every signpost of the settlements whose sites touch `area`, kept when it stands inside it.
  - Signature: `pub fn signposts_in(&self, area: WorldRect) -> Vec<Signpost> {`

#### Types

- [`WorldSettlements`](field.rs) — The settlements of a world: the field that lays them down and the grid of each one. Shared, immutable and rebuilt from the seed. It remembers each site already resolved (`settlement_of_site`, `raise_site`) and shares it with its clones, the ones the placement threads take: raising a village looks at the terrain of all its blocks and is dear, and the light shafts, the animals, the lots and the signposts ask for the same one many times. Before remembering it, the shafts alone were a spike of 3 to 8 ms every 4 tiles walked.
  - Declaration: `pub struct WorldSettlements { catalog: SettlementCatalog, site: u64, ... }`

- [`Settlement`](field.rs) — One settlement of the world: a grid of square blocks cut by streets, each block dealt a zone.
  - Declaration: `pub struct Settlement { pub center: WorldCoord, origin: WorldCoord, cols: i32, rows: i32, ... }`

- [`BlockShape`](field.rs) — The outline of a block: `Square`, `Notched { high_x, high_y }`, `Shrunk { along_x, high }`, `MergedX`, `MergedY` or `Split { along_x }`.
  - Declaration: `pub enum BlockShape { Square, Notched { high_x: bool, high_y: bool }, Shrunk { along_x: bool, high: bool }, MergedX, MergedY, Split { along_x: bool } }`

- [`Lot`](field.rs) — A lot: the column the building stands on, the zone whose weights choose it and the low corner of its block, with which a `uniform` zone makes a single choice per block.
  - Declaration: `pub struct Lot { pub anchor: WorldCoord, pub zone: usize, pub block: WorldCoord, pub must: Option<usize>, }`
- [`Settlement::has_musts`](field.rs) — Whether a lot of its own is kept for each of `musts`.

#### Constants

- [`SPAWN_SITE_RINGS`](field.rs) — Rings of candidate sites around the origin that the spawn looks through for a settlement.
  - Declaration: `pub const SPAWN_SITE_RINGS: i32 = 3;`

### `network.rs`

#### Functions and methods

- [`WorldSettlements::roads_over`](network.rs) — Whether each column of `coords` lies on a road between sites, in the same order.
  - Signature: `pub fn roads_over(&self, coords: &[WorldCoord]) -> Vec<bool> {`
