# Scene order

This domain computes stable depth keys, layers and streaming budgets. It defines the logical order isometric elements must be shown in, whatever backend draws them.

It also decides the player's occlusion (`iso_engine_core::scene_order`): which sprites cover them —they are drawn later and their art, measured with a `CoverMask`, falls over the player's box— and how much each one lightens while it lasts (`OcclusionFades`, 200 ms each way). They are pure rules over screen rectangles and keys; the client provides the rectangles and draws the result.

Keys must be comparable, reproducible and enough to avoid ambiguity between overlapping elements. Budgets express data decisions, not particular GPU performance settings.

It does not sort commands of a graphics library or manage buffers. The renderer consumes the computed keys.


**Engine.** The depth key, the streaming budgets and the player's occlusion (`CoverMask`, `OcclusionFades`) live in the isometric engine, `iso_engine_core::scene_order` ([mod.md](../../../../../engine/crates/iso-engine-core/src/scene_order/mod.md)), and this module re-exports them: the game uses them as before, as `iso::scene_order`. Only what belongs to Armada stays here.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `frame_selection.rs`

#### Functions and methods

- [`select_player_frame`](frame_selection.rs) — Picks the sheet and the column with the priority swim, climb, flip, jump, gather, idle and walk. When gathering, [`GatherInput`](frame_selection.rs) gives the sheet of the blow (`PlayerSheet::Gather`) at the column of the share of the blow done (`swing`, from 0 to 1). In the water [`SwimInput`](frame_selection.rs) rules: the swimming sheet, with the column of floating, that of the crawl or that of diving. In the air, [`FlipInput`](frame_selection.rs) wins over the jumping poses: the flip's sheet, at the column marked by the share of the turn done.
  - Signature: `pub fn select_player_frame(input: PlayerFrameInput) -> PlayerFrame {`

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
