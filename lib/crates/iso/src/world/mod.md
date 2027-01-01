# World

This domain handles the materialised chunks, streaming, the discovered terrain and the persistence of the world's state. It coordinates the map's long-lived data through types the simulation can save, load and query.

Changes of state must keep the chunk's invariants and clearly separate persistent state from derived state. Streaming is expressed as domain decisions and requests, without imposing how the data is obtained.

It does not access the file system, the network or a database. Save and load adapters implement those details outside this domain.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `chunk_manager.rs`

#### Functions and methods

- [`normalized`](chunk_manager.rs) — Clamps the radii so that they still grow outwards, whatever the caller asks for.
  - Signature: `pub fn normalized(self) -> Self {`

- [`new`](chunk_manager.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new(generator: TerrainGenerator, catalog: EntityCatalog) -> Self {`

- [`with_radii`](chunk_manager.rs) — Same as [`Self::new`] with streaming radii of the client's choosing.
  - Signature: `pub fn with_radii( generator: TerrainGenerator, catalog: EntityCatalog, radii: ChunkRadii, ) -> Self {`

- [`radii`](chunk_manager.rs) — The radii this streamer is using, already normalized.
  - Signature: `pub fn radii(&self) -> ChunkRadii {`

- [`set_biomes`](chunk_manager.rs) — Hands the manager the world's biomes. It is called once on start, before the first discovery; the entities of chunks already placed keep theirs until unloaded.
  - Signature: `pub fn set_biomes(&mut self, biomes: WorldBiomes) {`

- [`set_wfc`](chunk_manager.rs) — Hands the manager the wfc catalog of the other entities. It is called once on start, before the first discovery; chunks already placed keep theirs until unloaded.
  - Signature: `pub fn set_wfc(&mut self, wfc: WfcCatalog) {`

- [`set_settlements`](chunk_manager.rs) — Hands the manager the world's settlements, whose semantic zones decide what grows in each column. It is called once on start, before the first discovery; chunks already placed keep the zones they grew under.
  - Signature: `pub fn set_settlements(&mut self, settlements: WorldSettlements) {`

- [`settlements`](chunk_manager.rs) — The world's settlements, when the content shipped them.
  - Signature: `pub fn settlements(&self) -> Option<&WorldSettlements> {`

- [`biomes`](chunk_manager.rs) — The world's biomes, when the content brought them: views read them to dress or move what grows there (ground palette, sway strength) without keeping a copy of their own.
  - Signature: `pub fn biomes(&self) -> Option<&WorldBiomes> {`

- [`set_focus`](chunk_manager.rs) — Sets the focus chunks (normally around the camera/player). The streamer keeps the chunks.
  - Signature: `pub fn set_focus(&mut self, focus: Vec<ChunkCoord>) {`

- [`set_single_focus`](chunk_manager.rs) — Sets a single focus without allocating a new vector every rendered frame.
  - Signature: `pub fn set_single_focus(&mut self, focus: ChunkCoord) {`

- [`tick`](chunk_manager.rs) — Advances one frame: applies the results of the placement thread, and discovers, shows and hides chunks. The terrain is inserted synchronously; placing entities is a threaded job that lands a few frames later. With `set_placement_budget` (used by the web build, which has no threads) it runs in steps on the frame's thread, `ms_per_frame` of each `tick`, and `ensure_entities` does not wait: the chunk shows its entities a few frames later instead of blocking one.
  - Signature: `pub fn tick(&mut self) -> Vec<ChunkCoord> {`

- [`settle`](chunk_manager.rs) — Waits for every placement job in flight to end and applies them in the order they were created. [`Self::save_all`] and [`Self::unload_chunk`] use it so that the save carries freshly placed entities; it is kept public here in case some path of the client needs to guarantee it.
  - Signature: `pub fn settle(&mut self) {`

- [`terrain_chunk`](chunk_manager.rs) — Terrain columns of a discovered chunk, or `None` when it was never discovered.
  - Signature: `pub fn terrain_chunk(&self, coord: ChunkCoord) -> Option<&[crate::terrain::TerrainColumn]> {`

- [`column_at`](chunk_manager.rs) — Terrain column at an absolute world coordinate, or `None` when its chunk was never discovered.
  - Signature: `pub fn column_at(&self, x: i32, y: i32) -> Option<crate::terrain::TerrainColumn> {`

- [`is_discovered`](chunk_manager.rs) — Whether a chunk has been discovered.
  - Signature: `pub fn is_discovered(&self, coord: ChunkCoord) -> bool {`

- [`entities_chunk`](chunk_manager.rs) — Placed entities of a discovered chunk, or `None` when it was never discovered.
  - Signature: `pub fn entities_chunk(&self, coord: ChunkCoord) -> Option<&[Entity]> {`

- [`is_visible`](chunk_manager.rs) — Whether a chunk is part of the stream currently shown by the client.
  - Signature: `pub fn is_visible(&self, coord: ChunkCoord) -> bool {`

- [`save_chunk`](chunk_manager.rs) — Converts a discovered chunk into its saved form, storing terrain and entities.
  - Signature: `pub fn save_chunk(&self, coord: ChunkCoord) -> Option<crate::world::save::SavedChunk> {`

- [`save_all`](chunk_manager.rs) — Converts every discovered chunk into saved form.
  - Signature: `pub fn save_all(&self) -> Vec<crate::world::save::SavedChunk> {`

- [`load_from_save`](chunk_manager.rs) — Restores chunks from a save into this manager, bypassing generation.
  - Signature: `pub fn load_from_save(&mut self, save: &crate::world::save::WorldSave) -> Vec<String> {`

- [`visible_chunks`](chunk_manager.rs) — Visible chunk coordinates in stable order.
  - Signature: `pub fn visible_chunks(&self) -> Vec<ChunkCoord> {`

- [`discovered_count`](chunk_manager.rs) — Discovered chunk count (visible or not).
  - Signature: `pub fn discovered_count(&self) -> usize {`

- [`focus`](chunk_manager.rs) — Focus chunks in stable order.
  - Signature: `pub fn focus(&self) -> &[ChunkCoord] {`

- [`unload_candidates`](chunk_manager.rs) — Discovered chunks further than `CHUNK_KEEP_RADIUS` from every focus, nearest first.
  - Signature: `pub fn unload_candidates(&self) -> Vec<ChunkCoord> {`

- [`next_unload_candidate`](chunk_manager.rs) — The one chunk [`Self::unload_candidates`] would hand back first, without building the list.
  - Signature: `pub fn next_unload_candidate(&self) -> Option<ChunkCoord> {`

- [`catalog`](chunk_manager.rs) — The catalog this manager places from: what a maker offers to put down by hand.
  - Signature: `pub fn catalog(&self) -> &EntityCatalog {`

- [`load_columns`](chunk_manager.rs) — Injects a chunk's terrain without going through generation and without entities: the ground an editor starts from. It replaces whatever the chunk had.
  - Signature: `pub fn load_columns(&mut self, coord: ChunkCoord, columns: Vec<crate::terrain::TerrainColumn>) {`

- [`edit_column`](chunk_manager.rs) — Edits one materialized column, as [`TerrainWorld::edit_column`] does.
  - Signature: `pub fn edit_column( &mut self, coord: crate::grid::WorldCoord, elevation: i32, surface: crate::terrain::TerrainMaterial, ) -> Result<(), crate::world::EditError> {`

- [`put_entity`](chunk_manager.rs) — Puts `entity` on its own chunk, and says whether that chunk was there to take it.
  - Signature: `pub fn put_entity(&mut self, entity: Entity) -> bool {`

- [`set_entities`](chunk_manager.rs) — Replaces the entities of a discovered chunk, and says whether that chunk was there.
  - Signature: `pub fn set_entities(&mut self, coord: ChunkCoord, entities: Vec<Entity>) -> bool {`

- [`revision`](chunk_manager.rs) — How many edits the world has had from outside the stream: it changes whenever a column or an entity is put.
  - Signature: `pub fn revision(&self) -> u64 {`
- [`remove_entity_at`](chunk_manager.rs) — Takes away the entity whose footprint covers `(x, y)`, if one does.
  - Signature: `pub fn remove_entity_at(&mut self, x: i32, y: i32) -> Option<Entity> {`

- [`unload_chunk`](chunk_manager.rs) — Drops a chunk's terrain and entities from memory, returning its saved form.
  - Signature: `pub fn unload_chunk(&mut self, coord: ChunkCoord) -> Option<crate::world::save::SavedChunk> {`
- [`ChunkManager::set_placement_budget`](chunk_manager.rs) — Runs placement as steps on this thread, within `budget` of each `tick`, instead of on a thread.
  - Signature: `pub fn set_placement_budget(&mut self, budget: PlacementBudget) {`
- [`ChunkManager::ensure_entities`](chunk_manager.rs) — Makes sure the entities of a discovered `coord` are placed, waiting.
  - Signature: `pub fn ensure_entities(&mut self, coord: ChunkCoord) {`

### `save.rs`

#### Functions and methods

- [`terrain_column_to_saved`](save.rs) — Converts a materialized terrain column into its saved form.
  - Signature: `pub fn terrain_column_to_saved(column: &crate::terrain::TerrainColumn) -> SavedColumn {`

- [`saved_to_terrain_column`](save.rs) — Reconstructs a terrain column from its saved form, using the top block as the surface.
  - Signature: `pub fn saved_to_terrain_column(saved: &SavedColumn) -> crate::terrain::TerrainColumn {`

- [`new`](save.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new() -> Self {`

- [`put`](save.rs) — Stores a deep copy of `chunk`, keyed by its coordinates.
  - Signature: `pub fn put(&mut self, chunk: SavedChunk) {`

- [`get`](save.rs) — Returns a copy of the chunk at `(cx, cy)`, or `None` when it was never discovered.
  - Signature: `pub fn get(&self, cx: i32, cy: i32) -> Option<SavedChunk> {`

- [`get_or_generate`](save.rs) — Returns the discovered chunk, or generates and stores it once when absent.
  - Signature: `pub fn get_or_generate<F>(&mut self, cx: i32, cy: i32, generate: F) -> Result<SavedChunk, SaveError> where F: FnOnce(i32, i32) -> SavedChunk, {`

- [`snapshot`](save.rs) — Builds a save, sorting chunks for a stable JSON order.
  - Signature: `pub fn snapshot(&self, player: serde_json::Value, systems: serde_json::Value) -> WorldSave {`

- [`chunks`](save.rs) — Iterates over every discovered chunk in stable order.
  - Signature: `pub fn chunks(&self) -> impl Iterator<Item = &SavedChunk> {`

- [`restore`](save.rs) — Restores an archive from a parsed save.
  - Signature: `pub fn restore(save: &WorldSave) -> Self {`

- [`parse_world_save`](save.rs) — Checks the version and structure at the save-file boundary; V1 snapshots are rejected.
  - Signature: `pub fn parse_world_save(value: serde_json::Value) -> Result<WorldSave, SaveError> {`

#### Constants

- [`SAVE_FORMAT`](save.rs) — Save format magic value.
  - Declaration: `pub const SAVE_FORMAT: &str = "iso-engine-2";`

- [`SAVE_SCHEMA_VERSION`](save.rs) — Current save schema version.
  - Declaration: `pub const SAVE_SCHEMA_VERSION: u32 = 1;`

### `terrain_world.rs`

#### Functions and methods

- [`new`](terrain_world.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new(generator: TerrainGenerator) -> Self {`

- [`load_chunk`](terrain_world.rs) — Injects a previously saved chunk's terrain, bypassing generation.
  - Signature: `pub fn load_chunk(&mut self, coord: ChunkCoord, columns: Vec<TerrainColumn>) -> bool {`

- [`unload_chunk`](terrain_world.rs) — Drops a chunk's terrain from memory, so a long session does not grow without bound.
  - Signature: `pub fn unload_chunk(&mut self, coord: ChunkCoord) -> Option<Vec<TerrainColumn>> {`

- [`discover_chunk`](terrain_world.rs) — Materializes a chunk at most once, without showing it.
  - Signature: `pub fn discover_chunk(&mut self, coord: ChunkCoord) -> bool {`

- [`show_chunk`](terrain_world.rs) — Materializes a chunk at most once and shows it. Returns true only for first discovery.
  - Signature: `pub fn show_chunk(&mut self, coord: ChunkCoord) -> bool {`

- [`hide_chunk`](terrain_world.rs) — Removes presentation visibility without discarding discovered terrain.
  - Signature: `pub fn hide_chunk(&mut self, coord: ChunkCoord) {`

- [`chunk`](terrain_world.rs) — The columns of `coord` when discovered; `None` otherwise.
  - Signature: `pub fn chunk(&self, coord: ChunkCoord) -> Option<&[TerrainColumn]> {`

- [`column_at`](terrain_world.rs) — The world column at `(x, y)`; `None` when the chunk is not discovered.
  - Signature: `pub fn column_at(&self, coord: WorldCoord) -> Option<&TerrainColumn> {`

- [`is_discovered`](terrain_world.rs) — Whether a chunk has been discovered (materialized at least once).
  - Signature: `pub fn is_discovered(&self, coord: ChunkCoord) -> bool {`

- [`is_visible`](terrain_world.rs) — Whether a chunk is currently visible.
  - Signature: `pub fn is_visible(&self, coord: ChunkCoord) -> bool {`

- [`edit_column`](terrain_world.rs) — Edits a discovered column; passability follows its surface material.
  - Signature: `pub fn edit_column( &mut self, coord: WorldCoord, elevation: i32, surface: TerrainMaterial, ) -> Result<(), EditError> {`
- [`connect_roads`](terrain_world.rs) — Lays roads between the entities with road access of a discovered chunk, without touching their footprints.
  - Signature: `pub fn connect_roads(&mut self, coord: ChunkCoord, entities: &[Entity]) -> usize {`

- [`discovered_count`](terrain_world.rs) — Chunks discovered in memory.
  - Signature: `pub fn discovered_count(&self) -> usize {`

- [`visible_count`](terrain_world.rs) — Chunks visible now.
  - Signature: `pub fn visible_count(&self) -> usize {`

- [`visible_chunks`](terrain_world.rs) — Visible chunk coordinates in a stable order, regardless of discovery order.
  - Signature: `pub fn visible_chunks(&self) -> Vec<ChunkCoord> {`

- [`discovered_chunks`](terrain_world.rs) — All discovered chunk coordinates in a stable order.
  - Signature: `pub fn discovered_chunks(&self) -> Vec<ChunkCoord> {`

- [`discovered_chunks_unordered`](terrain_world.rs) — Discovered chunks in no particular order, for callers that only scan them.
  - Signature: `pub fn discovered_chunks_unordered(&self) -> impl Iterator<Item = ChunkCoord> + '_ {`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `chunk_manager.rs`

#### Internal functions

- [`default`](chunk_manager.rs) — `Default`: the default radii (`load`/`prefetch`/`keep`).
  - Signature: `fn default() -> Self {`

- [`poll_jobs`](chunk_manager.rs) — Applies the jobs that are ready, in the order they were created; a job whose chunk is governed by a save or is no longer discovered is dropped silently.
  - Signature: `fn poll_jobs(&mut self) {`

- [`drain_job`](chunk_manager.rs) — Waits for the job of `coord`, if any, and applies it before the chunk is unloaded.
  - Signature: `fn drain_job(&mut self, coord: ChunkCoord) {`

- [`apply_outcome`](chunk_manager.rs) — Writes the result of a job: it replaces the columns with the ones it brings, roads laid, and inserts the entities; all of it only when the chunk is still discovered and no save governs it.
  - Signature: `fn apply_outcome( &mut self, coord: ChunkCoord, outcome: super::placement_job::PlacementOutcome, ) {`

- [`chunks_within`](chunk_manager.rs) — Every chunk within `radius` of any focus, deduplicated and sorted nearest first.
  - Signature: `fn chunks_within(&self, radius: i32) -> Vec<ChunkCoord> {`

- [`is_within_keep`](chunk_manager.rs) — Whether `coord` is within the `keep` radius of some focus.
  - Signature: `fn is_within_keep(&self, coord: ChunkCoord) -> bool {`

- [`saved_entity_state`](chunk_manager.rs) — The per-instance state a save has to carry: everything `Entity::restore` cannot rebuild from the blueprint.
  - Signature: `fn saved_entity_state(entity: &Entity) -> serde_json::Value {`

- [`distance`](chunk_manager.rs) — Chebyshev distance between two chunk coordinates.
  - Signature: `fn distance(a: ChunkCoord, b: ChunkCoord) -> i32 {`

- [`default`](chunk_manager.rs) — `Default`: the default radii (`load`/`prefetch`/`keep`).
  - Signature: `fn default() -> Self {`

### `terrain_world.rs`

#### Internal functions

- [`replace_columns`](terrain_world.rs) — Replaces the columns of a discovered chunk keeping its visibility; the placement job uses it to swap the columns for those with the roads already laid.
  - Signature: `pub(crate) fn replace_columns( &mut self, coord: ChunkCoord, columns: Vec<TerrainColumn>, ) -> bool {`

- [`connect_roads_into`](terrain_world.rs) — Lays a chunk's roads over its columns given the list of entities; `connect_roads` and the placement job use it, with the same logic in both.
  - Signature: `pub(crate) fn connect_roads_into(columns: &mut [TerrainColumn], entities: &[Entity]) -> usize {`

### `placement_job.rs`

#### Internal functions

- [`turf`](placement_job.rs) — Turns the bare earth (`Ground`) of each marked column into grass, so that a block over an earth clearing raises its houses all the same; returns how many columns changed.
  - Signature: `fn turf(columns: &mut [TerrainColumn], blocks: &[bool]) -> usize {`

- [`place`](placement_job.rs) — Turns the blocks' bare earth into grass, paves the streets of the villages that cover the columns, places entities over them, lays their roads and then scatters the stone decoration over the carved columns, inline; the placement thread runs it.
  - Signature: `fn place( mut columns: Vec<TerrainColumn>, catalog: &EntityCatalog, content: &ChunkContent, ) -> PlacementOutcome {`

- [`spawn`](placement_job.rs) — Launches the placement job on a thread; on `wasm32` it leaves it in steps (`stepped`), which `ChunkManager::tick` advances within its budget. `PlacementTask` is the same placement split into bounded steps (turf and streets, one blueprint, lots, wfc in pieces, greenery, roads, decoration): running them all gives the same result as running them at once.
  - Signature: `pub(crate) fn spawn( coord: ChunkCoord, columns: Vec<TerrainColumn>, catalog: EntityCatalog, content: ChunkContent, ) -> Self {`
  - A chunk's content is `ChunkContent` ([placement_job.rs#L32](placement_job.rs)): the biomes, the wfc catalog and the settlements of the world, cloned for the thread that solves it.

- [`is_finished`](placement_job.rs) — Whether the outcome is ready, inline or not.
  - Signature: `pub(crate) fn is_finished(&self) -> bool {`

- [`take_outcome`](placement_job.rs) — Takes the result when it is ready (or waits for it with `wait`); a thread that panics is logged and leaves the chunk without entities.
  - Signature: `pub(crate) fn take_outcome(&mut self, wait: bool) -> Option<PlacementOutcome> {`

#### Internal types

- [`PlacementJob`](placement_job.rs) — A chunk's placement job: from when it is created until it is taken, or dropped because the chunk is no longer discovered or a save governs it.
  - Declaration: `pub(crate) struct PlacementJob { pub(crate) coord: ChunkCoord, state: State }`

- [`PlacementOutcome`](placement_job.rs) — The outcome of one chunk's placement: the columns with any roads materialized, and its entities.
  - Declaration: `pub(crate) struct PlacementOutcome { pub(crate) columns: Vec<TerrainColumn>, pub(crate) entities: Vec<Entity> }`

### `save.rs`

#### Internal functions

- [`fmt`](save.rs) — Readable format of the save error (`Display`).
  - Signature: `fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {`

- [`parse_chunk`](save.rs) — Parses a chunk from the JSON; `index` goes into the error messages.
  - Signature: `fn parse_chunk(value: &serde_json::Value, index: usize) -> Result<SavedChunk, SaveError> {`

- [`parse_columns`](save.rs) — Parses the column list of the saved chunk.
  - Signature: `fn parse_columns( obj: &serde_json::Map<String, serde_json::Value>, key: &str, cx: i32, cy: i32, ) -> Result<Vec<SavedColumn>, SaveError> {`

- [`parse_column`](save.rs) — Parses a single column of the save.
  - Signature: `fn parse_column( value: &serde_json::Value, cx: i32, cy: i32, index: usize, ) -> Result<SavedColumn, SaveError> {`

- [`parse_blocks`](save.rs) — Parses the block list of the saved chunk.
  - Signature: `fn parse_blocks( obj: &serde_json::Map<String, serde_json::Value>, key: &str, cx: i32, cy: i32, column_index: usize, ) -> Result<Vec<SavedBlock>, SaveError> {`

- [`parse_block`](save.rs) — Parses a block of a saved column.
  - Signature: `fn parse_block( value: &serde_json::Value, cx: i32, cy: i32, column_index: usize, block_index: usize, ) -> Result<SavedBlock, SaveError> {`

- [`parse_entities`](save.rs) — Parses the entity list of the saved chunk.
  - Signature: `fn parse_entities( obj: &serde_json::Map<String, serde_json::Value>, key: &str, cx: i32, cy: i32, ) -> Result<Vec<SavedEntity>, SaveError> {`

- [`parse_entity`](save.rs) — Parses a saved entity.
  - Signature: `fn parse_entity( value: &serde_json::Value, cx: i32, cy: i32, index: usize, ) -> Result<SavedEntity, SaveError> {`

### `seed.rs`

The world's seed travels in the save, in the part `systems.world` (`{ "version": 1, "seed": <u64> }`), so that a world started with a new seed (`?fresh`) reopens the same. A save without that part, or with a version the engine does not understand, has no seed and the client uses the default one.

- [`seed_systems`](seed.rs) — The `systems` object of a save that records `seed` as the world's seed.
  - Signature: `pub fn seed_systems(seed: u64) -> serde_json::Value {`
- [`saved_seed`](seed.rs) — The seed recorded in a save's `systems`, or `None` when it is older than that or carries a part it does not understand.
  - Signature: `pub fn saved_seed(systems: &serde_json::Value) -> Option<u64> {`
- [`fresh_seed`](seed.rs) — A world seed from the entropy the platform gives (clock, random source), mixed so that close inputs give unrelated worlds. Pure.
  - Signature: `pub fn fresh_seed(entropy: u64) -> u64 {`
- [`WORLD_PART`](seed.rs) / [`WORLD_PART_VERSION`](seed.rs) — The key of the world's part in `systems` and the version the engine writes and reads.
  - Declaration: `pub const WORLD_PART: &str = "world";` / `pub const WORLD_PART_VERSION: u32 = 1;`

