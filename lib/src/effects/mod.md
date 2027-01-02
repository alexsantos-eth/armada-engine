# Effects — ambient particles

Client domain (`iso-core`) that sows and draws the ambient particles: motes of pollen under the sun and fireflies at night. They are view state, like the player's dust and the clouds: they run in real time (not in ticks), are never saved and the world does not know they exist. What is in the air is decided by the effective phase and the ground under the player; where it goes, by the wind, with a slow gust modulated by real time and the strength of the biome's wind.

## What comes from the engine

`iso_engine::particles` has what every effect shares: the pool (`Swarm`), the flight (`Flight`), the steady births (`Births`), the scatter (`Scatter`), a point in the air (`AirPoint`) and the looks (`SparkStyle`, `BallStyle`, `ShineStyle`, `GlowShapes`, `cube_draw`). Here is what each effect is: when it is born, how it moves, its sizes and its tones. The looks the game uses are `SPARK` (`fire.rs`), `SHINE` and `SHAPES` (`flame.rs`), and the blocks of `chunk.rs`.

## What it needs from outside

- The world's clock (`Game::clock`) and the light override (`Game::phase_override`, from the editor or a scene), to know the phase with `iso::lighting::phase_at`.
- The `ChunkManager`, for the ground's height (`column_at(...).elevation`), the surface (`c.surface`) and the strength of the biome's wind (`biomes()` → `world.biome(x, y).wind_strength`). Without biomes in play, the strength of `game::config::WIND`, which is also the wind that pushes them.

## Public API

### `ambient.rs`

- [`AmbientKind`](ambient.rs) — The kinds of ambient particle.
- [`SpawnEnv<'a>`](ambient.rs) — what is seen where they can be born: `center_x`/`center_y` (the camera's point of aim, in columns), `phase` (effective phase), `time_ms` (for the gusts), and three borrows: `height_at`, `surface_at` and `wind_at` (strength of the wind at the column).
- [`AmbientParticles::new(seed: u64)`](ambient.rs) — the empty swarm; the client passes `WORLD_SEED`, tests a fixed seed.
- [`AmbientParticles::live(&self) -> usize`](ambient.rs) — How many particles are in the air, for the tests and the heads-up display.
- [`AmbientParticles::update(&mut self, elapsed_ms: f64, env: &SpawnEnv)`](ambient.rs) — Ages every particle by `elapsed_ms` of real time, spawns whatever the phase and the ground allow.
- [`AmbientParticles::collect(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>)`](ambient.rs) — queues each one as a lump of clay (the blob of `iso_engine::sprites`, round and with a gradient) with `scene_key(..., ENTITY_LAYER, ...)`; they inherit the depth, the phase grade and the tilt-shift of the presentation pass.
- [`firefly_pulse(age_ms: f64, phase: f64) -> f64`](ambient.rs) — The blink of a firefly across its life, in `[0.1, 1]`.
- `MAX_PARTICLES: usize = 200` — overall limit of the pool; below it, the rates per class decide.

#### Functions and methods

- [`AmbientParticles::new`](ambient.rs) — An empty set of ambient particles.
  - Signature: `pub fn new(seed: u64) -> Self {`
- [`AmbientParticles::live`](ambient.rs) — How many particles are in the air, for the tests and the heads-up display.
  - Signature: `pub fn live(&self) -> usize {`
- [`AmbientParticles::update`](ambient.rs) — Ages every particle by `elapsed_ms` of real time, spawns whatever the phase and the ground allow.
  - Signature: `pub fn update(&mut self, elapsed_ms: f64, env: &SpawnEnv) {`
- [`AmbientParticles::collect`](ambient.rs) — Queues every particle as a chunky voxel in the scene's depth order; the fireflies.
  - Signature: `pub fn collect( &self, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constants

- [`MAX_PARTICLES`](ambient.rs) — Every particle alive at once, across all kinds.
  - Declaration: `pub const MAX_PARTICLES: usize = 200;`

## Spawning rules

| Class | When | Where |
| ----- | ------ | ----- |
| Pollen | Day, dawn or dusk (12/s) | Any ground that is not water |
| Firefly | Night (6/s) or dusk (3/s) | Grass or bare earth |

Births happen in a disc of `SPAWN_RADIUS` (15) columns around the player; a particle is dropped beyond 20 columns or at the end of its life (6–9 s for pollen, 5–8 s for a firefly). The scatter is a `Scatter` of its own: the same seed and the same frames → the same swarm.

## Limits

- None of this touches the domain or the save; when an effect needs the world, it is decided here by reading columns, never writing them.
- Every particle (ambient, fire, emitters, the flame's wake, dust) reaches `SpriteAtlas::draw_voxel`, which draws a round lump inside the voxel's box; the `voxel_*` names are still about the box. They are drawn whole (without cutting to tiles or a shadow of their own); at 5–9 px they vanish in the tilt-shift.

## Fire (`fire.rs`)

Flames, sparks and smoke of the entities with `asset.fire` (the campfire). The same contract as the ambient particles: real time, voxels with `ENTITY_LAYER`, nothing is saved.

- [`FireSpot`](fire.rs) — The engine's `LampSpot`, whose `phase` tells one flame's flicker from another's. A fire burning on a column: its cell centre in columns and the ground under it in blocks.
- [`Fire::new(seed: u64)`](fire.rs) / `Fire::default()` — the empty pool.
- [`Fire::live(&self) -> usize`](fire.rs) — How many sparks and wisps are in the air.
- [`Fire::update(&mut self, elapsed_ms: f64, spots: &[FireSpot])`](fire.rs) — ages, drops and throws sparks (4.5/s) and smoke (2.4/s) per fire.
- [`Fire::collect(&self, spots, time_ms, projection, draws)`](fire.rs) — queues flames, sparks and smoke.
- `MAX_EMBERS: usize = 160` — overall limit of sparks and smoke.

## Animated entities (`emitters.rs`)

What moves over the entities with `asset.effect` in their blueprint (`"effect": "torch"`, etc.). The atlas sprite stays still; the flames, the lantern, the flies, the steam and the leaves are drawn here as voxels, with the engine's `cube_draw` and the `sort_key` of `fire.rs`. The same contract: real time, `ENTITY_LAYER`, nothing is saved.

| `effect` | Entity | What it draws |
| -------- | ------- | ---------- |
| `torch` | `torch_post` | The campfire's flame at half size, in the cup of the post; sparks (1.8/s) and a thread of ash (`Ash`, 0.9/s) |
| `engines` | `crashed_ship` | Soft light grey smoke, larger than the torch's, rising from the two nozzles of the crashed ship |
| `pyre` | `flame_tower_*` | The brazier's two flames, in the tower's high bowl; sparks (5/s) |
| `crystal` | `amber_spire_*` | An amber halo that breathes in the crystal and the odd splinter of amber (1.6/s) |
| `brazier` | `brazier` | Two campfire flames side by side, lower; sparks (5/s), without smoke |
| `lantern` | `hanging_lantern` | Iron lantern with flickering glass, hanging from three links; a pendulum of 2.3 s and ±0.3 rad under the hook |
| `flies` | `fly_swarm`, `fly_swarm_bones`, `fly_swarm_sand` | 12 flies in Lissajous orbits with a buzz, around a point that drifts slowly |
| `geyser` | `geyser` | A 5.2 s cycle: soft steam (1.4/s) and, in the last 1.3 s, a burst of drops (90/s, gravity 5.5 blocks/s²) and steam (16/s) |
| `leaves` | `leaf_emitter` | Leaves (0.8/s) that fall from 1.45–1.95 blocks fluttering and rest for 1.6 s on the ground |
| `candles` | `ritual_candles` | A little flame (an orange block + a yellow tip) on each of the 5 wicks, out of phase |

- [`EffectSpot`](emitters.rs) — An animated entity on screen: what it does and where it stands.
- [`Emitters::new(seed)`](emitters.rs) / `Emitters::default()`; [`live()`](emitters.rs) counts what is in the air.
- [`Emitters::update(elapsed_ms, time_ms, spots)`](emitters.rs) — ages, drops and throws; `time_ms` is the same clock it is drawn with (`wind_ms`), so that the geyser blows when its jet shows.
- [`Emitters::collect(spots, time_ms, projection, draws)`](emitters.rs) — each spot's own parts (a pure function of time and the tile) and the motes.
- [`geyser_burst(time_ms, phase) -> f64`](emitters.rs) — 0 at rest, rises to 1 and falls during the burst.
- `MAX_MOTES: usize = 260` — overall limit of sparks, smoke, drops, steam and leaves.

The anchors (the torch's cup, the brazier's bowl, the lantern's hook, the geyser's mouth, the wicks, the high brazier's bowl and the spire's crystal) are measured in voxels of the models in `artifacts/vox/clay/vox_buildings.py`, which name them in their comments: when a piece is moved there, the constant here has to move.

The flames of torch and brazier, the candles and the lantern's glass are light (`flame.rs`): the night does not darken them.


**Editable smoke points (`lib/data/emitters.json`, `emit_points.rs`).** One list per effect (today `engines`); each point carries `at` (voxels from the centre of the tile and the ground, in the model's axes: x and y are crossed relative to the game), `rate` (per second), `scale`, `spread`, `drift` (columns/s in x and y, blocks/s upwards) and `sort` (columns added to the tile the particle is sorted in depth by: positive sends it behind the sprite, negative in front; beyond ~1.5 the ground covers it). To move a nozzle just edit that file.

Smoke and steam are not all the same lump: each particle has its `phase`, which `blob::cloud_of` turns into a cloud of its own (4 to 7 lobes, larger at the top) and `look()` into a size and a brightness of its own; the three-face gradient gives the volume (light above, dark below).

## Chunks (`chunk.rs`)

The blocks with round edges the fight is made of: puffs of fire, pale ash smoke, rocks, splinters and the beads of a trail. A [`Chunk`](chunk.rs) is a cube whose edges are as round as those of the trees' `leaf_block` (`ROUND`: 6 voxels of 13 of half its side), a little uneven in its own way (`seed`) and turned (`turn`). Only the facets that look at the viewer are drawn, as `DrawKind::Glow` quads. It is shaded in four tones that run into each other: each corner knows how lit it is, and each tone is laid over the darker ones with that share as its alpha, one draw for each tone. Its detail follows its size on the screen: a plain cube under `PLAIN` pixels, one tone for each facet under `SMALL`, and edges twice as fine from `FINE`.

- [`Chunk::push`](chunk.rs) — Queues it in four tones, from the lit one to the dark one.
- [`heat_tones`](chunk.rs) — The tones of something that cools from 0 to 1: white hot, yellow, orange, red, dusty pink and pale ash (`HEAT`). As it stops giving light, the night darkens it.
- [`shine_tones`](chunk.rs) — The tones of a block of coloured light that goes out from 0 to 1: white, its own colour and a dim one (`SHINE`).
- [`clay_tones`](chunk.rs) — The tones of a lump of clay of one colour.
- [`darkened`](chunk.rs) — A colour some way into the dark of the night, for what is cold but is drawn with the lights.

Campfires, torches, candles, the wisp and the glass of the lanterns are made of them too (`flame.rs`, `emitters.rs`, `wisp.rs`).

### `windows.rs`

Light of the lit windows and doors of buildings, only at night (`night_share`): the leaf in warm light, a bloom on the wall made of nested squares that grow from the shape of the leaf (no rays; a door's does not go below its foot) and a straight patch of light on the ground in front, shorter than the leaf's height (`REACH_SHARE`), with a soft gradient to zero and stronger at doors. All of it goes in the emissive pass as `DrawKind::Glow` (flat quads with alpha per corner), so nothing is round. The pane with its bloom and the patch are marked `hidden_by_scene` (the patch also carries the draw key of the ground of the tile where it ends): `assets::sprites::hide_behind_scene` takes the light off the corners covered by an entity drawn later (a tree or a house in front); the building's own drawing (`WindowGlow::own`) never covers them. The catalog comes from `iso::windows`.

- [`pane_lights`](windows.rs) — The light the openings in `glows` throw on what stands in front, `night` of the way into the night.
  - Signature: `pub fn pane_lights( glows: &[WindowGlow], projection: ProjectionConfig, night: f32, ) -> Vec<PaneLight> {`
- [`collect`](windows.rs) — Queues the light of every opening in `glows` for the emissive pass, `night` of the way into the night.
  - Signature: `pub fn collect(glows: &[WindowGlow], projection: ProjectionConfig, emissive: &mut Vec<SpriteDraw>, night: f32) {`

### Night light

Night light without a shape of its own, drawn in the emissive pass (over the grade, so the night tint does not put it out) and hidden pixel by pixel by what is drawn in front (`iso_engine::lights::GlowMaterial`).

- Fireflies (`ambient.rs`): a pale green halo with a bright blinking point, not a voxel tinted by the grade; at dusk they glow at 40%.
- Sparks: those of campfire, torch, brazier, lantern and wisp are drawn by `push_cinder` in the scene by day and, by night, over the grade, with a halo; they cross-fade with the light so as not to be drawn twice. The hanging lantern now throws sparks (1.4/s).

## Flames as light (`flame.rs`)

A fire speaks the language of the explosions: [`flames`](flame.rs) is a bed of red coals (`COALS`) and the blocks that climb off it (`TONGUES`), born yellow, which cool to red and shrink away as they rise (`CLIMB_MS`, `COOLS`), the hottest drawn last. Everything is a function of the time, so nothing is kept. They are light: [`Chunk`](chunk.rs)s drawn as `DrawKind::Glow` in the emissive pass, so the night does not put them out, what is in front covers them pixel by pixel and the DoF blurs them with the scene. `frame_loop` takes the glows out of the emissive pass without reordering them.

- [`push_cinder`](flame.rs), [`cinder_tones`](flame.rs) — A spark: a small block that tumbles in its halo, cools and shrinks. Those of campfires, torches, braziers, lanterns and the wisp, and the splinters of amber of a spire, in the tones of `shine_tones`.
- [`push_ash`](flame.rs) — The smoke of a campfire or a torch: blocks that leave the fire reddish, go pale and shrink away. They go with the lights and the night darkens them (`heat_tones`), as in the explosions. The crashed ship's smoke and the geyser's steam are still soft clouds.
- [`push_fire`](flame.rs) — Queues a whole fire at `at` as light: the campfire's flames at `time_ms`, scaled by `(across, up)`.
- [`SHINE`](flame.rs) — The glow of something that shines on its own (a lantern's glass, the wisp, a spire's crystal).
- Only at night do they go to the emissive pass: by day (`night_share` = 0) the engine's `light_by_day` moves them to the scene, so the light target and its blur do not run for a fire in full sun. The bloom of the lights is computed by the grade shader in the same final pass: it is not another pass.
- How many points the outline of a `dot` has depends on its radius on screen (`GlowShapes::corners` and `slack`): from 8 in a mote of a couple of pixels to 22 in a large ball. Pollen and sparks are dozens per frame, and with a fixed 22 points their vertices were almost all of the scene's on a phone.

## Round 3 of VFX with Tunic as the reference (`pickup_sparks.rs`, `hit_spark.rs`, `ambient.rs`, `emitters.rs`)

- Pick-up glints: each spark is a soft halo of its rarity colour, a four-pointed star that twinkles (`star`) and a core. Light: with the scene by day, over the grade by night (`light_by_day`).
- Harvest hit ([`hit_spark`](hit_spark.rs)): where the hands land a warm white star opens and closes in 170 ms with five strokes coming out of it; the one of felling is larger. It is local to the blow: no camera shake, screen flash or hitstop (Alex rejected them).
- Falling leaves (`emitters::push_leaf`): a flat leaf shape (the engine's `flake`) in two halves at the sides of the vein; it swings like a pendulum and turns over along its length (showing its shaded face); on the ground it lies still.
- Pollen (`ambient::collect_pollen`): a mote of sun, a warm veil around a point that twinkles and now and then opens into a tiny star.
- Dust, smoke and steam: the particle clouds (`assets::blob`) have a third ring with alpha 0 at the edge, so they melt into the background; dust grows as it disperses (`DUST_SWELL`) and the geyser's steam spreads more and lightens as it rises.

### `emit_points.rs`

#### Functions and methods

- [`EmitPoint::anchor`](emit_points.rs) — The point in columns and blocks, as the motes move.
  - Signature: `pub fn anchor(&self) -> (f64, f64, f64) {`
- [`points`](emit_points.rs) — The points of `kind`, if the file lists any.
  - Signature: `pub fn points(kind: EntityEffect) -> &'static [EmitPoint] {`

### `emitters.rs`

#### Functions and methods

- [`flame_height`](emitters.rs) — Blocks over the ground the flame of an entity that burns is at, if it does.
  - Signature: `pub fn flame_height(kind: EntityEffect) -> Option<f64> {`
- [`Emitters::new`](emitters.rs) — The empty bag; the scatter of what the spots throw off comes from `seed`.
  - Signature: `pub fn new(seed: u64) -> Self {`
- [`Emitters::live`](emitters.rs) — How many motes are in the air (or lying on the ground, for leaves).
  - Signature: `pub fn live(&self) -> usize {`
- [`Emitters::update`](emitters.rs) — Ages and moves every mote by `elapsed_ms` of real time, drops the spent ones.
  - Signature: `pub fn update(&mut self, elapsed_ms: f64, time_ms: f64, spots: &[EffectSpot]) {`
- [`Emitters::collect`](emitters.rs) — Queues every spot's own moving parts (flames, the lantern, the flies) and every mote, as voxels.
  - Signature: `pub fn collect( &self, spots: &[EffectSpot], time_ms: f64, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`
- [`geyser_burst`](emitters.rs) — How hard a geyser is blowing at `time_ms`: 0 while it is quiet, rising to 1.
  - Signature: `pub fn geyser_burst(time_ms: f64, phase: f64) -> f64 {`

#### Constants

- [`MAX_MOTES`](emitters.rs) — Everything thrown off at once, across every animated entity in view.
  - Declaration: `pub const MAX_MOTES: usize = 260;`

### `fire.rs`

#### Functions and methods

- [`Fire::new`](fire.rs) — The empty fire swarm; the scatter of what it throws off comes from `seed`.
  - Signature: `pub fn new(seed: u64) -> Self {`
- [`Fire::live`](fire.rs) — How many sparks and wisps are in the air.
  - Signature: `pub fn live(&self) -> usize {`
- [`Fire::update`](fire.rs) — Ages every spark and wisp by `elapsed_ms` of real time, drops the spent ones and lets each fire.
  - Signature: `pub fn update(&mut self, elapsed_ms: f64, spots: &[FireSpot]) {`
- [`Fire::collect`](fire.rs) — Queues the flames of every fire in `spots` and every spark and wisp as voxels in the scene's depth order.
  - Signature: `pub fn collect( &self, spots: &[FireSpot], time_ms: f64, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constants

- [`MAX_EMBERS`](fire.rs) — Every spark and wisp of smoke alive at once, across all fires.
  - Declaration: `pub const MAX_EMBERS: usize = 160;`

### `hit_spark.rs`

#### Functions and methods

- [`HitSparks::update`](hit_spark.rs) — Ages the sparks by `elapsed_ms` of real time and drops the spent ones.
  - Signature: `pub fn update(&mut self, elapsed_ms: f64) {`
- [`HitSparks::collect`](hit_spark.rs) — Queues the sparks as light: with the scene by day, over the night's tint after dark.
  - Signature: `pub fn collect( &self, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constants

- [`HIT_MS`](hit_spark.rs) — Real milliseconds a hit spark lasts.
  - Declaration: `pub const HIT_MS: f64 = 170.0;`

### `pickup_sparks.rs`

#### Functions and methods

- [`spark_count`](pickup_sparks.rs) — Sparks of a pickup: a few for a common one and four more for each step up.
  - Signature: `pub fn spark_count(rarity: ItemRarity) -> usize {`
- [`PickupSparks::burst`](pickup_sparks.rs) — Throws the sparks of a pickup of `rarity` from the point (`x`, `y`) in columns, `height` blocks up.
  - Signature: `pub fn burst(&mut self, rarity: ItemRarity, (x, y): (f64, f64), height: f64, ground: f64) {`
- [`PickupSparks::update`](pickup_sparks.rs) — Moves the sparks by `elapsed_ms` of real time and drops the ones that are over.
  - Signature: `pub fn update(&mut self, elapsed_ms: f64) {`
- [`PickupSparks::collect`](pickup_sparks.rs) — Queues the sparks as light: with the scene by day, and once night falls into `emissive`.
  - Signature: `pub fn collect( &self, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constants

- [`MAX_SPARKS`](pickup_sparks.rs) — Sparks alive at once.
  - Declaration: `pub const MAX_SPARKS: usize = 160;`

### `wisp.rs`

#### Functions and methods

- [`Wisp::new`](wisp.rs) — The floating flame at rest.
  - Signature: `pub fn new(seed: u64) -> Self {`
- [`Wisp::lamp`](wisp.rs) — The lamp it is: constant, with no pulse and no boost when it darts.
  - Signature: `pub fn lamp(&self) -> FireSpot {`
- [`WISP_HEAD`](wisp.rs) — Blocks above the player's feet the wisp floats around: about its head.
- [`Wisp::send`](wisp.rs), [`Hunt`](wisp.rs) — Sends the flame to fight at a point in the air, with the heat that grows on hitting, or lets it go back to the shoulder.
- [`Wisp::update`](wisp.rs) — Moves the wisp and its sparks by `elapsed_ms` of real time, chasing `anchor`.
  - Signature: `pub fn update(&mut self, elapsed_ms: f64, anchor: Anchor) {`
- [`Wisp::collect`](wisp.rs) — Queues the flame, its glow and the sparks as light: in the scene by day.
  - Signature: `pub fn collect( &self, time_ms: f64, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constants

- [`MAX_SPARKS`](wisp.rs) — Sparks alive at once.
  - Declaration: `pub const MAX_SPARKS: usize = 120;`
- [`WISP_LIGHT`](wisp.rs) — How much of a campfire's light the wisp throws at rest.
  - Declaration: `pub const WISP_LIGHT: f32 = 0.85;`
