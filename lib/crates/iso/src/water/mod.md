# Water

This domain computes how water surfaces receive, bound and clip reflections as pure geometry. It provides spatial data so that different views draw water consistently.

Operations must stay independent of textures and render targets and use the coordinate conventions shared by grid and projection. The results must not change the world.

The smear (blur) of the reflection is geometry too: the domain says how many copies it splits into, how far down each one goes and with what opacity it is composed, and the client only draws them.

The distance to the shore (`ShoreField`) lives here too: a distance transform over the visible tiles, from which the client takes the depth gradient and the edge of the foam.

It creates no shader effects or reflection views. The client turns the computed geometry into visual resources.


## Public API

### `shore.rs`

- [`ShoreField`](shore.rs) — The distance to the shore of each tile of a rectangle of the world; `ShoreField::new(min, max, open)`, `cell(x, y)`, `corner(x, y)` (0 at the water line, limited to `SHORE_REACH`) and `corners(x, y)` (the four corners of a tile).
- [`SHORE_REACH`](shore.rs) — The farthest a point is told to be from the shore, in cells: past it the water is plain deep.


The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

#### Functions and methods

- [`ShoreField::new`](shore.rs) — The field over `min..=max` (corners included).
  - Signature: `pub fn new(min: (i32, i32), max: (i32, i32), open: impl Fn(i32, i32) -> bool) -> Self {`
- [`ShoreField::cell`](shore.rs) — The distance of cell `(x, y)` to the shore, in cells; a cell past [`SHORE_REACH`] reads half a cell more.
  - Signature: `pub fn cell(&self, x: i32, y: i32) -> f32 {`
- [`ShoreField::corner`](shore.rs) — The distance to the shore at the lattice corner `(x, y)`, the point shared by the cells `(x - 1, y - 1)`.
  - Signature: `pub fn corner(&self, x: i32, y: i32) -> f32 {`
- [`ShoreField::corners`](shore.rs) — The four corners of cell `(x, y)`, from the one towards the camera, clockwise.
  - Signature: `pub fn corners(&self, x: i32, y: i32) -> [f32; 4] {`

### `reflection.rs`

#### Functions and methods

- [`waterline`](reflection.rs) — Screen `y` of the water's surface under something standing on `feet_y`, in pixels.
  - Signature: `pub fn waterline(feet_y: f64, elevation: f64, level: f64, box_height: f64) -> f64 {`

- [`mirror_sprite`](reflection.rs) — The reflection of the sprite drawn into `layout`: the same drawing upside down about `waterline`.
  - Signature: `pub fn mirror_sprite( layout: SpriteLayout, waterline: f64) -> ReflectedSprite {`

- [`lay_on_water`](reflection.rs) — A sprite that is already drawn as the water shows it, unflipped: its feet at the caster's.
  - Signature: `pub fn lay_on_water(layout: SpriteLayout, drop: f64) -> ReflectedSprite {`

- [`cell_top`](reflection.rs) — The four corners of a cell's top face on screen, from the corner towards the camera.
  - Signature: `pub fn cell_top(cell: (i32, i32), level: f64, projection: ProjectionConfig) -> [(f64, f64); 4] {`

- [`reflection_cells`](reflection.rs) — The cells whose tops a reflection could fall on, as inclusive `((min_x, min_y), (max_x, max_y))`.
  - Signature: `pub fn reflection_cells( sprite: &ReflectedSprite, level: f64, projection: ProjectionConfig, ) -> Option<((i32, i32), (i32, i32))> {`

- [`blur_radius`](reflection.rs) — How wide the water smears a reflection hanging `depth` pixels below its surface, in pixels.
  - Signature: `pub fn blur_radius(depth: f64) -> f64 {`

- [`blur_taps`](reflection.rs) — The copies a smear `radius` pixels wide is drawn as, from the reflection itself downwards.
  - Signature: `pub fn blur_taps(radius: f64) -> [BlurTap; BLUR_TAPS] {`

- [`smear_sprite`](reflection.rs) — The same reflection drawn `by` pixels deeper in the water.
  - Signature: `pub fn smear_sprite(sprite: &ReflectedSprite, by: f64) -> ReflectedSprite {`

- [`piece_depth`](reflection.rs) — How far below `surface` a piece of a reflection hangs, in pixels, taken at its middle.
  - Signature: `pub fn piece_depth(piece: &ReflectionPiece, surface: f64) -> f64 {`

- [`reflection_piece`](reflection.rs) — The part of `sprite` that falls on the cell top `cell`, or `None` when none of it does.
  - Signature: `pub fn reflection_piece( sprite: &ReflectedSprite, cell: &[(f64, f64); 4], ) -> Option<ReflectionPiece> {`


#### Types

- [`BlurTap`](reflection.rs) — One of the copies a reflection is smeared into: how much deeper it is drawn and with what opacity over the previous copies. `alpha` 0 is a copy that smear does not need.
  - Signature: `pub struct BlurTap { pub offset: f64, pub alpha: f64, }`

#### Constants

- [`BLUR_TAPS`](reflection.rs) — How many copies of a reflection the water's broken surface may smear it into.
  - Declaration: `pub const BLUR_TAPS: usize = 5;`

- [`MAX_REFLECTION_CELLS`](reflection.rs) — How many cells from the first a reflection is followed, along either axis.
  - Declaration: `pub const MAX_REFLECTION_CELLS: i32 = 24;`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `reflection.rs`

#### Internal functions

- [`clip`](reflection.rs) — Cuts `polygon` down to the inner side of the edge from `from` to `to`, in place.
  - Signature: `fn clip(polygon: &mut Vec<(f64, f64)>, from: (f64, f64), to: (f64, f64), turn: f64) {`

- [`area`](reflection.rs) — The signed area of a polygon, positive when it is wound one way and negative the other.
  - Signature: `fn area(polygon: &[(f64, f64)]) -> f64 {`

#### Internal constants

- [`BLUR_AT_SURFACE`](reflection.rs) — How far the water smears what it mirrors right at its surface, in pixels.
  - Declaration: `const BLUR_AT_SURFACE: f64 = 2.5;`

- [`BLUR_PER_PIXEL`](reflection.rs) — How much wider the smear grows for every pixel a reflection hangs below the surface.
  - Declaration: `const BLUR_PER_PIXEL: f64 = 0.11;`

- [`MAX_BLUR`](reflection.rs) — How wide the smear ever grows, in pixels.
  - Declaration: `const MAX_BLUR: f64 = 22.0;`

- [`BLUR_SPACING`](reflection.rs) — How far apart the copies of a smear are drawn, in pixels: a narrow smear takes fewer of them.
  - Declaration: `const BLUR_SPACING: f64 = 4.0;`

- [`MIN_PIECE_AREA`](reflection.rs) — Screen area, in pixels, below which a piece is dropped rather than drawn.
  - Declaration: `const MIN_PIECE_AREA: f64 = 0.01;`
