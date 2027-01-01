# Terrain

This domain models columns, materials, noise, generation, road connection masks, the stairs that take a road up a level and the deterministic look of the terrain. It holds the rules that turn a place in the world into ground, elevation and logical appearance.

Generation must be reproducible from its seed and parameters. Terrain structures stay free of visual resources so that they can be used in persistence, simulation and different clients.

It generates no meshes, loads no sprites and issues no draw calls. Those views belong to the presentation client.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `appearance.rs`

#### Functions and methods

- [`new`](appearance.rs) — `scale` is about the width of a blob of the field, in columns; `detail` is the weight.
  - Signature: `pub fn new(seed: u64, label: &str, scale: f64, detail: f64) -> Self {`

- [`sample`](appearance.rs) — The field's value at column `(x, y)`.
  - Signature: `pub fn sample(&self, x: i32, y: i32) -> f64 {`

- [`derive_seed`](appearance.rs) — A stream of its own for `label` in the world of `seed`: FNV-1a over the label, mixed into the seed.
  - Signature: `pub fn derive_seed(seed: u64, label: &str) -> u64 {`

- [`new`](appearance.rs) — `colors` are `0xRRGGBB` multipliers, ordered dark to light; an empty list tints nothing.
  - Signature: `pub fn new(seed: u64, label: &str, scale: f64, colors: &[u32]) -> Option<Self> {`

- [`zone_count`](appearance.rs) — How many zones this palette holds: what a chosen zone is an index into.
  - Signature: `pub fn zone_count(&self) -> usize {`

- [`color`](appearance.rs) — The multiplier of zone `zone`, clamped to the palette.
  - Signature: `pub fn color(&self, zone: usize) -> u32 {`

- [`at`](appearance.rs) — The multiplier of column `(x, y)`.
  - Signature: `pub fn at(&self, x: i32, y: i32) -> u32 {`

- [`zone_index`](appearance.rs) — Which of `count` equal shares of `[0, 1]` the field value `value` falls in.
  - Signature: `pub fn zone_index(value: f64, count: usize) -> usize {`

- [`tint_channels`](appearance.rs) — The three channels of a `0xRRGGBB` multiplier, each in `[0, 1]`.
  - Signature: `pub fn tint_channels(color: u32) -> (f32, f32, f32) {`

- [`new`](appearance.rs) — `chances` is the share of all columns each variant should cover, in order.
  - Signature: `pub fn new(seed: u64, label: &str, chances: &[f64]) -> Option<Self> {`

- [`pick`](appearance.rs) — The variant column `(x, y)` grows, or `None` for the material's own plain top.
  - Signature: `pub fn pick(&self, x: i32, y: i32) -> Option<usize> {`

#### Constants

- [`VARIANT_PATCH_SCALE`](appearance.rs) — Size of a clump of variants, in columns: where the plants grow together.
  - Declaration: `pub const VARIANT_PATCH_SCALE: f64 = 6.0;`

- [`VARIANT_KIND_SCALE`](appearance.rs) — Size of a zone whose clumps are all of one kind (a meadow of yellow flowers, a corner of leaves).
  - Declaration: `pub const VARIANT_KIND_SCALE: f64 = 24.0;`

- [`VARIANT_PATCH_FILL`](appearance.rs) — Share of the columns inside a clump that show a variant: a clump is dense but not solid.
  - Declaration: `pub const VARIANT_PATCH_FILL: f64 = 0.7;`

### `columns.rs`

#### Functions and methods

- [`material_at`](columns.rs) — Material at a filled level; blocks below a dry surface support its top.
  - Signature: `pub fn material_at(self, level: i32) -> Option<TerrainMaterial> {`

- [`blocks_from`](columns.rs) — Blocks from the chosen floor through the top, inclusive, bottom first.
  - Signature: `pub fn blocks_from(self, floor: i32) -> impl Iterator<Item = TerrainBlock> {`
- [`TerrainMaterial::bears_entities`](columns.rs) — Whether anything may stand on a block of this material.
  - Signature: `pub fn bears_entities(self) -> bool {`

### `connection_mask.rs`

#### Functions and methods

- [`connection_mask`](connection_mask.rs) — The faces of `coord` that join a road: a four-bit mask in the same order as the sheet of road blocks (`1` +x, `2` +y, `4` −x, `8` −y); a stair joins like any other road block, and a missing neighbour or one without road does not.
  - Signature: `pub fn connection_mask( coord: WorldCoord, at: impl Fn(WorldCoord) -> Option<TerrainMaterial>, ) -> u8 {`
- [`narrow_road_mask`](connection_mask.rs) — The sides of `coord` that join a road one column wide: road neighbours that are not part of a wide road. A wide tile draws them narrowing to the width of the narrow road.
  - Signature: `pub fn narrow_road_mask( coord: WorldCoord, at: impl Fn(WorldCoord) -> Option<TerrainMaterial>, ) -> u8 {`
- [`is_wide_road`](connection_mask.rs) — Whether `coord` is part of a road two columns wide: it sits in a square of four road columns.
  - Signature: `pub fn is_wide_road(coord: WorldCoord, at: impl Fn(WorldCoord) -> Option<TerrainMaterial>) -> bool {`

### `corner_mask.rs`

#### Functions and methods

- [`corner_mask`](corner_mask.rs) — The corners of column `coord` that touch a neighbour `touches` accepts (earth, sand…), as the four-bit mask of the edge artwork: a corner counts when any of the three columns that share it (the two sides and the diagonal) meets it. Two columns that share a side share its two corners, so their edges match (corner Wang).
  - Signature: `pub fn corner_mask(coord: WorldCoord, touches: impl Fn(WorldCoord) -> bool) -> u8 {`

### `stairs.rs`

#### Functions and methods

- [`stairs_direction`](stairs.rs) — The face the stairs of `coord` climb towards when the road on it stands a whole block over the road on one of its sides: the direction opposite to that lower neighbour. `None` when the road goes on level, drops more than one block or only borders plain ground. Faces are read in the contract's order (+x, +y, −x, −y). The rule only reads the terrain, so the world lays the stair and the view dresses it with the same answer.
  - Signature: `pub fn stairs_direction( coord: WorldCoord, elevation: i32, at: impl Fn(WorldCoord) -> Option<(TerrainMaterial, i32)>, ) -> Option<WorldCoord> {`

- [`is_road`](stairs.rs) — Whether a surface carries the road: its path blocks and the flights between their levels.
  - Signature: `pub fn is_road(material: TerrainMaterial) -> bool {`

### `generation.rs`

#### Functions and methods

- [`validate`](generation.rs) — Validates the configuration (noises finite and in range, coherent bounds); `InvalidTerrainConfig` otherwise.
  - Signature: `pub fn validate(self) -> Result<Self, InvalidTerrainConfig> {`

- [`new`](generation.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new(config: TerrainConfig) -> Result<Self, InvalidTerrainConfig> {`

- [`flat_chunk`](generation.rs) — A chunk of flat columns at one level, all of the same surface: the ground the maker starts from, laid out.
  - Signature: `pub fn flat_chunk( chunk: ChunkCoord, elevation: i32, surface: TerrainMaterial, ) -> Vec<TerrainColumn> {`

- [`height_at`](generation.rs) — Height at an absolute world column, independent of chunk traversal order.
  - Signature: `pub fn height_at(&self, coord: WorldCoord) -> i32 {`

- [`column_at`](generation.rs) — Generates the terrain column at `coord` (absolute noise, deterministic by seed).
  - Signature: `pub fn column_at(&self, coord: WorldCoord) -> TerrainColumn {`

- [`generate_chunk`](generation.rs) — Columns in x-major order, including chunk boundaries and signed coordinates.
  - Signature: `pub fn generate_chunk(&self, chunk: ChunkCoord) -> Vec<TerrainColumn> {`

#### Constants

- [`WORLD_SEED`](generation.rs) — The seed of the world the game boots with: the domain default and the client's configuration pin it.
  - Declaration: `pub const WORLD_SEED: u64 = 937516841;`
- [`WATER_LEVEL`](generation.rs) — The elevation of every column of water: the world has a single level of it, however deep the noise would dig.
  - Declaration: `pub const WATER_LEVEL: i32 = -1;`

### `noise.rs`

#### Functions and methods

- [`lattice_at`](noise.rs) — The lattice value of one integer point, for anything.
  - Signature: `pub fn lattice_at(seed: u64, x: i64, y: i64) -> f64 {`

- [`value_noise`](noise.rs) — Smooth field in `[0, 1]`; a chunk's identity never enters the sampling.
  - Signature: `pub fn value_noise(seed: u64, x: f64, y: f64, scale: f64) -> f64 {`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `appearance.rs`

#### Internal functions

- [`sorted_samples`](appearance.rs) — The field over a fixed grid, ascending: the sample the thresholds are read off.
  - Signature: `fn sorted_samples(field: &NoiseField) -> Vec<f64> {`

- [`quantile`](appearance.rs) — The value of `sorted` below which `fraction` of it lies.
  - Signature: `fn quantile(sorted: &[f64], fraction: f64) -> f64 {`

#### Internal constants

- [`CALIBRATION_SIDE`](appearance.rs) — Side, in samples, of the grid the fields are measured on to turn chances into thresholds.
  - Declaration: `const CALIBRATION_SIDE: i32 = 96;`

- [`CALIBRATION_STEP`](appearance.rs) — Columns between two calibration samples, so the grid spans many clumps and many zones.
  - Declaration: `const CALIBRATION_STEP: i32 = 5;`

### `generation.rs`

#### Internal functions

- [`default`](generation.rs) — `Default`: the generator with `WORLD_SEED` and standard parameters.
  - Signature: `fn default() -> Self {`

### `noise.rs`

#### Internal functions

- [`hash`](noise.rs) — Hash of `(seed, x, y)` (mixed FNV-1a): the base of the deterministic noise.
  - Signature: `fn hash(seed: u64, x: i64, y: i64) -> u64 {`

- [`lattice`](noise.rs) — Lattice value (0..1) at `(x, y)` for `seed`.
  - Signature: `fn lattice(seed: u64, x: i64, y: i64) -> f64 {`

- [`smooth`](noise.rs) — The interpolant's smoothing curve.
  - Signature: `fn smooth(t: f64) -> f64 {`

- [`mix`](noise.rs) — Linear interpolation between `a` and `b` by `t`.
  - Signature: `fn mix(a: f64, b: f64, t: f64) -> f64 {`
