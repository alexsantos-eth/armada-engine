# Camera

This domain models the camera as game state: focus, movement, projection to the screen and the choice of visible chunks. It decides which region to look at without depending on a window, an input device or a graphics API.

The maths must be deterministic and work with the crate's spatial types. Visibility describes a query about the world, not a rendering command.

It does not create cameras of an external library, draw or apply GPU transforms. The client adapts these results to its visual backend.


**Engine.** The geometry of the camera and the visibility of chunks live in the isometric engine, `iso_engine_core::camera` ([mod.md](../../../../../engine/crates/iso-engine-core/src/camera/mod.md)), and this module re-exports them: the game uses them as before, as `iso::camera`. Only what belongs to Armada stays here.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `focus.rs`

#### Functions and methods

- [`new`](focus.rs) — A focus already settled on the top `at` stands on, so a session does not open with a swoop.
  - Signature: `pub fn new(at: &PlayerRenderPosition) -> Self {`

- [`level`](focus.rs) — The level it shows now, in blocks above elevation zero: what the last [`advance`](Self::advance) returned.
  - Signature: `pub fn level(&self) -> f64 {`

- [`aim_level`](focus.rs) — The level it is heading for, before any chase: the top under the player, its feet while they are lower.
  - Signature: `pub fn aim_level(&self) -> f64 {`

- [`rising`](focus.rs) — Whether it is still rising onto a higher top, so the camera has somewhere.
  - Signature: `pub fn rising(&self) -> bool {`

- [`advance`](focus.rs) — The level to show for the player at `at`, `elapsed_ms` real milliseconds after the last frame.
  - Signature: `pub fn advance( &mut self, at: &PlayerRenderPosition, motion: PlayerMotionType, elapsed_ms: f64, smooth_ms: f64, ) -> f64 {`

- [`ground`](focus.rs) — [`Self::advance`] as the ground point the camera centres on: the point on the ground at the shown level.
  - Signature: `pub fn ground( &mut self, at: &PlayerRenderPosition, motion: PlayerMotionType, elapsed_ms: f64, projection: ProjectionConfig, ) -> GridPoint {`

#### Constants

- [`CAMERA_RISE_MS_PER_BLOCK`](focus.rs) — Real milliseconds the camera takes to rise one block onto a higher top the player did not climb.
  - Declaration: `pub const CAMERA_RISE_MS_PER_BLOCK: f64 = PLAYER_CLIMB_MS;`

- [`CAMERA_LEVEL_SMOOTH_MS`](focus.rs) — How long the level a camera shows takes to settle on the level it aims at, in real milliseconds.
  - Declaration: `pub const CAMERA_LEVEL_SMOOTH_MS: f64 = 65.0;`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `focus.rs`

#### Internal constants

- [`LEVEL_SNAP`](focus.rs) — Blocks under which the level a camera shows settles on the level it aims at, once it is barely moving.
  - Declaration: `const LEVEL_SNAP: f64 = 0.002;`

- [`LEVEL_SNAP_SPEED`](focus.rs) — Blocks a second under which the spring counts as stopped, for the settle above.
  - Declaration: `const LEVEL_SNAP_SPEED: f64 = 0.05;`

