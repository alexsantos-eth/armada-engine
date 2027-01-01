# Assets

This client domain handles the Macroquad atlas, the sprite sheets and the draw commands that consume the contracts of `iso::assets`. It turns content data of the core into resources and coordinates the graphics backend understands.

It must keep the split between the domain's manifests and the client's loaded resources. UV conversions, texture measures and the atlas cache are gathered here so that they are not repeated in the terrain or entity views.

It does not redefine what assets mean or change their manifests. Content changes are made in `iso::assets`.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.


### `sprites.rs`

#### Functions and methods

- [`max_texture_size`](sprites.rs) — The largest side, in pixels, of a texture the GPU in use accepts.
  - Signature: `pub fn max_texture_size() -> u32 {`

- [`empty_texture`](sprites.rs) — An empty texture `width` by `height` pixels, filtered like every sprite texture, to upload pages into.
  - Signature: `pub fn empty_texture(width: u32, height: u32) -> Texture2D {`

- [`frame`](sprites.rs) — The frame of pose `pose` in `facing`'s row, with both wrapped into the grid: an animation.
  - Signature: `pub fn frame(&self, facing: usize, pose: usize) -> SpriteFrame {`

- [`rows`](sprites.rs) — How many facings it is drawn in.
  - Signature: `pub fn rows(&self) -> usize {`
- [`columns`](sprites.rs) — How many poses a row holds.
  - Signature: `pub fn columns(&self) -> usize {`

- [`poses`](sprites.rs) — The names the artwork gives its columns, where it names them (a jump's phases); empty for a numbered cycle.
  - Signature: `pub fn poses(&self) -> &[String] {`

- [`new`](sprites.rs) — Builds the lookup over the textures the manifest names: the atlas pages, and then the sheet textures.
  - Signature: `pub fn new( pages: Vec<Texture2D>, origins: Vec<(u32, u32)>, extra: Vec<(String, Texture2D)>, manifest: &AssetManifest, ) -> Self {`

- [`add_sheets`](sprites.rs) — Brings sheet textures that were left out of [`Self::new`], each under the path the manifest gave it.
  - Signature: `pub fn add_sheets(&mut self, extra: Vec<(String, Texture2D)>, manifest: &AssetManifest) {`

- [`has_white_patch`](sprites.rs) — Whether the atlas includes [`WHITE_PATCH`]. Without it shadows are drawn all the same.
  - Signature: `pub fn has_white_patch(&self) -> bool {`

- [`asset`](sprites.rs) — The packed sprite for `source`, or `None` when the atlas lacks it.
  - Signature: `pub fn asset(&self, source: &str) -> Option<SpriteAsset> {`

- [`sheet`](sprites.rs) — The sheet of poses at `source`, for the player's animations.
  - Signature: `pub fn sheet(&self, source: &str) -> Option<&SheetAsset> {`

- [`standing`](sprites.rs) — The frame for something standing on `ground` and the rectangle to draw it.
  - Signature: `pub fn standing( &self, source: &str, ground: ScreenPoint, tile_width: f64, ) -> Option<(SpriteFrame, SpriteLayout)> {`

- [`draw`](sprites.rs) — Draws one frame of `texture` into the rectangle `layout` describes, multiplied by `tint`.
  - Signature: `pub fn draw(&self, texture: usize, frame: SpriteFrame, layout: SpriteLayout, tint: Color) {`

- [`draw_band`](sprites.rs) — Draws the part of a frame that falls inside `band`, which is a piece of the same artwork.
  - Signature: `pub fn draw_band( &self, texture: usize, frame: SpriteFrame, band: &SpriteBand, shade: Option<&ShadeLattice>, veil: Veil, ) {`

- [`draw_veiled`](sprites.rs) — Draws a whole frame at `layout`, multiplied by `tint` and lightened by `veil`: the complete sprite the player stands behind. It is a mesh of four vertices because `draw_texture_ex` does not let `normal.w` be written.
  - Signature: `pub fn draw_veiled( &mut self, texture: usize, frame: SpriteFrame, layout: SpriteLayout, tint: Color, veil: Veil, ) {`

- [`measure_cover`](sprites.rs) — Measures where each sprite of the shared atlas is solid, from the RGBA pixels of the atlas itself; it is called once on start, before letting go of the image.
  - Signature: `pub fn measure_cover(&mut self, width: u32, height: u32, rgba: &[u8]) {`

- [`cover_mask`](sprites.rs) — Where the artwork of `source` is solid, if it was measured.
  - Signature: `pub fn cover_mask(&self, source: &str) -> Option<&CoverMask> {`

- [`see_through`](sprites.rs) — The same draw keeping `opacity` of itself: the sprite of an entity the player stands behind. Only `DrawKind::Sprite` and `DrawKind::Shaded` lighten; any other kind comes back untouched.
  - Signature: `pub fn see_through(mut self, opacity: f32) -> Self {`

- [`tinted_by`](sprites.rs) — The same draw multiplied by `tint`: a character's coat. Only `DrawKind::Sprite` and a whole `DrawKind::Shaded` take it; any other kind comes back untouched.
  - Signature: `pub fn tinted_by(mut self, tint: Color) -> Self {`
- [`tint_with`](sprites.rs) — Tints a sprite draw in place; any other draw is left as it is.
  - Signature: `pub fn tint_with(&mut self, tint: Color) {`

- [`draw_quad`](sprites.rs) — Draws a frame inside a quadrilateral (clockwise from its top left corner) as a single mesh, with or without shadows: this is how the player's body is drawn when it leans or rolls, taking the art with it.
  - Signature: `pub fn draw_quad( &mut self, texture: usize, frame: SpriteFrame, corners: &[(f64, f64); 4], shade: Option<&ShadeLattice>, ) {`
- [`leaning`](sprites.rs) — One band of a sprite that spans several cells, darkened by the shadows falling on it.
  - Signature: `pub fn leaning( key: DrawKey, texture: usize, frame: SpriteFrame, corners: [(f64, f64); 4], shade: Option<Rc<ShadeLattice>,> ) -> Self {`
- [`draw_shaded`](sprites.rs) — Draws a frame as a lattice of quads, with each corner darkened by the shadows falling on it.
  - Signature: `pub fn draw_shaded( &mut self, texture: usize, frame: SpriteFrame, layout: SpriteLayout, shade: &ShadeLattice, veil: Veil, ) {`

- [`draw_face_shadow`](sprites.rs) — Draws a shadow over the flat quad `corners`: a lattice of black.
  - Signature: `pub fn draw_face_shadow(&mut self, corners: &[(f64, f64); 4], shade: &ShadeLattice, opacity: f32) {`

- [`draw_voxel`](sprites.rs) — Draws one particle: a clay blob (or little cloud) that fills the voxel `faces` outline, as one mesh.
  - Signature: `pub fn draw_voxel(&mut self, faces: &VoxelFaces, colours: &[Color; 3], lit: bool) {`

- [`draw_ground_shadow`](sprites.rs) — Draws the shadow baked on a column's top face: one quad, shaded by the shadow atlas.
  - Signature: `pub fn draw_ground_shadow( &mut self, corners: &[(f64, f64); 4], map_uv: &[(f32, f32); 4], opacity: f32, ) {`

- [`draw_reflection`](sprites.rs) — Draws a sprite's artwork as the water shows it: the polygon `points` on a water top.
  corner reading its `uv`. A real blur is left for the render target stage.
  - Signature: `pub fn draw_reflection( &mut self, texture: usize, frame: SpriteFrame, points: &[(f64, f64)], uv: &[(f64, f64)], colour: Color, ) {`

- [`draw_ground_ellipse`](sprites.rs) — Draws the already clipped pieces of the player's elliptical shadow with the same working mesh the rest of the queue reuses.

- [`on_screen_in`](sprites.rs) — Whether `layout` would land anywhere within `screen`.
  - Signature: `pub fn on_screen_in(layout: SpriteLayout, screen: (f32, f32)) -> bool {`

- [`on_screen`](sprites.rs) — Whether `layout` would land anywhere on screen.
  - Signature: `pub fn on_screen(layout: SpriteLayout) -> bool {`

- [`faded`](sprites.rs) — The lattice that draws `grid` faded by `fade`: a corner shaded `v` keeps `1 − v · fade` of its colour.
  - Signature: `pub fn faded(grid: &ShadeGrid, fade: f32) -> Self {`

- [`from_coverage`](sprites.rs) — A lattice straight from coverage values, row by row, for a surface that has no artwork of its own.
  - Signature: `pub fn from_coverage(columns: u32, rows: u32, coverage: Vec<f32>) -> Self {`

- [`whole`](sprites.rs) — A sprite drawn whole, which is everything standing on a single cell.
  - Signature: `pub fn whole(key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout) -> Self {`

- [`tinted`](sprites.rs) — A sprite drawn whole and multiplied by `tint`: a block of ground in a colour zone.
  - Signature: `pub fn tinted( key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout, tint: Color, ) -> Self {`

- [`band`](sprites.rs) — One band of a sprite whose footprint covers several cells.
  - Signature: `pub fn band( key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout, band: Option<SpriteBand>, ) -> Self {`

- [`shaded`](sprites.rs) — A sprite darkened by the shadows falling on it.
  - Signature: `pub fn shaded( key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout, shade: Rc<ShadeLattice>, ) -> Self {`

- [`shaded_band`](sprites.rs) — One band of a sprite that spans several tiles, darkened by the shadows falling on it.
  - Signature: `pub fn shaded_band( key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout, shade: Rc<ShadeLattice>, band: SpriteBand, ) -> Self {`

- [`ground_shadow`](sprites.rs) — The shadow baked on a column's top face, read from the shadow atlas.
  - Signature: `pub fn ground_shadow( key: DrawKey, corners: [(f64, f64); 4], map_uv: [(f32, f32); 4], opacity: f32, ) -> Self {`

- [`reflection`](sprites.rs) — One water cell's share of what the water mirrors.
  - Signature: `pub fn reflection( key: DrawKey, texture: usize, frame: SpriteFrame, points: Vec<(f64, f64)>, uv: Vec<(f64, f64)>, colour: Color, ) -> Self {`

- [`voxel`](sprites.rs) — One voxel of a puff of the player's dust.
  - Signature: `pub fn voxel(key: DrawKey, faces: VoxelFaces, colours: [Color; 3]) -> Self {`

- [`face_shadow`](sprites.rs) — A shadow on one exposed vertical face of the ground.
  - Signature: `pub fn face_shadow( key: DrawKey, corners: [(f64, f64); 4], shade: Rc<ShadeLattice>, opacity: f32, ) -> Self {`

- [`ground_ellipse`](sprites.rs) — A soft patch on the ground, with a gradient from core to edge and a screen skew `shear`, clipped to the top faces of the tiles it can rest on (`clip`); an empty `clip` list paints it whole.
  - Signature: `pub fn ground_ellipse( key: DrawKey, centre: ScreenPoint, width: f64, height: f64, alpha: f32, shear: [[f64; 2]; 2], clip: Vec<[(f64, f64); 4]>, ) -> Self {`

- [`draw_depth`](sprites.rs) — Redraws the already sorted list as depths for the depth of field, with the depth material bound by the caller: only what is solid and standing, never shadows, reflections or sprites seen through (X-Ray).
  - Signature: `pub fn draw_depth(atlas: &mut SpriteAtlas, draws: &[SpriteDraw], frame: &DepthFrame) {`

- [`SpriteDraw::on_surface`](sprites.rs) — This draw read as a block of terrain whose column tops out at `top`; see [`Focus`].
  - Signature: `pub fn on_surface(mut self, top: f64) -> Self {`

- [`Focus`](sprites.rs) — How the depth-of-field pass places a draw in depth: `Standing` (the whole sprite at the depth of its tile), `Surface { top }` (top face read pixel by pixel) or `Player` (visible pixels with zero blur radius).
  - Declaration: `pub enum Focus { Standing, Player, Surface { top: f64 } }`

- [`draw_sorted`](sprites.rs) — Sorts the queued sprites far to near and draws them, with `material` bound throughout.
  - Signature: `pub fn draw_sorted( atlas: &mut SpriteAtlas, material: Option<&crate::rendering::scene_material::SceneMaterial>, draws: &mut [SpriteDraw], ) {`

`SpriteAtlas` keeps a working `Mesh`. The drawing functions empty it and fill it again;
Macroquad's `draw_mesh` copies its vertices to the batch, so reusing it does not change the
result and avoids allocating the geometry vectors on each draw.

- [`scene_key`](sprites.rs) — Depth key of something standing on the cell whose centre is `(x, y)`, at `elevation`.
  - Signature: `pub fn scene_key(x: f64, y: f64, elevation: f64, layer: i32, tile_height: f64) -> DrawKey {`

- [`ground_key`](sprites.rs) — Depth key of a cell's surface: the terrain itself, and what is painted onto it — a baked shadow.
  - Signature: `pub fn ground_key(x: f64, y: f64, elevation: f64, layer: i32, tile_height: f64) -> DrawKey {`
- [`SpriteAtlas::cover_of_frame`](sprites.rs) — Where the artwork drawn from `frame` is solid, if it was measured.
  - Signature: `pub fn cover_of_frame(&self, frame: SpriteFrame) -> Option<&CoverMask> {`
- [`SpriteAtlas::draw_terrain`](sprites.rs) — Draws one frame of the shared atlas as a block of terrain: the same quad as [`Self::draw`].
  - Signature: `pub fn draw_terrain(&mut self, frame: SpriteFrame, layout: SpriteLayout, tint: Color) {`
- [`SpriteAtlas::set_glow_material`](sprites.rs) — Gives the atlas the material light is drawn with to hide behind the scene.
  - Signature: `pub fn set_glow_material(&mut self, material: Option<GlowMaterial>) {`
- [`SpriteAtlas::has_glow_material`](sprites.rs) — Whether there is a glow material to draw light with.
  - Signature: `pub fn has_glow_material(&self) -> bool {`
- [`SpriteAtlas::aim_glow`](sprites.rs) — Aims the glow material at this frame's `depth_map`.
  - Signature: `pub fn aim_glow(&mut self, depth_map: &Texture2D, frame: &DepthFrame) -> bool {`
- [`SpriteAtlas::release_glow`](sprites.rs) — Goes back to drawing light plain, over everything.
  - Signature: `pub fn release_glow(&mut self) {`
- [`SpriteAtlas::draw_glow`](sprites.rs) — Draws light of `colour` over `quads`, each a flat quad whose corners carry their own alpha.
  - Signature: `pub fn draw_glow(&mut self, quads: &[GlowQuad], colour: Color) {`
  - Before drawing, [`glow_reaches`](sprites.rs) drops the light that falls entirely off screen and [`weld_glow`](sprites.rs) welds the quads: each shared corner goes only once (it searches between the first one and the last `WELD_REACH`) and the empty triangles of the fans are not sent. The image is the same with a quarter of the vertices.
- [`SpriteAtlas::draw_water`](sprites.rs) — Draws the top of a cell of water: the quad `corners`, each corner carrying its world position.
  - Signature: `pub fn draw_water( &mut self, corners: &[(f64, f64); 4], world: &[(f32, f32); 4], shore: &[f32; 4], ) {`
- [`SpriteAtlas::draw_foam`](sprites.rs) — Draws the foam of the shore over a cell of water: what `draw_water` paints, but only the foam.
  - Signature: `pub fn draw_foam( &mut self, corners: &[(f64, f64); 4], world: &[(f32, f32); 4], shore: &[f32; 4], ) {`
- [`SpriteAtlas::draw_wall_foam`](sprites.rs) — Draws the foam of a wave climbing the face of the bank.
  - Signature: `pub fn draw_wall_foam(&mut self, corners: &[(f64, f64); 4], along: &[(f32, f32); 4]) {`
- [`SpriteAtlas::draw_silhouette`](sprites.rs) — Draws a sprite's artwork as a shadow on the ground: the polygon `points`.
  - Signature: `pub fn draw_silhouette( &mut self, texture: usize, frame: SpriteFrame, points: &[(f64, f64)], uv: &[(f64, f64)], alphas: &[f32], ) {`
- [`SpriteDraw::fade_reflection`](sprites.rs) — A reflection drawn at `share` of its opacity; any other draw is left as it is.
  - Signature: `pub fn fade_reflection(&mut self, share: f32) {`
- [`SpriteDraw::water`](sprites.rs) — The top of a cell of water, painted by the scene shader over `corners`.
  - Signature: `pub fn water( key: DrawKey, corners: [(f64, f64); 4], world: [(f32, f32); 4], shore: [f32; 4], ) -> Self {`
- [`SpriteDraw::foam`](sprites.rs) — The foam along the shore of a cell of water, painted over its reflections.
  - Signature: `pub fn foam( key: DrawKey, corners: [(f64, f64); 4], world: [(f32, f32); 4], shore: [f32; 4], ) -> Self {`
- [`SpriteDraw::wall_foam`](sprites.rs) — The foam of a wave on the vertical face of the bank, over its reflections.
  - Signature: `pub fn wall_foam(key: DrawKey, corners: [(f64, f64); 4], along: [(f32, f32); 4]) -> Self {`
- [`SpriteDraw::hidden_by_scene`](sprites.rs) — This draw, if it is a glow, hidden where the scene draws something in front of it.
  - Signature: `pub fn hidden_by_scene(mut self, own: Option<SpriteFrame>) -> Self {`
- [`SpriteDraw::lit`](sprites.rs) — This draw, if it is a voxel, shaded by the scene's light instead of drawn as is: for a thing that is lit.
  - Signature: `pub fn lit(mut self, strength: f32) -> Self {`
- [`SpriteDraw::cloud`](sprites.rs) — This draw, if it is a voxel, drawn as a little cloud instead of a round blob: for smoke, steam, dust.
  - Signature: `pub fn cloud(mut self) -> Self {`
- [`SpriteDraw::cloud_seeded`](sprites.rs) — The same cloud, of the shape `seed` grows, so a stream of smoke has no two puffs alike.
  - Signature: `pub fn cloud_seeded(mut self, seed: u32) -> Self {`
- [`SpriteDraw::silhouette`](sprites.rs) — One cell's share of a body's cast shadow, drawn from the body's own artwork.
  - Signature: `pub fn silhouette( key: DrawKey, texture: usize, frame: SpriteFrame, (points, uv, alphas): SilhouetteCorners, ) -> Self {`

#### Constants

- [`ATLAS_TEXTURE`](sprites.rs) — The shared atlas, which is the texture of everything that is not a sheet of player poses.
  - Declaration: `pub const ATLAS_TEXTURE: usize = 0;`

- [`WHITE_PATCH`](sprites.rs) — The asset that is nothing but opaque white, for drawing flat colour out of the shared atlas.
  - Declaration: `pub const WHITE_PATCH: &str = "/assets/shadow/white.png";`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `sprites.rs`

#### Internal functions

- [`texture`](sprites.rs) — The texture a draw names, or the shared atlas if it names one that is not loaded.
  - Signature: `fn texture(&self, index: usize) -> &Texture2D {`

- [`draw_polygon`](sprites.rs) — Draws `frame`'s artwork over the convex polygon `points`, each corner reading it at the matching `uv`.
  - Signature: `fn draw_polygon( &self, texture: usize, frame: SpriteFrame, points: &[(f64, f64)], uv: &[(f64, f64)], colour: Color, ) {`

- [`source`](sprites.rs) — The frame's pixels in the atlas, pulled in by half a texel on every side.
  - Signature: `fn source(&self, frame: SpriteFrame) -> Rect {`

- [`faded`](sprites.rs) — The baked lattice with the bake's `fade` (smooth for the fade-in after a bake; `0.0` lifts the whole lattice to fully lit and `1.0` keeps the grid's shadows). Built in a single pass, without a copy to scale.
  - Signature: `pub fn faded(grid: &ShadeGrid, fade: f32) -> Self {`

- [`light_in`](sprites.rs) — The light `along` across the lattice and `down` it, both in `[0, 1]`, read between the corners around.
  - Signature: `fn light_in(&self, along: f32, down: f32) -> f32 {`

- [`light_at`](sprites.rs) — The atlas's light intensity at `column`,`row` (0..1) for the bake.
  - Signature: `fn light_at(&self, column: u32, row: u32) -> f32 {`

- [`draw_queue`](sprites.rs) — Draws `draws`, already sorted, with the atlas and the material.
  - Signature: `fn draw_queue(atlas: &SpriteAtlas, draws: &mut [SpriteDraw]) {`

#### Internal constants

- [`INSET`](sprites.rs) — Half-texel overhang for sampling the atlas.
  - Declaration: `const INSET: f32 = 0.5;`

## Light over the scene (`DrawKind::Glow`)

- [`SpriteDraw::glow`](sprites.rs) — Light of a colour over flat quads (`GlowQuad`: four corners and the alpha of each), for the emissive pass. `.hidden_by_scene(own)` marks it so that what the scene draws in front covers it (except the `own` sprite, that of the building it comes from).
  - Signature: `pub fn glow(key: DrawKey, quads: Vec<GlowQuad>, colour: Color) -> Self {`
- [`hide_behind_scene`](sprites.rs) — Takes the light off the corners of each marked glow covered by an entity (entity layer) sorted after it: it uses the atlas's cover mask (`SpriteAtlas::cover_of_frame`) and the sprite's band.
  - Signature: `pub fn hide_behind_scene(atlas: &SpriteAtlas, scene: &[SpriteDraw], glows: &mut [SpriteDraw]) {`
