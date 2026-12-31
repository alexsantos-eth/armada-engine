# Projection

This domain converts grid coordinates and elevation between the isometric world and the screen. It gathers the projection formulas so that no client reproduces different conventions.

The functions must say clearly which way they convert and keep enough precision for picking, sorting and the camera. Shared geometric parameters belong here when they describe the isometric model, not one particular resolution.

It does not ask for the world's state or know the size of a window. Framing and screen interaction belong to the camera and the client.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `geometry.rs`

#### Functions and methods

- [`project_block`](geometry.rs) — Projects a block from world coordinates to the isometric screen space.
  - Signature: `pub fn project_block(point: GridPoint, elevation: f64, config: ProjectionConfig) -> ProjectedBlock {`

- [`project_grid_point`](geometry.rs) — Projects a grid point from world coordinates to the isometric screen space.
  - Signature: `pub fn project_grid_point(point: GridPoint, config: ProjectionConfig) -> ScreenPoint {`

- [`unproject_screen_delta`](geometry.rs) — Inverts the projection to turn a screen delta into grid space.
  - Signature: `pub fn unproject_screen_delta(delta: ScreenPoint, config: ProjectionConfig) -> GridPoint {`
