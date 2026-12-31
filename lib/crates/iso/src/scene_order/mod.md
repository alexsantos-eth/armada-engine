# Scene order

This domain computes stable depth keys, layers and streaming budgets. It defines the logical order isometric elements must be shown in, whatever backend draws them.

It also decides the player's occlusion (`occlusion.rs`): which sprites cover them —they are drawn later and their art, measured with a `CoverMask`, falls over the player's box— and how much each one lightens while it lasts (`OcclusionFades`, 200 ms each way). They are pure rules over screen rectangles and keys; the client provides the rectangles and draws the result.

Keys must be comparable, reproducible and enough to avoid ambiguity between overlapping elements. Budgets express data decisions, not particular GPU performance settings.

It does not sort commands of a graphics library or manage buffers. The renderer consumes the computed keys.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `budgets.rs`

#### Constants

- [`CHUNK_LOAD_RADIUS`](budgets.rs) — Chunks needed around each focus chunk (`stream()`): the ring a shown chunk needs for its edges.
  - Declaration: `pub const CHUNK_LOAD_RADIUS: i32 = 1;`

- [`CHUNK_PREFETCH_RADIUS`](budgets.rs) — Radius of chunks to ask for ahead of time around the area of interest.
  - Declaration: `pub const CHUNK_PREFETCH_RADIUS: i32 = 2;`

- [`CHUNK_KEEP_RADIUS`](budgets.rs) — Radius of chunks to keep around the area of interest.
  - Declaration: `pub const CHUNK_KEEP_RADIUS: i32 = 3;`

- [`CHUNKS_LOADED_PER_FRAME`](budgets.rs) — How many chunks may be loaded in one frame.
  - Declaration: `pub const CHUNKS_LOADED_PER_FRAME: i32 = 1;`

- [`CHUNKS_SHOWN_PER_FRAME`](budgets.rs) — How many chunks may become visible in one frame.
  - Declaration: `pub const CHUNKS_SHOWN_PER_FRAME: i32 = 1;`

- [`CHUNKS_HIDDEN_PER_FRAME`](budgets.rs) — How many hidden chunks may be processed in one frame.
  - Declaration: `pub const CHUNKS_HIDDEN_PER_FRAME: i32 = 1;`

### `frame_selection.rs`

#### Functions and methods

- [`select_player_frame`](frame_selection.rs) — Picks the sheet and the column with the priority swim, climb, flip, jump, gather, idle and walk. When gathering, [`GatherInput`](frame_selection.rs) gives the sheet of the blow (`PlayerSheet::Gather`) at the column of the share of the blow done (`swing`, from 0 to 1). In the water [`SwimInput`](frame_selection.rs) rules: the swimming sheet, with the column of floating, that of the crawl or that of diving. In the air, [`FlipInput`](frame_selection.rs) wins over the jumping poses: the flip's sheet, at the column marked by the share of the turn done.
  - Signature: `pub fn select_player_frame(input: PlayerFrameInput) -> PlayerFrame {`

### `occlusion.rs`

#### Types

- [`Occludee`](occlusion.rs) — What must stay visible: its box on screen and the key it is drawn with.
  - Declaration: `pub struct Occludee {`

- [`CoverMask`](occlusion.rs) — Where a sprite's art is solid, on a coarse grid over its frame: what its rectangle does not say about the corners of a crown or the slope of a roof.
  - Declaration: `pub struct CoverMask {`

- [`OcclusionFades`](occlusion.rs) — The fade of every sprite that hides the player or is still coming back from hiding it.
  - Declaration: `pub struct OcclusionFades {`

#### Functions and methods

- [`hidden_by`](occlusion.rs) — Whether a sprite drawn with `key` and lying over `share` of this hides it: it is drawn later.
  - Signature: `pub fn hidden_by(&self, key: DrawKey, share: f64) -> bool {`

- [`cover_share`](occlusion.rs) — The share of `subject`'s area that `over` lies on, in `[0, 1]`.
  - Signature: `pub fn cover_share(subject: SpriteLayout, over: SpriteLayout) -> f64 {`

- [`bounding_layout`](occlusion.rs) — The upright box around `points`, for a band of a sprite; `None` without points.
  - Signature: `pub fn bounding_layout(points: &[(f64, f64)]) -> Option<SpriteLayout> {`

- [`from_alpha`](occlusion.rs) — Reads the mask of a frame of `width` × `height` pixels with alpha `alpha_at(x, y)`: a cell is solid when most of the nine pixels it probes are over half alpha.
  - Signature: `pub fn from_alpha(width: u32, height: u32, alpha_at: impl Fn(u32, u32) -> u8) -> Self {`

- [`solid_at`](occlusion.rs) — Whether the artwork is solid `along` its width and `down` its height, both in `[0, 1)`.
  - Signature: `pub fn solid_at(&self, along: f64, down: f64) -> bool {`

- [`share_over`](occlusion.rs) — Share of `subject` covered by the art drawn at `sprite`, counting only what falls inside `within` (a tile's band); it probes `OCCLUDEE_PROBES` points.
  - Signature: `pub fn share_over( &self, subject: SpriteLayout, sprite: SpriteLayout, within: SpriteLayout, ) -> f64 {`

- [`begin`](occlusion.rs) — Opens a frame `elapsed_ms` after the last: forgets what was not drawn in it and what has fully come back.
  - Signature: `pub fn begin(&mut self, elapsed_ms: f64) {`

- [`opacity`](occlusion.rs) — Opacity sprite `id` is drawn with this frame; it moves it towards `OCCLUDER_OPACITY` while `covering` and back to `1.0` when not. One call per sprite and frame.
  - Signature: `pub fn opacity(&mut self, id: &str, covering: bool) -> f64 {`

- [`is_idle`](occlusion.rs) — Whether nothing is faded or fading.
  - Signature: `pub fn is_idle(&self) -> bool {`

#### Constants

- [`OCCLUSION_FADE_MS`](occlusion.rs) — How long an occluder takes to fade out of the way, and to come back.
  - Declaration: `pub const OCCLUSION_FADE_MS: f64 = 200.0;`

- [`OCCLUDER_OPACITY`](occlusion.rs) — How much of itself an occluder keeps while the player stands behind it.
  - Declaration: `pub const OCCLUDER_OPACITY: f64 = 0.4;`

- [`OCCLUSION_MIN_COVER`](occlusion.rs) — The share of the player's box a sprite has to lie over before it counts as hiding it.
  - Declaration: `pub const OCCLUSION_MIN_COVER: f64 = 0.2;`

- [`COVER_MASK_CELLS`](occlusion.rs) — How many cells a [`CoverMask`] has along each side, at most.
  - Declaration: `pub const COVER_MASK_CELLS: u32 = 24;`

- [`OCCLUDEE_PROBES`](occlusion.rs) — The grid of points the player's box is probed at, across and down.
  - Declaration: `pub const OCCLUDEE_PROBES: (u32, u32) = (6, 10);`

### `order.rs`

#### Functions and methods

- [`get_draw_depth`](order.rs) — Depth of a projected block or one tile of a footprint.
  - Signature: `pub fn get_draw_depth( base_screen_y: f64, elevation: f64, x: f64, tile_height: f64, tile: i32, axis: LengthAxis, ) -> f64 {`

- [`compare_draw_keys`](order.rs) — Order for a stable sort. The inputs are finite projected depths of the scene. Depth is compared rounded to 1e-7, so two depths equal but for floating-point noise tie and the layer decides (the ground does not cover a piece of sprite because of rounding).
  - Signature: `pub fn compare_draw_keys(a: &DrawKey, b: &DrawKey) -> Ordering {`

### `poses.rs`

#### Functions and methods

- [`jump_pose`](poses.rs) — Jump pose for `phase` by the `poses` table (or `None` when there is none).
  - Signature: `pub fn jump_pose(phase: JumpPhase, poses: JumpPoses) -> Option<i32> {`

- [`climb_pose`](poses.rs) — Equal-length sections of a climb, clamped to its first and last columns.
  - Signature: `pub fn climb_pose(progress: f64, frames: i32) -> i32 {`

- [`idle_pose`](poses.rs) — Idle column after real elapsed milliseconds, looping once per period.
  - Signature: `pub fn idle_pose(ms: f64, frames: i32, period: f64) -> i32 {`

- [`walk_pose`](poses.rs) — Walk column by distance, including backwards pedalling; zero is standing.
  - Signature: `pub fn walk_pose(distance: f64, frames: i32, stride: f64) -> i32 {`

- [`swim_pose`](poses.rs) — Swimming column by distance swum: one crawl cycle every `stride` columns, shared out among the columns between floating (the first) and diving (the last).
  - Signature: `pub fn swim_pose(distance: f64, columns: i32, stride: f64) -> i32 {`

- [`swim_dive_pose`](poses.rs) — The column a swimmer under the surface is drawn with: the last one of the sheet.
  - Signature: `pub fn swim_dive_pose(columns: i32) -> i32 {`

- [`flip_pose`](poses.rs) — Flip column by the share of the turn done, from `0.0` to `1.0`: the sheet's columns are the equal steps of a whole turn.
  - Signature: `pub fn flip_pose(turned: f64, columns: i32) -> i32 {`

#### Constants

- [`SWIM_FLOAT_POSE`](poses.rs) — The column of the swim sheet the figure treads water in: the first one.
  - Declaration: `pub const SWIM_FLOAT_POSE: i32 = 0;`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `budgets.rs`

#### Internal constants

- [`_`](budgets.rs) — Compile-time asserts of the budgets: load > 0 and load ≤ prefetch ≤ keep.
  - Declaration: `const _: () = {`
