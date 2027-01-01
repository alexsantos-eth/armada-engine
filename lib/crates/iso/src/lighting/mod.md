# Lighting

This domain computes light, time phases, lit faces, and the receiving and casting of shadows as pure data. Its results give consistent lighting without depending on textures, shaders or GPU resources.

The algorithms must be deterministic, verifiable and state their spatial inputs explicitly. Visual quality settings that depend on the backend must not leak into these structures.

It creates no render targets and issues no draw commands. The presentation client turns the results into atlases, masks and materials.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `bake.rs`

#### Functions and methods

- [`around`](bake.rs) — The area a chunk of columns `[min_x, max_x] × [min_y, max_y]` bakes, with its margin.
  - Signature: `pub fn around(min_x: i32, min_y: i32, max_x: i32, max_y: i32) -> Self {`

- [`columns`](bake.rs) — Columns the area covers.
  - Signature: `pub fn columns(&self) -> i32 {`

- [`square_of`](bake.rs) — The texel square of column `(x, y)` within an area drawn at `pixels_per_tile`, as `(x, y)`.
  - Signature: `pub fn square_of(&self, x: i32, y: i32, pixels_per_tile: u32) -> Option<(u32, u32)> {`

- [`rows`](bake.rs) — Rows the area covers.
  - Signature: `pub fn rows(&self) -> i32 {`

- [`new`](bake.rs) — An empty map over `area`.
  - Signature: `pub fn new(area: MapArea, pixels_per_tile: u32) -> Self {`

- [`clear`](bake.rs) — Clears every texel, keeping the buffer: a chunk rebakes when a neighbour appears.
  - Signature: `pub fn clear(&mut self) {`

- [`move_to`](bake.rs) — Points the map at another area of the world and clears it.
  - Signature: `pub fn move_to(&mut self, area: MapArea) {`

- [`square_of`](bake.rs) — The texel square of one column, as `(x, y)` of its corner in texels.
  - Signature: `pub fn square_of(&self, x: i32, y: i32) -> Option<(u32, u32)> {`

- [`is_empty`](bake.rs) — Whether any texel carries coverage, so the client can skip a chunk nothing shades.
  - Signature: `pub fn is_empty(&self) -> bool {`

- [`at`](bake.rs) — Coverage in `[0, 1]` at `(u, v)`, both in `[0, 1]` over the artwork, `(0, 0)` being its top left corner.
  - Signature: `pub fn at(&self, u: f64, v: f64) -> f64 {`

- [`at_texel`](bake.rs) — Coverage at a place already in plane texels, which is how the bake walks it.
  - Signature: `pub fn at_texel(&self, x: f64, y: f64) -> f64 {`

- [`bake_ground_shadows`](bake.rs) — Bakes `casters` into `map` (DDA walk + silhouettes) and then blurs it.
  - Signature: `pub fn bake_ground_shadows( map: &mut ShadowMap, casters: &[ShadowCaster], ground: Option<&HeightField>, light: &ShadowProjection, metrics: BoxMetrics, level_at: ReceivingLevel<'_>, silhouette_of: SilhouetteOf<'_, '_>, ) {`

- [`new`](bake.rs) — Reads the levels `map`'s area receives shadows on, which every later step needs.
  - Signature: `pub fn new(map: &ShadowMap, level_at: ReceivingLevel<'_>) -> Self {`

- [`step`](bake.rs) — Does the next piece of the map's bake (a caster, some rows of the horizon, some rows of the terrain or a window of rows of the blur) and says whether anything is left to do.
  - Signature: `pub fn step( &mut self, map: &mut ShadowMap, casters: &[ShadowCaster], ground: Option<&HeightField>, light: &ShadowProjection, metrics: BoxMetrics, silhouette_of: SilhouetteOf<'_, '_>, ) -> bool {`

- [`blur`](bake.rs) — A separable box blur over the whole map: the penumbra.
  - Signature: `pub fn blur(map: &mut ShadowMap, radius: u32) {`

#### Constants

- [`SHADOW_MAP_PIXELS_PER_TILE`](bake.rs) — Texels of a shadow map per tile of world.
  - Declaration: `pub const SHADOW_MAP_PIXELS_PER_TILE: u32 = 36;`

- [`SHADOW_MAP_MARGIN`](bake.rs) — Tiles a chunk's map reaches past the chunk on every side, so the blur.
  - Declaration: `pub const SHADOW_MAP_MARGIN: i32 = 1;`

- [`SHADOW_BLUR_TEXELS`](bake.rs) — Radius of the box blur the bake finishes with, in texels: the penumbra.
  - Declaration: `pub const SHADOW_BLUR_TEXELS: u32 = 1;`

### `faces.rs`

#### Functions and methods

- [`point`](faces.rs) — The world point `along` of the way across the face and `down` of the way down it.
  - Signature: `pub fn point(&self, along: f64, down: f64) -> (f64, f64, f64) {`

- [`terrain_faces`](faces.rs) — Every exposed face of `columns`, towards the camera only, split at block boundaries.
  - Signature: `pub fn terrain_faces( columns: impl IntoIterator<Item = (i32, i32, f64, TerrainMaterial)>, level_at: impl Fn(i32, i32) -> Option<f64>, floor: f64, ) -> Vec<TerrainFace> {`

### `phases.rs`

#### Functions and methods

- [`phase_at`](phases.rs) — The phase that rules the game's clock at `tick`: the atmosphere follows the world's cycle; phases are measured in hours of the dial (`iso::time::face_minute`), so the night lasts half as long in real time.
  - Signature: `pub fn phase_at(tick: u64) -> BakePhase {`

- [`opacity`](phases.rs) — The opacity its shadows are drawn at, which is all the two numbers are ever used for together.
  - Signature: `pub fn opacity(&self) -> f64 {`

- [`label`](phases.rs) — The Spanish label the client presents for this phase.
  - Signature: `pub const fn label(self) -> &'static str {`

- [`light`](phases.rs) — The light configuration baked for this phase.
  - Signature: `pub const fn light(self) -> PhaseLight {`

#### Types

- [`BakePhase`](phases.rs) — An authored phase that can be selected for a shadow bake.
  - Declaration: `pub enum BakePhase { Dawn, Day, Sunset, Night }`

#### Constants

- [`DAWN`](phases.rs) — Sunrise: the sun low in the east, so shadows run long and almost straight along world `−x`.
  - Declaration: `pub const DAWN: PhaseLight = PhaseLight {`

- [`DAY`](phases.rs) — Midday: light from the upper right, short shadows at full strength.
  - Declaration: `pub const DAY: PhaseLight = PhaseLight {`

- [`SUNSET`](phases.rs) — Sunset: the sun low in the south, shadows as long as dawn's and turned a quarter.
  - Declaration: `pub const SUNSET: PhaseLight = PhaseLight {`

- [`NIGHT`](phases.rs) — Night: a dim moon, its shadows soft and faint but the same ambient kind as the day's.
  - Declaration: `pub const NIGHT: PhaseLight = PhaseLight {`

- [`DAWN_START_HOUR`](phases.rs) — The first hour of dawn, inclusive. Before it, night rules.
  - Declaration: `pub const DAWN_START_HOUR: u64 = 6;`

- [`DAY_START_HOUR`](phases.rs) — The first hour of the day, inclusive.
  - Declaration: `pub const DAY_START_HOUR: u64 = 9;`

- [`SUNSET_START_HOUR`](phases.rs) — The first hour of the sunset, inclusive.
  - Declaration: `pub const SUNSET_START_HOUR: u64 = 17;`

- [`NIGHT_START_HOUR`](phases.rs) — The first hour of the night, inclusive.
  - Declaration: `pub const NIGHT_START_HOUR: u64 = 20;`
- [`MORNING_START_HOUR`](phases.rs) — The first hour of the morning, inclusive.
  - Declaration: `pub const MORNING_START_HOUR: u64 = 8;`
- [`AFTERNOON_START_HOUR`](phases.rs) — The first hour of the afternoon, inclusive.
  - Declaration: `pub const AFTERNOON_START_HOUR: u64 = 15;`
- [`DUSK_START_HOUR`](phases.rs) — The first hour of the dusk, inclusive.
  - Declaration: `pub const DUSK_START_HOUR: u64 = 19;`
- [`MORNING`](phases.rs) — Morning: the sun climbing in the east, shadows shorter than dawn's and still leaning west.
  - Declaration: `pub const MORNING: PhaseLight = PhaseLight;`
- [`AFTERNOON`](phases.rs) — Afternoon: the sun sinking towards the south, shadows lengthening again.
  - Declaration: `pub const AFTERNOON: PhaseLight = PhaseLight;`
- [`DUSK`](phases.rs) — Dusk: the blue hour, the sun gone and the sky still lit, shadows soft and fading.
  - Declaration: `pub const DUSK: PhaseLight = PhaseLight;`

### `received.rs`

#### Functions and methods

- [`columns`](received.rs) — Columns the area covers.
  - Signature: `pub fn columns(&self) -> u32 {`

- [`rows`](received.rs) — Rows the area covers.
  - Signature: `pub fn rows(&self) -> u32 {`

- [`at`](received.rs) — How dark the corner `column` across and `row` down is, in `[0, 1]`.
  - Signature: `pub fn at(&self, column: u32, row: u32) -> f32 {`

- [`is_clear`](received.rs) — Whether every corner is clear, so the client draws the sprite as one quad again.
  - Signature: `pub fn is_clear(&self) -> bool {`

- [`shade_grid`](received.rs) — The shadows `casters` and the ground cast on `receiver`, as a lattice described by `lattice`.
  - Signature: `pub fn shade_grid( receiver: &ShadowReceiver, casters: &[ShadowCaster], light: &ShadowProjection, metrics: BoxMetrics, silhouette_of: super::bake::SilhouetteOf<'_, '_>, ground: Option<&HeightField>, lattice: ShadeLatticeSpec, ) -> Option<ShadeGrid> {`

- [`shaded_at`](received.rs) — How shaded one point of the world is, by the casters around it and by the ground.
  - Signature: `pub fn shaded_at( point: ShadowPoint, casters: &[ShadowCaster], light: &ShadowProjection, tile_width: f64, box_height: f64, silhouette_of: super::bake::SilhouetteOf<'_, '_>, ground: Option<&HeightField>, ) -> f64 {`

#### Types

- [`ShadeLatticeSpec`](received.rs) — How the shadow lattice is laid: its resolution and how dark it lands.
  - Declaration: `pub struct ShadeLatticeSpec { pub columns: u32, pub rows: u32, pub opacity: f64, }`

#### Constants

- [`SHADE_COLUMNS`](received.rs) — Corners across a receiver's artwork, and down it.
  - Declaration: `pub const SHADE_COLUMNS: u32 = 8;`

- [`SHADE_ROWS`](received.rs) — How many rows the table of received shadow tones has.
  - Declaration: `pub const SHADE_ROWS: u32 = 16;`

### `shadow.rs`

#### Functions and methods

- [`apply`](shadow.rs) — Where `point` lands.
  - Signature: `pub fn apply(&self, point: (f64, f64)) -> (f64, f64) {`

- [`inverse`](shadow.rs) — The map back, or `None` when this one collapses the plane onto a line.
  - Signature: `pub fn inverse(&self) -> Option<Self> {`

- [`tiles_per_pixel_of_height`](shadow.rs) — Tiles of world length per screen pixel of height.
  - Signature: `pub fn tiles_per_pixel_of_height(tile_width: f64) -> f64 {`

- [`tiles_per_pixel_across`](shadow.rs) — Tiles of world length per screen pixel *across* the shadow, where the sprite keeps its own width.
  - Signature: `pub fn tiles_per_pixel_across(tile_width: f64) -> f64 {`

- [`block_height_in_tiles`](shadow.rs) — Height of one block in tiles of world length (about half a tile).
  - Signature: `pub fn block_height_in_tiles(box_height: f64, tile_width: f64) -> f64 {`

- [`silhouette_matrix`](shadow.rs) — Lays a sprite's silhouette on the ground as its shadow: screen pixels relative.
  - Signature: `pub fn silhouette_matrix( light: &ShadowProjection, foot: (f64, f64), lift: f64, tile_width: f64, box_height: f64, ) -> Affine2D {`

- [`lift_reach`](shadow.rs) — How far down the shadow a plane `lift` blocks below the caster's own ground moves it, in tiles.
  - Signature: `pub fn lift_reach( light: &ShadowProjection, lift: f64, tile_width: f64, box_height: f64, ) -> f64 {`

- [`cast_shadow_offset`](shadow.rs) — Where the sun lays a caster's silhouette on another upright cut-out, in screen pixels.
  - Signature: `pub fn cast_shadow_offset( light: &ShadowProjection, caster_foot: (f64, f64), receiver_foot: (f64, f64), lift: f64, tile_width: f64, box_height: f64, ) -> Option<(f64, f64)> {`

- [`shadow_reach`](shadow.rs) — Farthest ground distance (tiles) the shadow of something `height` screen pixels tall can reach.
  - Signature: `pub fn shadow_reach(height: f64, lift: f64, tile_width: f64, box_height: f64) -> f64 {`

#### Types

- [`BoxMetrics`](shadow.rs) — The artwork's box metrics: how wide a tile of world is, and how tall a block is, in screen pixels.
  - Declaration: `pub struct BoxMetrics { pub tile_width: f64, pub box_height: f64, }`

#### Constants

- [`MAX_SHADOW_STRETCH`](shadow.rs) — Cap on how far a unit of height reaches when the sun is low (`1 / tan(altitude)`).
  - Declaration: `pub const MAX_SHADOW_STRETCH: f64 = 4.0;`

### `terrain.rs`

#### Functions and methods

- [`coverage`](terrain.rs) — How shaded a receiver `elevation` blocks up is, in `[0, 1]`.
  - Signature: `pub fn coverage(&self, elevation: f64) -> f64 {`

- [`new`](terrain.rs) — Reads every column of `min_x..=max_x` by `min_y..=max_y`, grown by the ray's reach.
  - Signature: `pub fn new( min_x: i32, min_y: i32, max_x: i32, max_y: i32, level_at: impl Fn(i32, i32) -> Option<f64>, ) -> Self {`

- [`is_empty`](terrain.rs) — Whether no column of the field has any ground, so every walk would come back clear.
  - Signature: `pub fn is_empty(&self) -> bool {`

- [`horizon`](terrain.rs) — Walks back towards the sun from the cell under `(px, py)` and returns what it finds.
  - Signature: `pub fn horizon(&self, px: f64, py: f64, light: &ShadowProjection, box_height: f64, tile_width: f64) -> Horizon {`

- [`receiver_point`](terrain.rs) — Where a pixel of an upright sprite is in the world, so the ground's horizon can be asked about it.
  - Signature: `pub fn receiver_point( foot: ShadowPoint, screen_foot: (f64, f64), screen: (f64, f64), light: &ShadowProjection, tile_width: f64, box_height: f64, ) -> ShadowPoint {`

#### Constants

- [`TERRAIN_RAY_REACH`](terrain.rs) — How far back along the light the ground is searched, in tiles.
  - Declaration: `pub const TERRAIN_RAY_REACH: f64 = 12.0;`

- [`CLEAR`](terrain.rs) — A horizon that shades nothing, for a point the walk never found ground for.
  - Declaration: `pub const CLEAR: Self = Self { elevation: f64::NEG_INFINITY, width: 0.1 };`


### `volume.rs`

The solid volume of an entity, sampled from the kit shapes its sprite was rendered with
(`artifacts/vox/clay/vox_shadow.py` → `lib/content/volumes/shadow-volumes.bin`). The ground bake uses
its precomputed shadow instead of the sprite's cutout: the first time a bake asks for it under a
light, `volume_stamp` projects the columns towards the sun over flat ground and the client
keeps it (`ShadowScene::stamps`, emptied when the phase changes); after that each chunk only copies it. Why not the cutout: it mixes up
depth with height and does not know on which side of the entity a branch lies, so its shadow
came away from the entity. Shadows on other entities, faces and the player still
read silhouettes.

#### Types

- [`ShadowVolume`](volume.rs) — Columns of 1/32 of a tile with up to two solid stretches each (in blocks), its box and its highest point.
- [`VolumeColumn`](volume.rs) — One column of a volume: a square of ground and up to two runs of solid height over it.
- [`GroundCast`](bake.rs) — What a `ShadowCaster` leaves on the ground: its silhouette, a volume (only the anchor cell) or nothing (the other cells of an entity with a volume).
- [`CasterShapes`](bake.rs) — What a caster's index resolves to: its silhouette and, for [`GroundCast::Volume`], its stamp.
- [`ShadowStamp`](bake.rs) — The shadow of a volume under a light, in texels of the map, with its area in tiles relative to the entity's cell.
- [`volume_stamp`](bake.rs) — Lays `volume`'s shadow on flat ground at its own level, as a stamp at `pixels_per_tile`.

#### Functions and methods

- [`parse_shadow_volumes`](volume.rs) — Reads the volumes file; it turns the model's axes (x down-right = world −y, and y down-left = world −x, anchor on the last tile) into the world's.
  - Signature: `pub fn parse_shadow_volumes(bytes: &[u8]) -> Result<Vec<(String, ShadowVolume)>, String> {`

- [`shadow_box`](volume.rs) — The box, in world tiles, that this volume's shadow can cover when it stands on `foot`.
  - Signature: `pub fn shadow_box( &self, foot: (f64, f64), deepest: f64, light: &ShadowProjection, metrics: (f64, f64), ) -> (f64, f64, f64, f64) {`
- [`VolumeColumn::runs`](volume.rs) — The runs of the volume's column.
  - Signature: `pub fn runs(&self) -> &[(f64, f64)] {`
- [`ShadowVolume::new`](volume.rs) — An empty shadow volume.
  - Signature: `pub fn new(column: f64, columns: Vec<VolumeColumn>) -> Self {`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `bake.rs`

#### Internal functions

- [`within`](bake.rs) — The steps `0..=steps` of a walk starting at `from` and moving by `step` that stay in `[low, high]`.
  - Signature: `fn within(from: f64, step: f64, low: f64, high: f64, steps: u32) -> Option<(u32, u32)> {`

- [`meet`](bake.rs) — The steps both runs hold, or `None` when they share none.
  - Signature: `fn meet(one: (u32, u32), other: (u32, u32)) -> Option<(u32, u32)> {`

- [`horizon_lattice_shape`](bake.rs) — Lays the shadow the ground casts on itself over every texel.
  - Signature: `fn horizon_lattice_shape(map: &ShadowMap) -> (u32, u32, u32) {`

- [`horizon_rows`](bake.rs) — Walks `rows` rows of the horizon lattice back to the sun, starting at `from`, and appends them to `out`.
  - Signature: `fn horizon_rows( map: &ShadowMap, ground: &HeightField, light: &ShadowProjection, metrics: BoxMetrics, from: u32, rows: u32, out: &mut Vec<Horizon>, ) -> u32 {`

- `lay_stamp` — Copies the precomputed shadow to the map, one pass per terrain level: on lower ground it slides down the light as far as the drop reaches (rounded to a texel), and it only writes the columns of that level. Approximation: on a step the shadow does not stretch, and what a taller column buries still casts.

- `stamp_swept_square` — Fills the texels whose centre is swept by a square slid along the light (line by line, without sampling).

- [`lay_terrain_rows`](bake.rs) — Lays the ground's own shadow over `rows` rows of columns, starting at the row `from` of the map's area.
  - Signature: `fn lay_terrain_rows( map: &mut ShadowMap, lattice: &[Horizon], levels: &LevelCache, from: i32, rows: i32, ) -> i32 {`

- [`clear_columns_without_ground`](bake.rs) — Blanks the square of every column the world has no ground for.
  - Signature: `fn clear_columns_without_ground(map: &mut ShadowMap, levels: &LevelCache) {`

- [`new`](bake.rs) — Builds the level cache of `area` by sampling `level_at` per column.
  - Signature: `fn new(area: MapArea, level_at: ReceivingLevel<'_>) -> Self {`

- [`at`](bake.rs) — Coverage in `[0, 1]` at `(u, v)`, both in `[0, 1]` over the artwork, `(0, 0)` being its top left corner.
  - Signature: `fn at(&self, x: i32, y: i32) -> Option<f64> {`

- [`any`](bake.rs) — Whether the cache holds at least one finite level.
  - Signature: `fn any(&self) -> bool {`

- [`lay_caster`](bake.rs) — Lays one caster's silhouette over every texel its shadow can reach.
  - Signature: `fn lay_caster( map: &mut ShadowMap, caster: &ShadowCaster, light: &ShadowProjection, tile_width: f64, box_height: f64, levels: &mut LevelCache, silhouette_of: SilhouetteOf<'_, '_>, ) {`

- [`shadow_box`](bake.rs) — The box the shadow of `laid` covers once a lift has moved it `shift` tiles down the light.
  - Signature: `fn shadow_box(laid: &[(f64, f64); 4], shift: f64, light: &ShadowProjection) -> WorldBox {`

- [`union`](bake.rs) — The box that joins `a` and `b` (lowest and highest per axis).
  - Signature: `fn union(a: WorldBox, b: WorldBox) -> WorldBox {`

- [`columns_touched`](bake.rs) — The columns of `area` that `box` overlaps, or `None` when it misses the area altogether.
  - Signature: `fn columns_touched(area: MapArea, world: WorldBox) -> Option<(i32, i32, i32, i32)> {`

- [`texels_of`](bake.rs) — The texels of one column's square that `box` overlaps, clamped to the map.
  - Signature: `fn texels_of( map: &ShadowMap, column_x: i32, column_y: i32, world: WorldBox, ) -> Option<(u32, u32, u32, u32)> {`

- [`blur_across_rows`](bake.rs) — The first pass of the blur, across the map, walking `rows` rows from `from` so that it shares the frame with the game; returns the rows walked.
  - Signature: `fn blur_across_rows( map: &mut ShadowMap, radius: u32, levels: &LevelCache, from: u32, rows: u32, ) -> u32 {`

- [`blur_across_within_levels`](bake.test.rs) — The whole first pass of the blur, never reading across a step in the terrain; only the tests use it (it lives in `bake.test.rs`).
  - Signature: `fn blur_across_within_levels(map: &mut ShadowMap, radius: u32, levels: &LevelCache) {`

- [`blur_down_rows`](bake.rs) — The second pass of the blur, down the map, walking `rows` rows from `job`'s cursor so that it shares the frame with the game; returns the rows walked.
  - Signature: `fn blur_down_rows( map: &mut ShadowMap, span: usize, levels: &LevelCache, job: &mut BlurDownJob, rows: u32, ) -> u32 {`

- [`blur_down_within_levels`](bake.test.rs) — The whole second pass of the blur; only the tests use it (it lives in `bake.test.rs`).
  - Signature: `fn blur_down_within_levels(map: &mut ShadowMap, span: usize, levels: &LevelCache) {`

- [`mark_cuts`](bake.rs) — Marks the cuts (first/last row, or every `per_tile` when `flush` asks for it).
  - Signature: `fn mark_cuts(cuts: &mut [bool], per_tile: usize, flush: impl Fn(usize) -> bool) {`

- [`full_window_means`](bake.rs) — Every quotient a full window of the blur can come to, worked out once.
  - Signature: `fn full_window_means(span: usize) -> Vec<u8> {`

- [`window_mean`](bake.rs) — The mean of `line` over `at ± span`, with the ends clamped and `means` for a full window.
  - Signature: `fn window_mean(line: &[u8], at: usize, span: usize, means: &[u8]) -> u8 {`

- [`mean`](bake.rs) — The mean of `line` over `at ± span`, with the ends clamped.
  - Signature: `fn mean(line: &[u8], at: usize, span: usize) -> u8 {`

#### Internal constants

- [`HORIZON_ROWS_PER_STEP`](bake.rs) — Lattice rows walked, and rows of columns shaded, in one piece of work.
  - Declaration: `const HORIZON_ROWS_PER_STEP: u32 = 8;`

- [`TERRAIN_ROWS_PER_STEP`](bake.rs) — Rows of terrain columns projected per work step.
  - Declaration: `const TERRAIN_ROWS_PER_STEP: i32 = 4;`

- [`BLUR_ROWS_PER_STEP`](bake.rs) — Rows walked per step in the blur's first pass (across the map).
  - Declaration: `const BLUR_ROWS_PER_STEP: u32 = 128;`

- [`BLUR_DOWN_ROWS_PER_STEP`](bake.rs) — Rows walked per step in the blur's second pass (down the map).
  - Declaration: `const BLUR_DOWN_ROWS_PER_STEP: u32 = 64;`

#### Internal types

- [`BlurDownJob`](bake.rs) — The rolling state of the blur's second pass (ring of rows, running sums, cuts at level changes), which travels between steps so that the blur walks the map by windows of rows and not in a single step.
  - Declaration: `struct BlurDownJob {`

- [`TERRAIN_SAMPLES_PER_TILE`](bake.rs) — How often across a tile the ground's horizon is asked about.
  - Declaration: `const TERRAIN_SAMPLES_PER_TILE: u32 = 3;`

### `terrain.rs`

#### Internal functions

- [`level`](terrain.rs) — Height at `(x, y)`; `NEG_INFINITY` outside the field.
  - Signature: `fn level(&self, x: i32, y: i32) -> f64 {`

- [`signum`](terrain.rs) — Sign of `value`: `−1`, `0` or `1`.
  - Signature: `fn signum(value: f64) -> i32 {`

#### Internal constants

- [`SURFACE_BIAS`](terrain.rs) — How far under the horizon a surface has to be before it counts as shaded, in blocks.
  - Declaration: `const SURFACE_BIAS: f64 = 0.04;`

### `patch.rs`

Patching part of a chunk's baked map: when something leaves the world, only the columns where its shadow could fall are baked again, in a small map, and copied over the chunk's map, instead of baking the whole chunk.

- [`chunk_map_area`](patch.rs) — The map a chunk's bake covers: its columns and the margin around them.
  - Signature: `pub fn chunk_map_area(coord: ChunkCoord) -> MapArea {`
- [`patch_of`](patch.rs) — The patch `coord`'s map needs for the stale columns `stale`, or `None` when they do not touch it. `inner` are the columns copied (the stale ones inside the chunk's map) and `baked` the ones baked: `inner` and one tile around, so that the blur at the edge reads the same as the chunk's bake, without leaving its map.
  - Signature: `pub fn patch_of(coord: ChunkCoord, stale: WorldRect) -> Option<MapPatch> {`
- [`copy_patch`](patch.rs) — The texels of `inner` out of `map` (baked over a larger area), and where they land.
  - Signature: `pub fn copy_patch(map: &ShadowMap, inner: MapArea, chunk_map: MapArea) -> PatchCopy {`
- [`MapPatch`](patch.rs) — The part of one chunk's map a patch bakes again.
- [`PatchCopy`](patch.rs) — Texels to copy over a chunk's map: `width` × `height` of them, row by row, landing at `(x, y)`.

### `fire.rs`

#### Functions and methods

- [`fire_projection`](fire.rs) — How a fire at `fire` (cell-centre tiles) lays the shadow of a caster standing at `foot`.
  - Signature: `pub fn fire_projection(foot: (f64, f64), fire: (f64, f64)) -> Option<ShadowProjection> {`
- [`fire_shadow_strength`](fire.rs) — How dark a fire's shadow is at `distance` tiles from the fire, `0.0..=1.0`: full over the inner half.
  - Signature: `pub fn fire_shadow_strength(distance: f64) -> f64 {`

#### Constants

- [`FIRE_SHADOW_REACH`](fire.rs) — How far a fire's light reaches over the ground, in tiles. Beyond it nothing is shaded.
  - Declaration: `pub const FIRE_SHADOW_REACH: f64 = 3.6;`
