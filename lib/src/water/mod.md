# Water

This client domain builds the views of water reflections from the geometry computed by `iso::water`. It handles the layers, resources and visual transforms needed to show water surfaces.

Water is never a mirror: each piece is queued as a smear of copies (`iso::water::blur_taps`) with the draw key of its tile, its own at full opacity and the ones below fainter and fainter over it; the radius comes from the depth that piece hangs at (`piece_depth`, `blur_radius`), so a piece right at the water line spends one or two copies and the sunken end up to `BLUR_TAPS`. The queuing order matters: `draw_sorted` sorts in a stable way, so the copies are composed in the order they are added.

The surface of the water is painted by the scene shader (`scene_material::WATER`): each water tile is a quadrilateral of its own (`DrawKind::Water`; neighbours share identical corners and no seam is left, and the block's sprite is only drawn when its sides show over a lower neighbour) whose corners carry their position in the world and their distance to the shore (`iso::water::ShoreField`, computed per frame in `WaterField`, with the land and what stands in the water as the shore). With that the shader draws the turquoise → deep blue gradient, the animated Voronoi-like caustic net, and the foam with bubbles against the shore and around what is in the water. Whoever swims stirs the water: `wake::Wake` keeps their point and the wake they leave (up to `WAKE_POINTS`), the shader receives them in the `Wake` uniform, bends the Voronoi net into rings around each one and gathers foam there that shrinks as the wake fades; and the water tiles at their level or lower are drawn before the swimmer (`keep_swimmer_over_water`) so that their sunken body is not cut, and their drawing is split in two (`submerged_halves`): the upper part as it is and the lower one very dark, as if covered by the water, with the cut line rippling in thin strips (`wavy_bands`); on sinking completely (`iso::player::swim::submersion`) the line goes up the body until it covers it whole, with the tone `SUNK_TINT`. Reflections are stirred sideways by the swell (`WOBBLE` in the vertex's `normal.y`) and, where the player swims, by the same rings of the wake: the shader reads each pixel of the reflection as a point of the water (`Plane` uniform, `set_water_plane`) and shifts the texture with `wake_push`. The world has a single water level (`iso::terrain::WATER_LEVEL`).

It must consume the domain's geometry without computing its clipping rules again. Backend details, such as render targets or materials, are enclosed so that they do not affect the core.

It does not determine where there is water or what can be reflected. Those decisions come from the world and from the `iso::water` domain.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `reflection_view.rs`

#### Types

- [`WaterCell`](reflection_view.rs) — The water of one cell, to something being mirrored in it.
  - Signature: `pub struct WaterCell { pub level: f64, pub elevation: f64, }`
- [`Reflected`](reflection_view.rs) — What the water is showing. `Standing` flips a standing sprite; `AsDrawn` places it as it is drawn (the terrain's reflection sprite, made to hang from the water line).
  - Signature: `pub enum Reflected { Standing, AsDrawn, }`

- [`WaterCell::shore`](reflection_view.rs) — Distance to the shore, in tiles, of each corner of the water tile, from the one nearest the camera and clockwise.

- [`ReflectionSprite`](reflection_view.rs) — The sprite being reflected and the terrain it stands on: the atlas slot the drawing comes from, the artwork's place on screen and where its feet are, in blocks over the ground — `lift` included for a jump, whose arc the water shows too.
  - Signature: `pub struct ReflectionSprite { pub texture: usize, pub frame: SpriteFrame, pub layout: SpriteLayout, pub feet: ScreenPoint, pub elevation: f64, pub lift: f64, }`

#### Functions and methods

- [`collect_reflection`](reflection_view.rs) — Queues what the water shows of `sprite`, cut to the water tiles it covers.
  - Signature: `pub fn collect_reflection( sprite: ReflectionSprite, reflected: Reflected, projection: ProjectionConfig, water_at: impl Fn(i32, i32) -> Option<WaterCell>, out: &mut Vec<SpriteDraw>, ) {`
- [`reflection_may_show`](reflection_view.rs) — Queues what the water shows of `sprite`.
  - Signature: `pub fn reflection_may_show( layout: SpriteLayout, feet_y: f64, box_height: f64, screen: (f32, f32), ) -> bool {`

#### Constants

- [`REFLECTION_ALPHA`](reflection_view.rs) — How opaque what the water mirrors is drawn.
  - Declaration: `pub const REFLECTION_ALPHA: f32 = 1.0;`

- [`REFLECTION_TINT`](reflection_view.rs) — What the water multiplies the artwork by: a subtle blue cast, `#9ac6ff`, at [`REFLECTION_ALPHA`].
  - Declaration: `pub const REFLECTION_TINT: Color = Color::new( 0xc4 as f32 / 255.0, 0xdb as f32 / 255.0, 0xe4 as f32 / 255.0, REFLECTION_ALPHA, );`

- [`REFLECTION_LAYER`](reflection_view.rs) — Reflections draw in the layer of the shadows baked on the ground: over the water's own block.
  - Declaration: `pub const REFLECTION_LAYER: i32 = crate::lighting::shadow_view::GROUND_SHADOW_LAYER;`

- [`MAX_REFLECTION_DROP`](reflection_view.rs) — How far from its drawing the water still shows of something, in blocks: the search window opens.
  - Declaration: `pub const MAX_REFLECTION_DROP: f64 = 4.0;`

## Implementation details

### `reflection_view.rs`

#### Internal functions

- [`smeared_tint`](reflection_view.rs) — What the water lays over one copy of a smeared reflection: its own tint.
  - Signature: `fn smeared_tint(alpha: f64) -> Color {`

### `wake.rs`

#### Functions and methods

- [`Wake::advance`](wake.rs) — Moves the wake on by `frame_ms`; `swimmer` is where the player swims (world cells), if it does.
  - Signature: `pub fn advance(&mut self, frame_ms: f32, swimmer: Option<(f32, f32)>) {`
- [`Wake::points`](wake.rs) — The points for the shader, `(x, y, strength, age)` each, the age going from `0`.
  - Signature: `pub fn points(&self) -> [[f32; 4]; WAKE_POINTS] {`

#### Constants

- [`WAKE_POINTS`](wake.rs) — Wake points the water shader takes: the swimmer itself and the trail behind it.
  - Declaration: `pub const WAKE_POINTS: usize = 6;`
