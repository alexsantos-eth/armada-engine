# Entities

This domain defines blueprints, entity instances, their validation rules and their deterministic placement on the terrain. It gathers the invariants that make an entity valid before a client draws it.

Blueprints are persistent data contracts and must keep their serialisation compatible. Validation is concentrated here so that importers, generation and editing share the same rules.

It holds no sprites, scene nodes or visual effects. Looks and rendering are solved in the asset and client domains.


**Ship at the spawn (`crash_site.rs`).** `crashed_ship` (2×2) does not come out of the WFC (weight 0, which the validator admits): the first step of `PlacementPass` lays it behind the spawn, with the ideal anchor at (-9,-3) and always `KEEPS_OFF` (4) columns or more from the player, so that its buttons do not show on landing (nose towards them; `spawn_centre(settlements)`: 4 columns inside the end of a road of the village nearest the origin, `WorldSettlements::spawn_gate`, for any seed; `SPAWN_CENTRE` only when there is no village within 3 rings of sites), on the first dry ground (grass, sand or earth) on a single level where it fits without covering that column, searching up to 6 columns around the ideal anchor. Only the chunk that holds the ideal anchor decides, so it never comes out twice. `raise_crashed_ship` is the API. There is no loose debris around. The ship is neither gathered nor destroyed (no rule in `items.json`); its pieces `ship_wing` and `ship_engine` stay in the kit for later.

**Lots with an owner.** A lot with `Lot::must` tries that blueprint first (`lots.rs`); if it does not fit, it goes on with those of its zone.

**2×2 decoration without collision.** `pebble_field`, `stone_garden`, `grass_meadow`, `grass_dry`, `flower_meadow` and `leaf_litter` are `length 2 × width 2` blueprints with collision `[0, 0, 0, 0]`: they break the one-tile grid to give pebbles, grass, flowers and fallen leaves that can be walked on. They come out of the WFC with small weights (`wfc.json`), the flat ones are drawn with `drawUnderPlayer` and the grass ones sway with `sway`. Their sprite comes from `vox_models.py`; test scene `lib/scenes/pr-decor-2x2.json`.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

`EntityPlacement` includes `road_access` (serialised as `roadAccess`): when `true`, the instance asks for an entrance to the road network that `world` lays after the placement pass. When missing it is `false`, which keeps the catalog compatible. It also includes `additional_surfaces` (serialised as `additionalSurfaces`): the surfaces the anchor tile may stand on besides `surfaces[0]`; the rest of the footprint keeps its required surfaces. It is how a blueprint reaches the blocks the placement pass never sees (roads are laid later; the `decor` pass, after the roads, scatters the `additionalSurfaces` of blueprints without collision —the stones— over the freshly carved chunk). When missing it is an empty list, which keeps the catalog compatible. Only rocks without collision (`rock_small*`) include `path`: the others stay beside the road, and sand rocks (`rock_sand*`) only come up on sand.

### `entity.rs`

#### Functions and methods

- [`create_entity_id`](entity.rs) — Builds the default id of an entity spawned with its anchor at `(x, y)`.
  - Signature: `pub fn create_entity_id(type_: &str, x: i32, y: i32) -> String {`

- [`new`](entity.rs) — Creates a standing entity anchored at `(x, y)` on `elevation`, from a validated blueprint.
  - Signature: `pub fn new(x: i32, y: i32, blueprint: &EntityBlueprint, elevation: i32) -> Self {`

- [`restore`](entity.rs) — Restores a saved instance of `blueprint`.
  - Signature: `pub fn restore( x: i32, y: i32, blueprint: &EntityBlueprint, elevation: i32, id: String, color_variant: Option<u32>, metadata: serde_json::Value, ) -> Self {`

- [`built`](entity.rs), [`is_built`](entity.rs) — Marks the instance as raised by the player (it goes in its metadata, so it is saved), and whether it is.

- [`x`](entity.rs) — World column the instance is anchored at.
  - Signature: `pub fn x(&self) -> i32 {`

- [`y`](entity.rs) — World row the instance is anchored at.
  - Signature: `pub fn y(&self) -> i32 {`

- [`id`](entity.rs) — Stable id of the instance.
  - Signature: `pub fn id(&self) -> &str {`

- [`type_`](entity.rs) — Id of the blueprint it comes from.
  - Signature: `pub fn type_(&self) -> &str {`

- [`walkable`](entity.rs) — Whether the blueprint lets its footprint be walked on.
  - Signature: `pub fn walkable(&self) -> bool {`

- [`elevation`](entity.rs) — Terrain level it sits on.
  - Signature: `pub fn elevation(&self) -> i32 {`

- [`height`](entity.rs) — Height of the instance in blocks.
  - Signature: `pub fn height(&self) -> i32 {`

- [`length`](entity.rs) — Length of the footprint in blocks.
  - Signature: `pub fn length(&self) -> i32 {`

- [`width`](entity.rs) — Rows of the footprint across the axis (`1` = a single row); they grow towards `+y` with the `x` axis and towards `+x` with the `y` axis.
  - Signature: `pub fn width(&self) -> i32 {`

- [`size`](entity.rs) — Cells the footprint covers along grid `x` and along grid `y`.
  - Signature: `pub fn size(&self) -> (i32, i32) {`

- [`strips_from_left`](entity.rs) — Whether the entity's drawing is cut into strips from left to right across the screen.
  - Signature: `pub fn strips_from_left(&self) -> bool {`

- [`length_axis`](entity.rs) — Axis along which `length` is measured (`None` = one tile).
  - Signature: `pub fn length_axis(&self) -> Option<EntityLengthAxis> {`

- [`road_access`](entity.rs) — Whether this entity needs a generated road entrance.
  - Signature: `pub fn road_access(&self) -> bool {`

- [`texture_source`](entity.rs) — Atlas sprite (logical path) that stands for it.
  - Signature: `pub fn texture_source(&self) -> &str {`

- [`color_variant`](entity.rs) — Tint chosen for this instance (`None` = the blueprint's).
  - Signature: `pub fn color_variant(&self) -> Option<u32> {`

- [`fire`](entity.rs) — Whether the entity is a fire the client animates with flames, sparks and smoke.
  - Signature: `pub fn fire(&self) -> bool {`
- [`sway`](entity.rs) — The blueprint's wind sway settings (`None` = rigid).
  - Signature: `pub fn sway(&self) -> Option<&EntitySway> {`

- [`reflection_source`](entity.rs) — Its own reflection sprite (`None` = the one derived from the sprite).
  - Signature: `pub fn reflection_source(&self) -> Option<&str> {`

- [`metadata`](entity.rs) — The instance's game data (opaque to the engine).
  - Signature: `pub fn metadata(&self) -> &serde_json::Value {`

- [`collision_at`](entity.rs) — Side of the square, centred on column `(x, y)`, in which the entity blocks movement. With `width > 1`, `collision` carries one value per tile along the axis (repeated on every row) or one per tile of the whole footprint, row by row from the anchor's.
  - Signature: `pub fn collision_at(&self, x: i32, y: i32) -> f64 {`

- [`get_entity_footprint`](entity.rs) — Columns covered by a one-row footprint of `length` blocks anchored at `anchor`, along `axis`.
  - Signature: `pub fn get_entity_footprint( anchor: WorldCoord, length: i32, axis: EntityLengthAxis, ) -> Vec<WorldCoord> {`

- [`get_area_footprint`](entity.rs) — Columns of a footprint of `length` blocks along the axis and `width` rows across, anchored at `anchor`, row by row (the anchor's first).
  - Signature: `pub fn get_area_footprint( anchor: WorldCoord, length: i32, width: i32, axis: EntityLengthAxis, ) -> Vec<WorldCoord> {`

- [`get_shape_footprint`](entity.rs) — Columns a `shape` covers when anchored at `anchor`.
  - Signature: `pub fn get_shape_footprint(anchor: WorldCoord, shape: &EntityShape) -> Vec<WorldCoord> {`

- [`strip_count`](entity.rs) — Strips a footprint of `size` cells along grid `x` and `y` is drawn in: one per screen column its cells cover.
  - Signature: `pub fn strip_count(size: (i32, i32)) -> i32 {`

- [`strip_origin`](entity.rs) — The tile (offset from the anchor) in whose screen column the first strip starts.
  - Signature: `pub fn strip_origin(size: (i32, i32), from_left: bool) -> (i32, i32) {`

- [`strip_cells`](entity.rs) — Every tile of the footprint (offsets from the anchor) in the screen column of strip `index`, from the nearest to the camera to the farthest; the column's drawing is cut where they meet.
  - Signature: `pub fn strip_cells(size: (i32, i32), from_left: bool, index: i32) -> Vec<(i32, i32)> {`

- [`strip_cell`](entity.rs) — The tile (offset from the anchor) that gives strip `index` its depth key: the farthest of its column, so what is inside the footprint is drawn over the strips at its height or in front, and what is outside sorts against the whole footprint.
  - Signature: `pub fn strip_cell(size: (i32, i32), from_left: bool, index: i32) -> (i32, i32) {`

- [`get_entity_footprint_for`](entity.rs) — Columns covered by an entity.
  - Signature: `pub fn get_entity_footprint_for(entity: &Entity) -> Vec<WorldCoord> {`
- [`Entity::draw_under_player`](entity.rs) — Whether the sprite is ground decor, always drawn under the player.
  - Signature: `pub fn draw_under_player(&self) -> bool {`
- [`Entity::effect`](entity.rs) — What the client animates over the sprite: flames, a lantern, flies, steam or leaves.
  - Signature: `pub fn effect(&self) -> Option<EntityEffect> {`
- [`Entity::light`](entity.rs) — How strongly it lights its surroundings, as a share of a campfire's.
  - Signature: `pub fn light(&self) -> f64 {`
- [`Entity::collision_centre`](entity.rs) — Where the collision square of footprint column `(x, y)` is centred, when it is not the column's own middle.
  - Signature: `pub fn collision_centre(&self, x: i32, y: i32) -> Option<GridPoint> {`
- [`Entity::collision_squares`](entity.rs), [`CollisionSquare`](entity.rs), [`EntityShape::arms`](blueprint.rs), [`CollisionArm`](blueprint.rs) — The squares that close the way in a column. `arms` (`px`, `mx`, `py`, `my`) stretches the collision to those sides of its tile with the same thickness: a fence (0.3) or a wall (0.45) close lengthwise without filling the block. Only for one-tile footprints.

#### Constants

- [`MAX_LIGHT`](entity.rs) — The most an entity's light can be raised to, as a share of a campfire's.
  - Declaration: `pub const MAX_LIGHT: f64 = 7.0;`

### `decor.rs`

#### Functions and methods

- [`place_decor`](decor.rs) — Places the blueprints without collision on their `additionalSurfaces`, over the columns as they are after carving the roads: it skips any column already occupied and rolls from its own deterministic stream, so stones go on the road without repeating or overlapping what stands. It is applied after `connect_roads_into`, on the carved columns.
  - Signature: `pub fn place_decor( columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, ) -> Vec<Entity> {`

#### Internal constants

- [`DECOR_DENSITY`](decor.rs) — Columns per instance of one blueprint, on average, on the additional surfaces.

### `greenery.rs`

#### Functions and methods

- [`plant_greens`](greenery.rs) — Sows the vegetation of the village zones that cover `columns`: first each building's yard, then the blue scatter of the free ground, and returns what grew in planting order. Without biomes nothing grows, because species come from the biome underneath.
  - Signature: `pub fn plant_greens( columns: &[TerrainColumn], catalog: &EntityCatalog, standing: &[Entity], placed: &mut SpatialIndex<Entity>, content: GreensContent<'_>, ) -> Vec<Entity> {`

#### Types

- [`GreensContent`](greenery.rs) — What the pass reads besides the terrain: the settlements whose zones say where and how much grows, the biomes the species come from and the seed of its rolls.
  - Declaration: `pub struct GreensContent<'a> { pub settlements: &'a WorldSettlements, pub biomes: Option<&'a WorldBiomes>, pub seed: u64, }`

### `lots.rs`

#### Functions and methods

- [`raise_lots`](lots.rs) — Raises a building (or a grove or decoration in a park) on every village lot whose back tile falls in `columns`, and dresses the free tiles of the 2×2 lots with the content's `plot`; a block raises no more than `MAX_SHOPS_PER_BLOCK` (2) shops. The building is chosen by the `lots` weights of its zone, with a single choice per block when the zone is `uniform`; when the chosen one does not fit (surface, level change, occupied tiles or the edge of the chunk) it gives way to the next until they run out. It runs after the biome pass and before the WFC, and returns the buildings in lot order.
  - Signature: `pub fn raise_lots( columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, content: LotsContent<'_>, ) -> Vec<Entity> {`

#### Types

- [`LotsContent`](lots.rs) — What the pass reads besides the terrain: the settlements whose grid lays the lots out and the seed of its rolls.
  - Declaration: `pub struct LotsContent<'a> { pub settlements: &'a WorldSettlements, pub seed: u64, }`

#### Constants

- [`MAX_SHOPS_PER_BLOCK`](lots.rs) — Most shops a block raises, however many of its lots a market zone offers them.
  - Declaration: `pub const MAX_SHOPS_PER_BLOCK: usize = 2;`

### `placement.rs`

#### Functions and methods

- [`new`](placement.rs) — Indexes `columns` and samples biome, formation and settlement zone once per column.
  - Signature: `pub fn new(columns: &'a CellMap<TerrainColumn>, placed: &'a mut SpatialIndex<Entity>) -> Self {`

- [`column`](placement.rs) — Reference to the column `(x, y)` of the original `columns`, or `None` outside the chunk.
  - Signature: `pub fn column(&self, x: i32, y: i32) -> Option<&TerrainColumn> {`

- [`is_taken`](placement.rs) — Whether `(x, y)` is already claimed by a placed footprint.
  - Signature: `pub fn is_taken(&self, x: i32, y: i32) -> bool {`

- [`PlacementContent`](placement.rs) — The placement content of the pass: the world's biomes, the wfc catalog of the rest, the settlements whose semantic zones rewrite what grows in each column and the seed of its rolls. Without settlements, the world grows without zones and each column reads the weights and the tree coverage as written.
  - Declaration: `pub struct PlacementContent<'a> { pub biomes: Option<&'a WorldBiomes>, pub wfc: Option<&'a WfcCatalog>, pub settlements: Option<&'a WorldSettlements>, pub seed: u64, }`

- [`place_entities_with_content`](placement.rs) — Places entities over `columns`: the biome pass first, then a building on each village lot (`lots::raise_lots`), the wfc solver after that for everything no biome claims, and the village vegetation last, all over the same spatial index so that nothing overlaps. Without a wfc catalog, it is the biome pass over the shared index.
  - Signature: `pub fn place_entities_with_content( columns: &[TerrainColumn], catalog: &EntityCatalog, rules: PlacementRules, content: PlacementContent<'_>, ) -> PlacementResult {`

- [`placement_by_hand`](placement.rs) — Validates an instance anchored on a tile over some columns, with what is already placed: what an editor asks before putting an entity by hand. It applies surfaces, a single level under the footprint and occupation, but **not** the separation between instances of the same kind, which is a rule of generated placement.
  - Signature: `pub fn placement_by_hand( anchor: WorldCoord, blueprint: &EntityBlueprint, columns: &[TerrainColumn], placed: &[Entity], ) -> Option<Placement> {`
  - With settlements the order is different inside a village: the biome pass skips every column a settlement covers (its forests belong to the open field), the wfc solver raises the buildings with the zone's multipliers, and last `greenery::plant_greens` plants the village's vegetation over what has just been left standing. Outside every village nothing changes.
- [`PlacementPass::is_done`](placement.rs) — Whether every pass has run.
  - Signature: `pub fn is_done(&self) -> bool {`
- [`PlacementPass::advance`](placement.rs) — Does the next unit of work with the same inputs `new` was given; returns whether the pass is done.
  - Signature: `pub fn advance( &mut self, columns: &[TerrainColumn], catalog: &EntityCatalog, rules: PlacementRules, content: PlacementContent<'_>, ) -> bool {`
- [`PlacementPass::finish`](placement.rs) — The finished placement; call once [`is_done`](Self::is_done).
  - Signature: `pub fn finish(self) -> PlacementResult {`

### `wfc.rs`

#### Functions and methods

- [`weight_of`](wfc.rs) — The weight of `blueprint`, or `0.0` when the content does not list it (it never grows).
  - Signature: `pub fn weight_of(&self, blueprint: &str) -> f64 {`

- [`parse_wfc`](wfc.rs) — Parses and validates the wfc content against the entity catalog it references, and against the biomes (when given) to require a weight for each blueprint no biome claims.
  - Signature: `pub fn parse_wfc( json: &str, entities: &EntityCatalog, biomes: Option<&crate::biomes::catalog::BiomeCatalog>, ) -> Result<WfcCatalog, WfcError> {`

- [`claimed_by_biomes`](wfc.rs) — Which blueprints the biomes already claim, in catalog order.
  - Signature: `pub fn claimed_by_biomes( entities: &EntityCatalog, biomes: Option<&crate::biomes::field::WorldBiomes>, ) -> Vec<bool> {`

- [`solve_chunk`](wfc.rs) — Resolves the chunk and returns the entities it grows, in column order. The solver works per chunk and does not ask the neighbours: each possibility is checked against the terrain, so a chunk comes out the same with or without its neighbours; leaving a tile empty is always possible, so the mosaic never reaches a contradiction. On reaching the `maxPerChunk` limit of a blueprint or family, its possibilities stop growing in the rest of the chunk.
  - Signature: `pub fn solve_chunk( columns: &[TerrainColumn], catalog: &EntityCatalog, content: WfcContent<'_>, claimed: &[bool], placed: &mut SpatialIndex<Entity>, ) -> Vec<Entity> {`
  - A blueprint's weight in a column is the catalog's times the multiplier of the zone that covers it: a `0` takes it out of that column's possibilities, so buildings only grow where their zone admits them.

- [`WfcContent::new`](wfc.rs) — The content of a world without settlements: the catalogue's weights, as written.
  - Signature: `pub fn new(wfc: &'a WfcCatalog, seed: u64) -> Self {`

- [`WfcContent::in_settlements`](wfc.rs) — The same content, with the settlement field whose zones reshape the weights.
  - Signature: `pub fn in_settlements(mut self, settlements: Option<&'a WorldSettlements>) -> Self {`
- [`WfcSolve::is_done`](wfc.rs) — Whether the solve has finished.
  - Signature: `pub fn is_done(&self) -> bool {`
- [`WfcSolve::advance`](wfc.rs) — Does the next unit of work with the inputs `new` was given; returns whether the solve is done.
  - Signature: `pub fn advance( &mut self, columns: &[TerrainColumn], catalog: &EntityCatalog, content: WfcContent<'_>, claimed: &[bool], ) -> bool {`
- [`WfcSolve::finish`](wfc.rs) — The entities the solve grew, in column order, standing in `placed`.
  - Signature: `pub fn finish( self, columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, ) -> Vec<Entity> {`

#### Constants

- [`WFC_SCHEMA_VERSION`](wfc.rs) — The schema version of the wfc content this validator accepts.
  - Declaration: `pub const WFC_SCHEMA_VERSION: u32 = 2;`

#### Types

- [`WfcContent`](wfc.rs) — What the solver reads besides the terrain: the weights, the settlement zones that reshape them per column.
  - Declaration: `pub struct WfcContent<'a> { pub wfc: &'a WfcCatalog, pub settlements: Option<&'a WorldSettlements>, pub seed: u64, }`

- [`WfcCatalog`](wfc.rs) — The validated wfc content: `emptyWeight` (how much "nothing grows here" weighs against a blueprint), the weights per blueprint, `families` (groups that share a limit: `mead_hall` joins `mead_hall_x`/`mead_hall_y`) and `maxPerChunk` (limit per chunk, indexed by family or blueprint id). Blueprints no biome claims must appear in `weights`, or they would silently be missing from the world.
  - Declaration: `pub struct WfcCatalog { pub schema_version: u32, pub empty_weight: f64, pub weights: HashMap<String, f64>, pub families: HashMap<String, Vec<String>>, pub max_per_chunk: HashMap<String, f64>, }`

- [`WfcError`](wfc.rs) — Everything the wfc content can declare wrong: unsupported schema, unreadable JSON, `emptyWeight` or weights not positive, a `blueprint` the entity catalog does not have, an unclaimed blueprint nobody weighs, limit keys that match nothing, limits under 1, empty families, blueprints repeated between families or families that clash with a blueprint.
  - Declaration: `pub enum WfcError { ... }`

### `validation.rs`

#### Functions and methods

- [`validate_catalog`](validation.rs) — Validates a complete catalog: schema version, unique ids and each blueprint (including `sway`: only on one-tile entities, `cut` in `(0, 1)`, `amplitude` and `period` finite and not negative).
  - Signature: `pub fn validate_catalog(catalog: &EntityCatalog) -> Result<(), CatalogError> {`

#### Constants

- [`CATALOG_SCHEMA_VERSION`](validation.rs) — The catalog schema this validator accepts.
  - Declaration: `pub const CATALOG_SCHEMA_VERSION: u32 = 1;`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `entity.rs`

#### Internal functions

- [`eq`](entity.rs) — Equality by `data.id` (the instance's identity).
  - Signature: `fn eq(&self, other: &Self) -> bool {`

- [`hash`](entity.rs) — Hash by `data.id`, consistent with `eq`.
  - Signature: `fn hash<H: std::hash::Hasher>(&self, state: &mut H) {`

### `greenery.rs`

#### Internal functions

- [`ChunkCells`](greenery.rs) — The chunk's columns and the zone each one resolved to, looked up by cell; the yard reads from here instead of resolving the village again per column.

- [`distance`](greenery.rs) — The distance from `at` to the nearest building cell, or `f64::INFINITY` with none.
  - Signature: `fn distance(&self, at: WorldCoord) -> f64 {`

- [`is_blocked`](greenery.rs) — Whether `at` stands in the clearing kept in front of a façade.
  - Signature: `fn is_blocked(&self, at: WorldCoord) -> bool {`

- [`standing_of`](greenery.rs) — The cells the chunk's buildings take and the clearing in front of each facade; as height on screen goes down when `x + y` grows, the facade looks towards the columns of lower `x` and lower `y`.
  - Signature: `fn standing_of(entities: &[Entity], catalog: &EntityCatalog, front: i32) -> Standing {`

- [`blueprint_of`](greenery.rs) — The blueprint of `id` in `catalog`.
  - Signature: `fn blueprint_of<'a>(catalog: &'a EntityCatalog, id: &str) -> Option<&'a EntityBlueprint> {`

- [`species_at`](greenery.rs) — The species the biome beneath `at` grows there, weighted as the biome declares them.
  - Signature: `fn species_at( biomes: &WorldBiomes, catalog: &EntityCatalog, streams: &Streams, at: WorldCoord, ) -> Option<String> {`

- [`plant`](greenery.rs) — Plants one blueprint anchored on `at`, when the terrain and what already stands allow it.
  - Signature: `fn plant( at: WorldCoord, blueprint: &EntityBlueprint, columns: &CellMap<TerrainColumn>, placed: &mut SpatialIndex<Entity>, ) -> Option<Entity> {`

- [`patio_spots`](greenery.rs) — The columns a building's patio may use, from the cell behind it outwards.
  - Signature: `fn patio_spots(entity: &Entity, blueprint: &EntityBlueprint, reach: i32) -> Vec<WorldCoord> {`

- [`plant_patios`](greenery.rs) — Plants the patio of every building of the chunk, back side first.
  - Signature: `fn plant_patios( entities: &[Entity], catalog: &EntityCatalog, columns: &CellMap<TerrainColumn>, placed: &mut SpatialIndex<Entity>, content: GreensContent<'_>, streams: &Streams, grown: &mut Vec<Entity>, ) {`

- [`grove_blueprint`](greenery.rs) — The grove blueprint to try at `at`, on whichever axis the roll picks.
  - Signature: `fn grove_blueprint(catalog: &EntityCatalog, at: WorldCoord, streams: &Streams) -> Option<String> {`

- [`area_of`](greenery.rs) — The rectangle `columns` cover, or `None` when there are none.
  - Signature: `fn area_of(columns: &[TerrainColumn]) -> Option<WorldRect> {`

#### Internal constants

- [`PATIO_LABEL`](greenery.rs) — Label for the stream that rolls each building's patio.
  - Declaration: `const PATIO_LABEL: &str = "greens-patio";`

- [`SPECIES_LABEL`](greenery.rs) — Label for the stream that picks which species a plant is.
  - Declaration: `const SPECIES_LABEL: &str = "greens-species";`

- [`SCATTER_LABEL`](greenery.rs) — Label for the blue-noise scatter of the open green ground.
  - Declaration: `const SCATTER_LABEL: &str = "greens-scatter";`

### `lots.rs`

- [`area_of`](lots.rs) — The rectangle `columns` cover, or `None` when there are none.
- [`LOT_LABEL`](lots.rs) — Label for the stream that picks the building every lot raises.
- [`RETRY_STRIDE`](lots.rs) — Step between the lattice rows one lot reads its retries from.

### `placement.rs`

#### Internal functions

- [`placement_roll`](placement.rs) — Deterministic roll for one blueprint at one column, used as its spawn chance.
  - Signature: `fn placement_roll(id: &str, x: i32, y: i32) -> u64 {`

- [`default`](placement.rs) — `Default` for `PlacementRules`: the default `gap`/`density`.
  - Signature: `fn default() -> Self {`

- [`find_placement`](placement.rs) — Validates one instance of `blueprint` anchored on `column`.
  - Signature: `fn find_placement( anchor: WorldCoord, blueprint: &EntityBlueprint, context: &mut PlacementContext, gap: i32, ) -> Option<Placement> {`

#### Internal constants

- [`DEFAULT_GAP`](placement.rs) — Minimum free blocks between instances of the same entity when the catalog does not say otherwise.
  - Declaration: `const DEFAULT_GAP: i32 = 1;`

- [`DEFAULT_DENSITY`](placement.rs) — Columns per instance of one blueprint, on average.
  - Declaration: `const DEFAULT_DENSITY: u64 = 400;`

- [`OFFSET`](placement.rs) — Base seed (FNV-1a) of the hash of the placement roll.
  - Declaration: `const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;`

- [`PRIME`](placement.rs) — Prime of the FNV-1a hash.
  - Declaration: `const PRIME: u64 = 0x1000_0000_01b3;`

### `validation.rs`

#### Internal functions

- [`fmt`](validation.rs) — Formats the error for `std::fmt::Display`.
  - Signature: `fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {`

- [`validate_blueprint`](validation.rs) — Validates a single blueprint.
  - Signature: `fn validate_blueprint(blueprint: &EntityBlueprint) -> Result<(), CatalogError> {`

`EntityPlacement` also includes `excluded_surfaces` (serialised as `excludedSurfaces`): surfaces the blueprint is never placed on, even when `surfaces` or `additionalSurfaces` admit them; grass and bushes exclude `stairs`. Apart from the blueprint, `TerrainMaterial::bears_entities` is the terrain's rule: stairs hold no object, and `find_placement`, the wfc solver and the editor apply it to every tile of the footprint. Since roads and stairs are carved after placing, `evict_unsupported` (`eviction.rs`) removes the entities left on a tile that no longer holds them. And `by_hand` (serialised as `byHand`): only the player places it, so the `decor` pass never plants it even without collision (mines).

### `blueprint.rs`

- [`EntityEffect`](blueprint.rs) — What the client animates over a still sprite: flames (`Torch`, `Brazier`, `Pyre` on top of the brazier), lantern, candles, smoke, leaves, flies, geyser and the glow of a crystal (`Crystal`).

#### Functions and methods

- [`EntityShape::size`](blueprint.rs) — Cells the footprint covers along grid `x` and along grid `y`.
  - Signature: `pub fn size(&self) -> (i32, i32) {`
- [`EntityShape::cell_count`](blueprint.rs) — Cells of the whole footprint.
  - Signature: `pub fn cell_count(&self) -> usize {`
- [`EntityShape::offset_of`](blueprint.rs) — Where the cell at (`along`, `across`) of the footprint sits from the anchor, in grid cells.
  - Signature: `pub fn offset_of(&self, along: i32, across: i32) -> (i32, i32) {`
- [`EntityShape::slot_of`](blueprint.rs) — Which entry of a list per tile (`collision`, `surfaces`) matches the given tile.
  - Signature: `pub fn slot_of(&self, entries: usize, along: i32, across: i32) -> usize {`
- [`footprint_size`](blueprint.rs) — Cells along grid `x` and along grid `y` of a footprint of `length` by `width` cells.
  - Signature: `pub fn footprint_size(length: i32, width: i32, axis: EntityLengthAxis) -> (i32, i32) {`
- [`EntityPlacement::allows_on`](blueprint.rs) — Whether the entity may stand on `material`: the terrain must bear entities.
  - Signature: `pub fn allows_on(&self, material: TerrainMaterial) -> bool {`

### `crash_site.rs`

#### Functions and methods

- [`spawn_centre`](crash_site.rs) — The column the player spawns by in the world of `settlements`: the end of a road.
  - Signature: `pub fn spawn_centre(settlements: Option<&WorldSettlements>) -> WorldCoord {`
- [`raise_crashed_ship`](crash_site.rs) — Lays the wreck in `columns` if they hold the ideal anchor behind `spawn`, on the first level.
  - Signature: `pub fn raise_crashed_ship( columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, spawn: WorldCoord, ) -> Option<Entity> {`

#### Constants

- [`SPAWN_CENTRE`](crash_site.rs) — The column the player spawns by in a world with no settlement near its origin.
  - Declaration: `pub const SPAWN_CENTRE: WorldCoord = WorldCoord { x: -120, y: -72 };`
- [`CRASHED_SHIP`](crash_site.rs) — The blueprint of the wreck.
  - Declaration: `pub const CRASHED_SHIP: &str = "crashed_ship";`

### `eviction.rs`

#### Functions and methods

- [`evict_unsupported`](eviction.rs) — Removes from `entities` and `placed` every entity whose footprint now covers a column.
  - Signature: `pub fn evict_unsupported( columns: &[TerrainColumn], entities: &mut Vec<Entity>, placed: &mut SpatialIndex<Entity>, ) -> usize {`

### `signposts.rs`

#### Functions and methods

- [`signpost_id`](signposts.rs) — The blueprint whose arrow points along the step `toward`.
  - Signature: `pub fn signpost_id(toward: WorldCoord) -> &'static str {`
- [`raise_signposts`](signposts.rs) — Raises the signposts of `settlements` that stand in `columns`; one that does not fit.
  - Signature: `pub fn raise_signposts( columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, settlements: &WorldSettlements, ) -> Vec<Entity> {`
