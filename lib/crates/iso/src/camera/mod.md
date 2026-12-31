# Camera

This domain models the camera as game state: focus, movement, projection to the screen and the choice of visible chunks. It decides which region to look at without depending on a window, an input device or a graphics API.

The maths must be deterministic and work with the crate's spatial types. Visibility describes a query about the world, not a rendering command.

It does not create cameras of an external library, draw or apply GPU transforms. The client adapts these results to its visual backend.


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

### `geometry.rs`

#### Functions and methods

- [`screen_to_ground`](geometry.rs) — Projects a screen `point` to the ground plane through the camera.
  - Signature: `pub fn screen_to_ground( camera: Camera, viewport: ScreenSize, point: ScreenPoint, projection: ProjectionConfig, ) -> GridPoint {`

- [`camera_transform`](geometry.rs) — The full world→screen transform (projection × camera) for `viewport`.
  - Signature: `pub fn camera_transform( camera: Camera, viewport: ScreenSize, projection: ProjectionConfig, ) -> CameraTransform {`

- [`ground_point_below`](geometry.rs) — Ground point shown at the same screen height as a point raised above elevation zero.
  - Signature: `pub fn ground_point_below( point: GridPoint, elevation: f64, projection: ProjectionConfig, ) -> GridPoint {`

- [`follow_camera`](geometry.rs) — Follows `target` with the half-life `CAMERA_FOLLOW_HALF_LIFE_MS` (`elapsed_ms`), without snaps.
  - Signature: `pub fn follow_camera( camera: Camera, target: GridPoint, elapsed_ms: f64, limits: CameraLimits, half_life_ms: f64, ) -> Camera {`

#### Constants

- [`CAMERA_FOLLOW_HALF_LIFE_MS`](geometry.rs) — The half-life, in milliseconds, that smooths the camera's following.
  - Declaration: `pub const CAMERA_FOLLOW_HALF_LIFE_MS: f64 = 90.0;`

### `visibility.rs`

#### Functions and methods

- [`cull_rect`](visibility.rs) — The useful drawing rectangle: the viewport grown by `margin` (a fraction) on each side.
  - Signature: `pub fn cull_rect(viewport: ScreenSize, margin: f64) -> ScreenRect {`

- [`needs_cull`](visibility.rs) — Whether culling has to be computed again: first framing, a change of zoom, or a camera moved past the margin.
  - Signature: `pub fn needs_cull( previous: Option<Camera>, camera: Camera, viewport: ScreenSize, projection: ProjectionConfig, margin: f64, ) -> bool {`

- [`visible_chunks`](visibility.rs) — Chunks intersecting the view, including raised terrain/entities and low water.
  - Signature: `pub fn visible_chunks( camera: Camera, viewport: ScreenSize, projection: ProjectionConfig, margin: f64, ) -> Vec<ChunkCoord> {`

#### Constants


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `focus.rs`

#### Internal constants

- [`LEVEL_SNAP`](focus.rs) — Blocks under which the level a camera shows settles on the level it aims at, once it is barely moving.
  - Declaration: `const LEVEL_SNAP: f64 = 0.002;`

- [`LEVEL_SNAP_SPEED`](focus.rs) — Blocks a second under which the spring counts as stopped, for the settle above.
  - Declaration: `const LEVEL_SNAP_SPEED: f64 = 0.05;`

### `geometry.rs`

#### Internal functions

- [`clamp_camera`](geometry.rs) — Clamps `camera` to the limits (position and zoom).
  - Signature: `fn clamp_camera(camera: Camera, limits: CameraLimits) -> Camera {`

- [`offset_on_ground`](geometry.rs) — Moves a ground point by a screen delta under `camera`.
  - Signature: `fn offset_on_ground(camera: Camera, delta: ScreenPoint, projection: ProjectionConfig) -> GridPoint {`

#### Internal constants

- [`FOLLOW_SNAP_DISTANCE`](geometry.rs) — The distance at which the camera snaps to its target while following.
  - Declaration: `const FOLLOW_SNAP_DISTANCE: f64 = 1e-3;`

### `visibility.rs`

#### Internal constants

- [`CHUNK_VIEW_RISE`](visibility.rs) — How far the visible window of chunks rises above the camera's focus.
  - Declaration: `const CHUNK_VIEW_RISE: f64 = 10.0;`

- [`CHUNK_VIEW_DROP`](visibility.rs) — How far the visible window of chunks drops below the camera's focus.
  - Declaration: `const CHUNK_VIEW_DROP: f64 = 4.0;`
