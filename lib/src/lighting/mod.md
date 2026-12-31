# Lighting

This client domain implements in Macroquad the cloud shadows, silhouettes, atlases and views derived from `iso::lighting`. It turns the pure lighting computations into resources, masks and presentation operations.

It must adapt the domain without introducing alternative rules of light or phase. Handling textures, auxiliary cameras and visual materials stays enclosed in this infrastructure boundary.

It is not the source of truth for geometry, exposure or shadow order; those decisions belong to the `iso` crate.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `light_shafts.rs`

Shafts of sunlight over the villages, three per village at most and each at the centre of one of its blocks, with a pool of light where they land. They are about two blocks wide, show faintly at dawn and by day; they lean to the side opposite the shadows and breathe slowly. The gradients come from textures generated on start, without assets.

- [`village_shafts`](light_shafts.rs) — The shafts of one village: up to [`MAX_PER_VILLAGE`] of its blocks, picked by a hash of where they stand.
  - Signature: `pub fn village_shafts(village: &Settlement) -> Vec<Shaft> {`
- [`shafts_around`](light_shafts.rs) — The shafts of the villages within reach of the cell `(x, y)`.
  - Signature: `pub fn shafts_around(field: &WorldSettlements, x: i32, y: i32) -> Vec<Shaft> {`
- [`strength_for`](light_shafts.rs) — How strong the shafts want to be in a phase: faint at dawn and by day, none otherwise.
  - Signature: `pub fn strength_for(phase: BakePhase) -> f32 {`

#### Functions and methods

- [`approach`](light_shafts.rs) — `strength` moved towards `target` by `elapsed_ms` of real time.
  - Signature: `pub fn approach(strength: f32, target: f32, elapsed_ms: f64) -> f32 {`
- [`lean_for`](light_shafts.rs) — How far, in lengths, the tip of a shaft sits to the side of its foot under `sun`.
  - Signature: `pub fn lean_for(sun: Vec3) -> f32 {`
- [`breath`](light_shafts.rs) — The slow breathing of a shaft's light at `seconds`: between 0.7 and 1.0.
  - Signature: `pub fn breath(shaft: &Shaft, seconds: f64) -> f32 {`
- [`LightShafts::new`](light_shafts.rs) — The shafts, hidden, with their textures built.
  - Signature: `pub fn new() -> Self {`
- [`LightShafts::nearby`](light_shafts.rs) — The shafts of the villages around the cell `(x, y)`, from `field`.
  - Signature: `pub fn nearby(&mut self, field: &WorldSettlements, (x, y): (i32, i32)) -> &[Shaft] {`
- [`LightShafts::visible`](light_shafts.rs) — Whether anything shows.
  - Signature: `pub fn visible(&self) -> bool {`
- [`LightShafts::draw`](light_shafts.rs) — Draws `shafts` under `sun` at `seconds`.
  - Signature: `pub fn draw( &self, shafts: &[PlacedShaft], sun: Vec3, seconds: f64, tile: (f32, f32), foot: impl Fn(&PlacedShaft) -> Vec2, (width, height, margin): (f32, f32, f32), ) {`

#### Constants

- [`MAX_PER_VILLAGE`](light_shafts.rs) — The most shafts one village gets.
  - Declaration: `pub const MAX_PER_VILLAGE: usize = 3;`
- [`FADE_PER_SECOND`](light_shafts.rs) — How fast the shafts fade in or out when the phase changes, in strength per second.
  - Declaration: `pub const FADE_PER_SECOND: f32 = 0.8;`

### `cloud_shadows.rs`

#### Functions and methods

- [`new`](cloud_shadows.rs) — The pattern at rest, drawn from `texture`.
  - Signature: `pub fn new(texture: Texture2D) -> Self {`

- [`advance`](cloud_shadows.rs) — Moves the clouds on by `elapsed_ms` of real time.
  - Signature: `pub fn advance(&mut self, elapsed_ms: f64) {`

- [`draw`](cloud_shadows.rs) — Draws the pattern over the view, as many copies as it takes to cover it.
  - Signature: `pub fn draw(&self, origin: (f64, f64), tile: (f64, f64), screen: (f64, f64)) {`

- [`cloud_copies`](cloud_shadows.rs) — Where each copy of the pattern goes to cover a `screen`-sized view.
  - Signature: `pub fn cloud_copies(anchor: (f64, f64), period: (f64, f64), screen: (f64, f64)) -> Vec<(f64, f64)> {`

#### Constants

- [`CLOUD_SHADOW_SOURCE`](cloud_shadows.rs) — The path the pattern is loaded from, relative to the client root.
  - Declaration: `pub const CLOUD_SHADOW_SOURCE: &str = "content/images/cloud-shadow.png";`

- [`CLOUD_PERIOD_TILES`](cloud_shadows.rs) — How many tiles the pattern repeats over, along both screen axes.
  - Declaration: `pub const CLOUD_PERIOD_TILES: f64 = 12.0;`

- [`CLOUD_SHADOW_ALPHA`](cloud_shadows.rs) — Opacity of the whole pattern: one flat shade, so overlapping clouds never add up.
  - Declaration: `pub const CLOUD_SHADOW_ALPHA: f32 = 0.18;`

- [`CLOUD_DRIFT`](cloud_shadows.rs) — How fast the clouds drift, as a fraction of a tile per real second: `x` across the screen, `y` down it.
  - Declaration: `pub const CLOUD_DRIFT: (f64, f64) = (2.0 / 40.0, 0.5 / 20.0);`

### `shadow_view.rs`

#### Functions and methods

- [`new`](shadow_view.rs) — An empty scene for `phase`, sampling `masks`.
  - Signature: `pub fn new( phase: BakePhase, masks: SilhouetteMasks, atlas: ShadowAtlas, tile_width: f64, box_height: f64, ) -> Self {`

- [`phase`](shadow_view.rs) — The phase used by the current bake.
  - Signature: `pub fn phase(&self) -> BakePhase {`

- [`chunk_fade`](shadow_view.rs) — How far a chunk has faded in: `0.0` right after the bake of a phase change ends, `1.0` after `PHASE_TRANSITION_SECONDS` (`game::config`). Bakes that land outside a phase change report `1.0` from the start.
  - Signature: `pub fn chunk_fade(&self, coord: ChunkCoord) -> f32 {`

- [`set_phase`](shadow_view.rs) — Changes phase and invalidates the derived maps to bake the visible chunks again. It opens the fade window: fresh bakes fade in until `update` finds nothing pending; going back to the same phase does not open it.
  - Signature: `pub fn set_phase(&mut self, phase: BakePhase) {`

- [`settled`](shadow_view.rs) — Whether the bake has nothing left to do for the given chunks: no work in progress, nothing pending and all of them fully faded in. It is what the `settle` step of a scripted run waits for before a screenshot.
  - Signature: `pub fn settled(&self, manager: &ChunkManager, shown: &[ChunkCoord]) -> bool {`
- [`erase`](shadow_view.rs) — Takes out of the bake the shadow of something that has just left the world: it reads the casters of the touched chunks again and queues one patch per chunk (`iso::lighting::patch_of`) for the columns of `stale`; `update` bakes them before any chunk, within the budget, and copies them over the chunk's slot in the atlas. It neither bakes whole chunks again nor leaves a frame without shadows. The shadows neighbouring entities and faces received are not computed again until the chunk's next bake.
  - Signature: `pub fn erase(&mut self, manager: &ChunkManager, stale: iso::grid::WorldRect) {`
- [`forget`](shadow_view.rs) — Drops a chunk's bake so that the next pass bakes it again: what an edit of its terrain or its entities asks for, because its light no longer matches the ground.
  - Signature: `pub fn forget(&mut self, coord: ChunkCoord) {`

- [`update`](shadow_view.rs) — Spends up to [`BAKE_BUDGET_MS`] bringing the bake up to date for `shown`, forgets what the stream no longer has and advances the fade of the chunks baked for a phase change with `dt_seconds` of real time. Bakes that land outside a phase change appear whole. It closes the fade window when no work is left.
  - Signature: `pub fn update(&mut self, manager: &ChunkManager, shown: &[ChunkCoord], dt_seconds: f32) {`

- [`collect_faces`](shadow_view.rs) — Queues the shadow on every exposed vertical face of `coord`'s ground.
  - Signature: `pub fn collect_faces( &self, coord: ChunkCoord, projection: ProjectionConfig, out: &mut Vec<SpriteDraw>, ) {`

- [`shade_of`](shadow_view.rs) — The shadows falling on the entity standing at `cell`, if any were baked.
  - Signature: `pub fn shade_of(&self, coord: ChunkCoord, cell: (i32, i32)) -> Option<&ShadeGrid> {`

- [`shade_moving`](shadow_view.rs) — The shadows falling on something standing where the player is, sampled now.
  - Signature: `pub fn shade_moving( &self, manager: &ChunkManager, receiver: &ShadowReceiver, ) -> Option<ShadeGrid> {`

- [`collect_ground`](shadow_view.rs) — Queues the ground shadow of every shaded column of `chunk`, to be sorted and drawn with everything else.
  - Signature: `pub fn collect_ground( &self, coord: ChunkCoord, columns: &[TerrainColumn], projection: ProjectionConfig, out: &mut Vec<SpriteDraw>, ) {`

- [`extent_of_ink`](shadow_view.rs) — Where a measured drawing is drawn around the terrain point it rests on, in screen pixels.
  - Signature: `pub fn extent_of_ink(ink: InkBox, tile_width: f64) -> SpriteExtent {`

- [`receiver_of`](shadow_view.rs) — The receiver a sprite drawn into `layout` standing on `foot` at `elevation` makes.
  - Signature: `pub fn receiver_of( layout: SpriteLayout, feet: ScreenPoint, foot: (f64, f64), elevation: f64, ) -> ShadowReceiver {`

- [`lattice_of`](shadow_view.rs) — A lattice ready to draw a sprite with, its darkness scaled by `fade`, shared through `Rc`, or `None` when nothing shades it in the end (or when `fade` is zero).
  - Signature: `pub fn lattice_of(grid: &ShadeGrid, fade: f32) -> Option<Rc<ShadeLattice>> {`
- [`ShadowVolumes::read`](shadow_view.rs) — Reads the volumes out of `bytes`; a file it cannot read leaves every entity on its cut-out.
  - Signature: `pub fn read(bytes: &[u8]) -> Self {`
- [`ShadowVolumes::index_of`](shadow_view.rs) — The index of the given entity's volume, when it has one.
  - Signature: `pub fn index_of(&self, source: &str) -> Option<u32> {`
- [`ShadowVolumes::get`](shadow_view.rs) — The volume at the given index.
  - Signature: `pub fn get(&self, index: u32) -> Option<&ShadowVolume> {`
- [`ShadowScene::volume_of`](shadow_view.rs) — The volume an entity throws its shadow from, when its artwork has one.
  - Signature: `pub fn volume_of(&self, entity: &Entity) -> Option<u32> {`
- [`ShadowScene::plan_fire_shadows`](shadow_view.rs) — Plans the shadows `fires` throw on `casters` this frame and sends the new ones to the strip under the atlas.
  - Signature: `pub fn plan_fire_shadows( &mut self, casters: &[crate::lighting::fire_shadow::FireCaster], fires: &[crate::lighting::fire_shadow::FireSource], dt_seconds: f32, ) {`
- [`ShadowScene::collect_fire_shadows`](shadow_view.rs) — Queues this frame's fire shadows over the ground cells they cover, each at its own column's level.
  - Signature: `pub fn collect_fire_shadows( &self, ground_level: impl Fn(i32, i32) -> Option<f64>, projection: ProjectionConfig, out: &mut Vec<SpriteDraw>, ) {`
- [`ShadowScene::casts`](shadow_view.rs) — Whether this phase's light casts shadows at all: at night it does not, and nothing is baked.
  - Signature: `pub fn casts(&self) -> bool {`
- [`ShadowScene::stairs_shade`](shadow_view.rs) — The shadow on the stairs standing at `cell`.
  - Signature: `pub fn stairs_shade(&self, coord: ChunkCoord, cell: (i32, i32)) -> Option<Rc<ShadeLattice>> {`
- [`ShadowScene::shade_points`](shadow_view.rs) — How dark the baked shadows and the ground itself already make each of `points`.
  - Signature: `pub fn shade_points(&self, manager: &ChunkManager, points: &[ShadowPoint]) -> Vec<f32> {`

#### Constants

- [`BAKE_BUDGET_MS`](shadow_view.rs) — How long a frame may spend baking shadows.
  - Declaration: `pub const BAKE_BUDGET_MS: f64 = 2.0;`

- [`GROUND_SHADOW_LAYER`](shadow_view.rs) — Ground shadows draw over the terrain of their own column and under anything standing on it.
  - Declaration: `pub const GROUND_SHADOW_LAYER: i32 = 1;`

- [`FACE_FLOOR`](shadow_view.rs) — How far down a column's exposed side a shadow is worked out, in blocks.
  - Declaration: `pub const FACE_FLOOR: f64 = 10.0;`

- [`ENTITY_SHADE_COLUMNS`](shadow_view.rs) — Corners across an entity's artwork, and down it, for the shadows it receives.
  - Declaration: `pub const ENTITY_SHADE_COLUMNS: u32 = 6;`

- [`ENTITY_SHADE_ROWS`](shadow_view.rs) — How many rows the shading band applied to entities has.
  - Declaration: `pub const ENTITY_SHADE_ROWS: u32 = 10;`

### `shadow_view_atlas.rs`

#### Functions and methods

- [`new`](shadow_view_atlas.rs) — An empty atlas.
  - Signature: `pub fn new() -> Self {`

- [`slot_of`](shadow_view_atlas.rs) — The slot `coord` is in, without counting it as a use.
  - Signature: `pub fn slot_of(&self, coord: ChunkCoord) -> Option<usize> {`

- [`touch`](shadow_view_atlas.rs) — The slot `coord` is in, counting the ask as the most recent use of it.
  - Signature: `pub fn touch(&mut self, coord: ChunkCoord) -> Option<usize> {`

- [`claim`](shadow_view_atlas.rs) — Gives `coord` a slot: the one it already has, else a free one.
  - Signature: `pub fn claim(&mut self, coord: ChunkCoord) -> (usize, Option<ChunkCoord>) {`

- [`release`](shadow_view_atlas.rs) — Frees whatever slot `coord` holds, because the stream has dropped it.
  - Signature: `pub fn release(&mut self, coord: ChunkCoord) {`

- [`slot_origin`](shadow_view_atlas.rs) — Where a slot starts in the atlas, in texels.
  - Signature: `pub fn slot_origin(slot: usize) -> (u32, u32) {`

- [`square_in_slot`](shadow_view_atlas.rs) — The texel square of column `(x, y)` inside the slot its own chunk holds.
  - Signature: `pub fn square_in_slot(coord: ChunkCoord, x: i32, y: i32) -> Option<(u32, u32)> {`

- [`atlas_uv`](shadow_view_atlas.rs) — The texture coordinate of a point of a chunk's map, in `[0, 1]` across the whole atlas.
  - Signature: `pub fn atlas_uv(slot: usize, texel: (f64, f64)) -> (f32, f32) {`

- [`new`](shadow_view_atlas.rs) — An empty atlas.
  - Signature: `pub fn new() -> Self {`

- [`texture`](shadow_view_atlas.rs) — The texture, to hand the scene's material.
  - Signature: `pub fn texture(&self) -> &Texture2D {`

- [`put_rows`](shadow_view_atlas.rs) — Puts a band of rows of `map` in `coord`'s slot and returns the chunk evicted from that slot, if any; the map goes up in bands because a phone stalls on a single 1.5 MB upload.
  - Signature: `pub fn put_rows(&mut self, coord: ChunkCoord, map: &ShadowMap, from: u32, rows: u32) -> Option<ChunkCoord> {`
- [`put_part`](shadow_view_atlas.rs) — Copies a patch over part of `coord`'s map in its slot, and says whether the slot was there to take it.
  - Signature: `pub fn put_part(&mut self, coord: ChunkCoord, copy: &iso::lighting::PatchCopy) -> bool {`

- [`release`](shadow_view_atlas.rs) — Frees `coord`'s slot.
  - Signature: `pub fn release(&mut self, coord: ChunkCoord) {`

- [`touch`](shadow_view_atlas.rs) — Whether `coord`'s map is in the atlas, counting the ask as a use.
  - Signature: `pub fn touch(&mut self, coord: ChunkCoord) -> Option<usize> {`

- [`slot_of`](shadow_view_atlas.rs) — Which slot `coord`'s map is in, for the texture coordinates of its columns.
  - Signature: `pub fn slot_of(&self, coord: ChunkCoord) -> Option<usize> {`

- [`holds`](shadow_view_atlas.rs) — Whether `coord`'s map is in the atlas.
  - Signature: `pub fn holds(&self, coord: ChunkCoord) -> bool {`
- [`fire_uv`](shadow_view_atlas.rs) — The texture coordinate of a point of fire slot `slot`, in `[0, 1]` across the whole atlas.
  - Signature: `pub fn fire_uv(slot: usize, texel: (f64, f64)) -> (f32, f32) {`
- [`ShadowAtlas::put_fire`](shadow_view_atlas.rs) — Writes a `width` by `height` shadow into fire slot `slot`, at its corner; a shadow.
  - Signature: `pub fn put_fire(&mut self, slot: usize, width: u32, height: u32, alpha: &[u8]) -> bool {`

#### Constants

- [`SLOT_TEXELS`](shadow_view_atlas.rs) — A slot's side in texels: a chunk's columns plus the margin its map is baked with.
  - Declaration: `pub const SLOT_TEXELS: u32 = (CHUNK_SIZE + 2 * SHADOW_MAP_MARGIN) as u32 * SHADOW_MAP_PIXELS_PER_TILE;`

- [`SLOTS_ACROSS`](shadow_view_atlas.rs) — Slots across the atlas, and down it.
  - Declaration: `pub const SLOTS_ACROSS: u32 = 3;`

- [`SLOT_COUNT`](shadow_view_atlas.rs) — How many chunks the atlas holds at once.
  - Declaration: `pub const SLOT_COUNT: usize = (SLOTS_ACROSS * SLOTS_ACROSS) as usize;`

- [`ATLAS_TEXELS`](shadow_view_atlas.rs) — The width of the atlas, and the height of the chunk slots, in texels.
  - Declaration: `pub const ATLAS_TEXELS: u32 = SLOT_TEXELS * SLOTS_ACROSS;`
- [`FIRE_SLOT_TEXELS`](shadow_view_atlas.rs) — The side of a fire slot, in texels: the strip under the chunk slots holds the shadows.
  - Declaration: `pub const FIRE_SLOT_TEXELS: u32 = 256;`
- [`FIRE_SLOT_COUNT`](shadow_view_atlas.rs) — How many fire shadows the strip holds at once.
  - Declaration: `pub const FIRE_SLOT_COUNT: usize = (ATLAS_TEXELS / FIRE_SLOT_TEXELS) as usize;`
- [`ATLAS_HEIGHT`](shadow_view_atlas.rs) — The atlas's height in texels: the chunk slots and the strip of fire slots under them.
  - Declaration: `pub const ATLAS_HEIGHT: u32 = ATLAS_TEXELS + FIRE_SLOT_TEXELS;`

### `shadow_view_masks.rs`

#### Functions and methods


- [`from_image`](shadow_view_masks.rs) — Reduces `image` to coverage and indexes the manifest's own frames against it.
  - Signature: `pub fn from_image(image: &Image, manifest: &AssetManifest) -> Self {`

- [`ink_of`](shadow_view_masks.rs) — Where the artwork at `source` belongs around the ground it stands.
  - Signature: `pub fn ink_of(&self, source: &str) -> Option<InkBox> {`

- [`index_of`](shadow_view_masks.rs) — The silhouette of the asset at `source`, or `None` if the atlas has none.
  - Signature: `pub fn index_of(&self, source: &str) -> Option<u32> {`

- [`silhouette_of`](shadow_view_masks.rs) — The silhouette of `index` as a window on the one plane every mask lives in, or `None`
  - Signature: `pub fn silhouette_of(&self, index: u32) -> Option<Silhouette<'_>> {`

#### Constants

- [`MASK_SCALE`](shadow_view_masks.rs) — How many atlas texels go into one texel of a mask, on each axis.
  - Declaration: `pub const MASK_SCALE: u32 = 4;`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `shadow_view.rs`

#### Internal functions

- [`fade_of`](shadow_view.rs) — How far a chunk's fade-in has got by the seconds since its bake ended: smoothstep over `PHASE_TRANSITION_SECONDS` (`game::config`), exact at both ends.
  - Signature: `fn fade_of(elapsed: f32) -> f32 {`

- [`next_to_bake`](shadow_view.rs) — The chunk most worth baking next: one that has no shadows at all before one.
  - Signature: `fn next_to_bake(&self, manager: &ChunkManager, shown: &[ChunkCoord]) -> Option<ChunkCoord> {`

- [`advance`](shadow_view.rs) — Does one piece of the job in hand, and says whether that was the last of it.
  - Signature: `fn advance(&mut self, manager: &ChunkManager) -> bool {`

- [`start`](shadow_view.rs) — Opens a bake of `coord`, up to the point where there is a map to lay into.
  - Signature: `fn start(&mut self, manager: &ChunkManager, coord: ChunkCoord) {`

- [`ground_field`](shadow_view.rs) — Builds the `HeightField` of the area by sampling the manager's terrain.
  - Signature: `fn ground_field( manager: &ChunkManager, min_x: i32, min_y: i32, max_x: i32, max_y: i32, ) -> HeightField {`

- [`ground_cover`](shadow_view.rs) — Reads back which of `count` columns from `from` carry any coverage at all, appends the answers to `out`.
  - Signature: `fn ground_cover( &self, manager: &ChunkManager, coord: ChunkCoord, from: usize, count: usize, out: &mut Vec<bool>, ) -> usize {`

- [`casters_of`](shadow_view.rs) — The chunk's entities as casters, in the drawing's own measurements.
  - Signature: `fn casters_of(&self, manager: &ChunkManager, coord: ChunkCoord) -> Vec<ShadowCaster> {`

- [`casters_for`](shadow_view.rs) — An entity as casters: one per cell of its footprint, in the drawing's own measures (the anchor cell carries the volume when there is one); empty when the atlas has no measured drawing for it.
  - Signature: `fn casters_for(&self, entity: &Entity) -> Vec<ShadowCaster> {`

- [`extent_of`](shadow_view.rs) — Where an entity's artwork is drawn around the ground point it stands on.
  - Signature: `fn extent_of(&self, entity: &Entity) -> Option<SpriteExtent> {`

- [`shade_entities`](shadow_view.rs) — The lattices of the chunk's own entities, `window` of them, for the ones something shades.
  - Signature: `fn shade_entities( &self, manager: &ChunkManager, coord: ChunkCoord, casters: &[ShadowCaster], ground: &HeightField, window: Window, out: &mut HashMap<(i32, i32), ShadeGrid>, ) -> usize {`

- [`walls_of`](shadow_view.rs) — The chunk's exposed vertical faces, ready to be shaded one step at a time.
  - Signature: `fn walls_of(manager: &ChunkManager, coord: ChunkCoord) -> Vec<TerrainFace> {`

- [`shade_faces`](shadow_view.rs) — The shadow on `window` of the exposed faces starting at `window.from`, appended to `out`.
  - Signature: `fn shade_faces( &self, walls: &[TerrainFace], casters: &[ShadowCaster], ground: &HeightField, window: Window, out: &mut Vec<(TerrainFace, Rc<ShadeLattice>)>, ) -> usize {`

- [`around`](shadow_view.rs) — The nine chunks around `coord`, itself included, in a fixed order.
  - Signature: `fn around(coord: ChunkCoord) -> [ChunkCoord; 9] {`

- [`neighbours_loaded`](shadow_view.rs) — Which of the nine chunks around `coord` the stream has, as one bit each: what a bake was made against.
  - Signature: `fn neighbours_loaded(manager: &ChunkManager, coord: ChunkCoord) -> u16 {`

- [`fresh_born`](shadow_view.rs) — The second the fade clock of a chunk that has just landed starts from: `0.0` while a phase change is being baked, `PHASE_TRANSITION_SECONDS` in any other case (the chunk appears with its shadow on).
  - Signature: `fn fresh_born(&self) -> f32 {`

- [`phase_changed`](shadow_view.rs) — Opens the window: a phase change just invalidated every map.
  - Signature: `fn phase_changed(&mut self) {`

- [`idle`](shadow_view.rs) — Closes the window: an update pass found nothing left to bake.
  - Signature: `fn idle(&mut self) {`

#### Internal types

- [`Window`](shadow_view.rs) — The slice of a chunk's work a step covers: `count` items starting at `from`.
  - Declaration: `struct Window {`

- [`PhaseFade`](shadow_view.rs) — Whether a phase change still owes fresh bakes their fade-in; the window opens with the phase change and closes when a pass of `update` finds no work. There is no fade outside a phase change: chunks that come with the stream land with their shadow on.
  - Declaration: `struct PhaseFade {`

#### Internal constants

- [`GROUND_SHADE_COLUMNS`](shadow_view.rs) — Columns whose lattice is read off the map in one piece of work.
  - Declaration: `const GROUND_SHADE_COLUMNS: usize = 128;`

- [`ENTITIES_PER_STEP`](shadow_view.rs) — How many entities, and how many exposed faces, are shaded in one step of a chunk's bake.
  - Declaration: `const ENTITIES_PER_STEP: usize = 16;`

- [`FACES_PER_STEP`](shadow_view.rs) — Exposed vertical faces shaded in a single piece of work.
  - Declaration: `const FACES_PER_STEP: usize = 24;`

- [`FACE_SHADE_STEPS`](shadow_view.rs) — Quads across an exposed vertical face of ground, and down it, for the shadow on it.
  - Declaration: `const FACE_SHADE_STEPS: u32 = 3;`

### `shadow_view_atlas.rs`

#### Internal functions

- [`default`](shadow_view_atlas.rs) — `Default`: the empty shadow atlas.
  - Signature: `fn default() -> Self {`

### `fire_light.rs` (only at night)

Campfires give their glow in the grade at any time, but only at night do they model faces in the scene shader and cast shadows: by day they are not seen. The shaders do not walk the lamps: they read the maps of `rendering/fire_map.rs`.

- [`night_share`](fire_light.rs) — How far into the night `grade` is, `0.0` at dusk and earlier, `1.0` at night: the fires shape the light.
- [`at_night`](fire_light.rs) — `lamps` dimmed to `share` of their light, none when it is zero.

#### Functions and methods

- [`near_view`](fire_light.rs) — Whether `point` (screen pixels) is within `margin` pixels of a `screen` that starts at the origin: on it.
  - Signature: `pub fn near_view(point: (f64, f64), screen: (f64, f64), margin: f64) -> bool {`
- [`light_response`](fire_light.rs) — How strongly a lamp reads under `grade`: faint by day, strongest at night, in between at dusk and dawn.
  - Signature: `pub fn light_response(grade: &PhaseGrade) -> f32 {`
- [`flicker`](fire_light.rs) — The flicker of a fire at `time_ms`: two slow sines of different pace, never below `0.8` or above `1.2`.
  - Signature: `pub fn flicker(time_ms: f64, phase: f64) -> f32 {`
- [`fire_lights`](fire_light.rs) — The lamps of the fires in `spots`, the nearest to `focus` first and at most `most`; those near the edge of `view` dim with `edge_fade`.
  - Signature: `pub fn fire_lights( spots: &[FireSpot], time_ms: f64, projection: ProjectionConfig, response: f32, focus: (f32, f32), view: (f32, f32), most: usize, ) -> Vec<FireLight> {`

#### Constants

- [`WISP_HEAD`](fire_light.rs) — Blocks above the player's feet the wisp floats around: about its head.
  - Declaration: `pub const WISP_HEAD: f64 = 0.45;`
- [`MAX_FIRE_LIGHTS`](fire_light.rs) — The world's fires that go into the light maps at once; the nearest win. Combat has its own limit.
  - Declaration: `pub const MAX_FIRE_LIGHTS: usize = 8;`
- [`FIRE_RADIUS_TILES`](fire_light.rs) — How far a campfire's light reaches over the ground, in tiles.
  - Declaration: `pub const FIRE_RADIUS_TILES: f32 = 3.2;`
- [`FIRE_LIGHT_HEIGHT`](fire_light.rs) — Blocks above the coals the light sits at: the middle of the flames.
  - Declaration: `pub const FIRE_LIGHT_HEIGHT: f64 = 0.28;`
- [`DAY_RESPONSE`](fire_light.rs) — How much of the light a fire throws by day, next to the night's `1.0`.
  - Declaration: `pub const DAY_RESPONSE: f32 = 0.12;`
- [`NIGHT_RESPONSE`](fire_light.rs) — How much of its full light a fire throws at night: the loudest it ever gets.
  - Declaration: `pub const NIGHT_RESPONSE: f32 = 0.3;`
- [`LIGHT_MARGIN_TILES`](fire_light.rs) — How far past the screen a fire or a tree still counts for the light, in tiles: a bit more than the reach.
  - Declaration: `pub const LIGHT_MARGIN_TILES: f64 = 9.0;`
- [`LIGHT_FADE_TILES`](fire_light.rs) — How many tiles before that margin a fire starts to fade in, so none switches on within sight.
  - Declaration: `pub const LIGHT_FADE_TILES: f64 = 4.0;`
- [`edge_fade`](fire_light.rs) — How much light a fire at `point` keeps: none `margin` px past the `screen`, all of it `fade` px in.
  - Signature: `pub fn edge_fade(point: (f64, f64), screen: (f64, f64), margin: f64, fade: f64) -> f32 {`

### `fire_shadow.rs`

#### Functions and methods

- [`FirePatch::cells`](fire_shadow.rs) — The cells it covers, and for each the texel square of the stamp it reads: `(cell, x, y)` with `x`.
  - Signature: `pub fn cells(&self) -> Vec<((i32, i32), u32, u32)> {`
- [`FireShadows::plan`](fire_shadow.rs) — Plans this frame's patches for `casters` lit by `fires`: the nearest `FIRE_SLOT_COUNT` casters.
  - Signature: `pub fn plan( &mut self, casters: &[FireCaster], fires: &[FireSource], volumes: &ShadowVolumes, metrics: BoxMetrics, dt_seconds: f32, ) -> (Vec<FirePatch>, Vec<SlotWrite>) {`

#### Constants

- [`FIRE_STAMP_PIXELS_PER_TILE`](fire_shadow.rs) — Texels per tile of a fire shadow: coarser than the baked ones (36), because the strip is small.
  - Declaration: `pub const FIRE_STAMP_PIXELS_PER_TILE: u32 = 24;`
- [`FIRE_SHADOW_OPACITY`](fire_shadow.rs) — The darkest a fire's shadow gets before the fire's own brightness scales it.
  - Declaration: `pub const FIRE_SHADOW_OPACITY: f32 = 0.7;`
- [`FIRE_SHADOW_FADE_SECONDS`](fire_shadow.rs) — Seconds a fire's shadow takes to ease in when its caster comes into the fire's reach.
  - Declaration: `pub const FIRE_SHADOW_FADE_SECONDS: f32 = crate::game::config::PHASE_TRANSITION_SECONDS;`
