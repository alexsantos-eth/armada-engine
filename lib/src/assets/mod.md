# Assets

The atlas, the sprite sheets and the queue every frame is drawn from are the engine's (`iso_engine::sprites`, whose guide
explains how they work). This module is their door into the client: [`sprites.rs`](sprites.rs) re-exports them together
with the draw keys and `Focus`, and adds what only the game needs.

It does not redefine what assets mean or change their manifests. Content changes are made in `iso::assets`.

## Public API

### `sprites.rs`

- [`max_texture_size`](sprites.rs) — The largest side, in pixels, of a texture the GPU in use accepts.
  - Signature: `pub fn max_texture_size() -> u32 {`
- [`empty_texture`](sprites.rs) — An empty texture `width` by `height` pixels, filtered like every sprite texture, to upload pages into.
  - Signature: `pub fn empty_texture(width: u32, height: u32) -> Texture2D {`
- [`WHITE_PATCH`](sprites.rs) — The asset that is nothing but opaque white, for drawing flat colour out of the shared atlas.
  - Declaration: `pub const WHITE_PATCH: &str = SpriteConfig::DEFAULT.white_patch;`

The first two talk to OpenGL directly, which the engine does not allow itself.

## How Armada uses them

- **Defaults.** The game uses `SpriteConfig::DEFAULT`, which was born here. Its `standing_layer` is the game's
  `ENTITY_LAYER`, and a test watches that they stay the same.
- **Particles.** Dust, leaves, smoke and flies are `SpriteDraw::voxel`: lumps of clay, and little clouds for smoke, steam and
  dust. `cloud_seeded` keeps two puffs of a stream from looking alike.
- **Light.** Flames, sparks and windows are `SpriteDraw::glow`, queued apart from the scene. They go over it with the depth map
  through `aim_glow`; without it, the loop calls `hide_behind_scene`. `hidden_by_scene(own)` leaves out the sprite the light
  comes from, such as the building of a window.
- **Reflections.** They are queued in the order they must be composed, since the queue keeps the order of what ties.
- **Water.** Only the scene material paints it. Without it, the terrain's own block is what is seen.
- **Seeing through.** `measure_cover` reads the pixels of the atlas once, at start, before the image is dropped.
