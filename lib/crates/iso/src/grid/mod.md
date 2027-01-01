# Grid

This domain provides the typed coordinates, keys and spatial structures that stand for the discrete world of cells and chunks. It is the common base for terrain, entities, navigation, lighting and streaming.

Conversions between coordinates must live here when they keep the grid's meaning. New types must avoid integers without context and say clearly whether they stand for a cell, a column, a local position or a chunk.

It does not decide the world's content or know how it shows on screen. It only defines spatial organisation and the queries that go with it.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `cell_map.rs`

#### Functions and methods

- [`new`](cell_map.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new() -> Self {`

- [`len`](cell_map.rs) — How many elements the collection holds.
  - Signature: `pub fn len(&self) -> usize {`

- [`is_empty`](cell_map.rs) — Whether the collection holds no elements.
  - Signature: `pub fn is_empty(&self) -> bool {`

- [`get`](cell_map.rs) — A reference to the value at `(x, y)`, or `None` when the cell is empty. The coordinate is validated.
  - Signature: `pub fn get(&self, coord: WorldCoord) -> Result<Option<&T>, GridCoordOutOfRange> {`

- [`get_mut`](cell_map.rs) — A mutable reference to the value at `(x, y)`, or `None` when the cell is empty.
  - Signature: `pub fn get_mut(&mut self, coord: WorldCoord) -> Result<Option<&mut T>, GridCoordOutOfRange> {`

- [`contains`](cell_map.rs) — Whether a value is stored at `(x, y)`.
  - Signature: `pub fn contains(&self, coord: WorldCoord) -> Result<bool, GridCoordOutOfRange> {`

- [`insert`](cell_map.rs) — Returns the previous value, if any. A value can itself be an `Option<T>`.
  - Signature: `pub fn insert( &mut self, coord: WorldCoord, value: T, ) -> Result<Option<T>, GridCoordOutOfRange> {`

- [`remove`](cell_map.rs) — Takes out and returns the value at `(x, y)`, or `None` when there was none; its chunk's bucket is compacted when left empty.
  - Signature: `pub fn remove(&mut self, coord: WorldCoord) -> Result<Option<T>, GridCoordOutOfRange> {`

- [`entries`](cell_map.rs) — Iterates `(coord, value)` in a stable order: by chunk (order of first insertion) and, inside each chunk, by cell in insertion order.
  - Signature: `pub fn entries(&self) -> impl Iterator<Item = (WorldCoord, &T)> {`

- [`values`](cell_map.rs) — Iterates the values in the same order as `entries`.
  - Signature: `pub fn values(&self) -> impl Iterator<Item = &T> {`

### `coords.rs`

#### Functions and methods

- [`assert_grid_coord`](coords.rs) — Checks that `coord` is within `±MAX_GRID_COORD`; returns `GridCoordOutOfRange` otherwise.
  - Signature: `pub fn assert_grid_coord(coord: WorldCoord) -> Result<(), GridCoordOutOfRange> {`

- [`cell_key`](coords.rs) — Packs `coord` into a 64-bit `CellKey`; an error when out of range.
  - Signature: `pub fn cell_key(coord: WorldCoord) -> Result<CellKey, GridCoordOutOfRange> {`

- [`cell_from_key`](coords.rs) — Unpacks a `CellKey` back into a `WorldCoord`.
  - Signature: `pub fn cell_from_key(key: CellKey) -> WorldCoord {`

- [`chunk_key`](coords.rs) — Packs `coord` into a 64-bit `ChunkKey`; an error when out of range.
  - Signature: `pub fn chunk_key(coord: ChunkCoord) -> Result<ChunkKey, GridCoordOutOfRange> {`

- [`chunk_from_key`](coords.rs) — Unpacks a `ChunkKey` back into a `ChunkCoord`.
  - Signature: `pub fn chunk_from_key(key: ChunkKey) -> ChunkCoord {`

- [`to_chunk_coord`](coords.rs) — The chunk that holds `coord`, by Euclidean division, valid for negative coordinates too.
  - Signature: `pub fn to_chunk_coord(coord: WorldCoord) -> ChunkCoord {`

- [`to_local_coord`](coords.rs) — The local coordinate of `coord` inside its chunk (Euclidean modulo, always in `0..CHUNK_SIZE`).
  - Signature: `pub fn to_local_coord(coord: WorldCoord) -> LocalCoord {`

- [`to_world_coord`](coords.rs) — The world coordinate of `local` inside `chunk`.
  - Signature: `pub fn to_world_coord(chunk: ChunkCoord, local: LocalCoord) -> WorldCoord {`

- [`chunk_rect`](coords.rs) — The rectangle of world columns (closed at both ends) `chunk` covers.
  - Signature: `pub fn chunk_rect(chunk: ChunkCoord) -> WorldRect {`

- [`chunks_around`](coords.rs) — Every chunk of the square of radius `radius` centred on `centre`, in increasing order of `c_y` and then `c_x`.
  - Signature: `pub fn chunks_around(centre: ChunkCoord, radius: i32) -> Vec<ChunkCoord> {`

- [`chunks_in_rect`](coords.rs) — The chunks that touch `rect`, in increasing order of `c_y` and `c_x`; empty when the rectangle is invalid (`max` < `min`).
  - Signature: `pub fn chunks_in_rect(rect: WorldRect) -> Vec<ChunkCoord> {`

- [`as_u64`](coords.rs) — The stable numeric form of a cell key.
  - Signature: `pub const fn as_u64(self) -> u64 {`

- [`as_u64`](coords.rs) — The stable numeric form of a chunk key.
  - Signature: `pub const fn as_u64(self) -> u64 {`

#### Constants

- [`CHUNK_SIZE`](coords.rs) — How many cells a chunk has along each axis.
  - Declaration: `pub const CHUNK_SIZE: i32 = 32;`

- [`MAX_GRID_COORD`](coords.rs) — The largest absolute value admitted for each grid coordinate.
  - Declaration: `pub const MAX_GRID_COORD: i32 = (1 << 20) - 1;`

### `poisson.rs`

#### Functions and methods

- [`new`](poisson.rs) — Builds a blue-noise scatter of the world of `seed` on the stream `label`, with one candidate per block of `step` columns and a reach of `max_radius` at most.
  - Signature: `pub fn new(seed: u64, label: &str, step: i32, max_radius: f64) -> Self {`

- [`samples_in`](poisson.rs) — The columns of `area` the scatter keeps, in block order; `radius_at` gives the gap required around each column, or `None` for a rejected one.
  - Signature: `pub fn samples_in( &self, area: WorldRect, radius_at: impl Fn(WorldCoord) -> Option<f64>, ) -> Vec<WorldCoord> {`


### `spatial_index.rs`

#### Functions and methods

- [`new`](spatial_index.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new() -> Self {`

- [`len`](spatial_index.rs) — How many elements the index holds.
  - Signature: `pub fn len(&self) -> usize {`

- [`is_empty`](spatial_index.rs) — Whether the index holds no elements.
  - Signature: `pub fn is_empty(&self) -> bool {`

- [`contains`](spatial_index.rs) — Whether a value is stored at `(x, y)`.
  - Signature: `pub fn contains(&self, item: &T) -> bool {`

- [`insert`](spatial_index.rs) — Insert an item, ignoring repeated cells in its footprint.
  - Signature: `pub fn insert(&mut self, item: T, cells: &[WorldCoord]) -> Result<(), SpatialIndexError> {`

- [`remove`](spatial_index.rs) — Takes out and returns the value at `(x, y)`, or `None` when there was none; its chunk's bucket is compacted when left empty.
  - Signature: `pub fn remove(&mut self, item: &T) -> bool {`

- [`move_item`](spatial_index.rs) — Move an existing item or insert a missing one. Invalid coordinates leave the index intact.
  - Signature: `pub fn move_item(&mut self, item: T, cells: &[WorldCoord]) -> Result<(), SpatialIndexError> {`

- [`at`](spatial_index.rs) — Items occupying `cell`, in insertion order.
  - Signature: `pub fn at(&self, cell: WorldCoord) -> impl Iterator<Item = &T> {`

- [`is_occupied`](spatial_index.rs) — Whether at least one live item has `cell` in its footprint.
  - Signature: `pub fn is_occupied(&self, cell: WorldCoord) -> bool {`

- [`cells_of`](spatial_index.rs) — The footprint (cells) of `item`, or an empty slice when it is not indexed.
  - Signature: `pub fn cells_of(&self, item: &T) -> &[WorldCoord] {`

- [`items`](spatial_index.rs) — Iterates the live items in insertion order.
  - Signature: `pub fn items(&self) -> impl Iterator<Item = &T> {`

- [`query_rect`](spatial_index.rs) — The live items whose footprint touches `rect`, in insertion order and without repeats.
  - Signature: `pub fn query_rect(&self, rect: WorldRect) -> Vec<&T> {`

- [`query_rect_where`](spatial_index.rs) — Like `query_rect`, but only the items that pass `filter`.
  - Signature: `pub fn query_rect_where(&self, rect: WorldRect, mut filter: impl FnMut(&T) -> bool) -> Vec<&T> {`

- [`any_in_rect`](spatial_index.rs) — Whether some live item passes `filter` and touches `rect`; it picks the cheaper way between walking the rect or the items.
  - Signature: `pub fn any_in_rect(&self, rect: WorldRect, mut filter: impl FnMut(&T) -> bool) -> bool {`

- [`query_radius`](spatial_index.rs) — Chebyshev-radius query, including diagonal cells.
  - Signature: `pub fn query_radius(&self, centre: WorldCoord, radius: i32) -> Vec<&T> {`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `cell_map.rs`

#### Internal functions

- [`default`](cell_map.rs) — `Default`: the empty container.
  - Signature: `fn default() -> Self {`

- [`location`](cell_map.rs) — Resolves a coordinate's `(chunk, local index)`, validating the range.
  - Signature: `fn location(coord: WorldCoord) -> Result<(ChunkCoord, i32), GridCoordOutOfRange> {`

### `coords.rs`

#### Internal functions

- [`fmt`](coords.rs) — Formats the error for `std::fmt::Display`.
  - Signature: `fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {`

- [`pack_key`](coords.rs) — Packs an already validated coordinate into a `u64` (`x * SPAN + y`).
  - Signature: `fn pack_key(coord: WorldCoord) -> Result<u64, GridCoordOutOfRange> {`

- [`unpack_key`](coords.rs) — Inverse of `pack_key`.
  - Signature: `fn unpack_key(key: u64) -> WorldCoord {`

#### Internal constants

- [`SPAN`](coords.rs) — Capacity of each axis in the packed key: `2 * MAX_GRID_COORD + 1`.
  - Declaration: `const SPAN: u64 = (2 * MAX_GRID_COORD + 1) as u64;`

### `poisson.rs`

#### Internal functions

- [`candidate_of`](poisson.rs) — The candidate column of the block `(bx, by)` and the strength it holds it with, both derived from its own coordinates.
  - Signature: `fn candidate_of(&self, bx: i32, by: i32) -> Candidate {`

- [`yields_to`](poisson.rs) — Whether `one` yields to `other`: the stronger priority wins, and a tie is broken by the column itself.
  - Signature: `fn yields_to(one: &Candidate, other: &Candidate) -> bool {`

- [`stands`](poisson.rs) — Whether the candidate survives every stronger candidate around it.
  - Signature: `fn stands( &self, candidate: Candidate, reach: i32, radius_at: &impl Fn(WorldCoord) -> Option<f64>, ) -> bool {`

### `spatial_index.rs`

#### Internal functions

- [`default`](spatial_index.rs) — `Default`: the empty container.
  - Signature: `fn default() -> Self {`

- [`hash_of`](spatial_index.rs) — The default hash (`DefaultHasher`) of an item.
  - Signature: `fn hash_of<T: Hash>(item: &T) -> u64 {`

- [`fmt`](spatial_index.rs) — Formats the error for `std::fmt::Display`.
  - Signature: `fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {`

- [`slot_of`](spatial_index.rs) — Slot holding `item`, found by hash and confirmed by equality.
  - Signature: `fn slot_of(&self, item: &T) -> Option<usize> {`

- [`live`](spatial_index.rs) — Live items with their slot, in insertion order.
  - Signature: `fn live(&self) -> impl Iterator<Item = (usize, &T)> {`

- [`compact_if_sparse`](spatial_index.rs) — Reclaims removed slots once they outnumber the live items, so an index.
  - Signature: `fn compact_if_sparse(&mut self) {`
