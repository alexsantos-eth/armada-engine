# Lighting

This client domain connects the lighting of the engine with the world and the phases of the game, and draws the shafts of light over the villages.

The shadows of the clouds are the engine's `CloudShadows`, which `Game::new` loads with the pattern of `content/images`.

It must adapt the domain without introducing alternative rules of light or phase. Handling textures, auxiliary cameras and visual materials stays enclosed in this infrastructure boundary.

It is not the source of truth for geometry, exposure or shadow order; those decisions belong to the engine.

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

### `shadow_view.rs`

The baked shadows are the engine's (`iso_engine::shadows`); their guide is in `engine/crates/iso-engine/src/shadows/mod.md`. This file tells them about the world of Armada and about its phases.

- [`ShadowScene`](shadow_view.rs) — The engine's `BakedShadows` with the phase they are baked for. It derefs to them, so `collect_ground`, `shade_on`, `forget` and the rest are called on it directly.
  - Signature: `pub fn new(phase: BakePhase, masks: SilhouetteMasks, metrics: BoxMetrics) -> Self {`
- [`ShadowScene::set_phase`](shadow_view.rs) — Changes phase and bakes everything again under its light; the new shadows ease in.
- [`ShadowScene::erase`](shadow_view.rs), [`update`](shadow_view.rs) and [`settled`](shadow_view.rs) — Those of the engine, over a `ChunkManager`.
- [`ShadowLand`](shadow_view.rs) — The `ChunkManager` as a `ShadowWorld`: its columns, its entities and the artwork of its stairs.

#### Constants

- [`SHADOWS`](shadow_view.rs) — The engine's defaults, easing in during `PHASE_TRANSITION_SECONDS` (`game::config`).
- [`GROUND_SHADOW_LAYER`](shadow_view.rs) — Ground shadows draw over the terrain of their own column and under anything standing on it.

## Implementation details

### Lamps

The lamps are the engine's (`iso_engine::lights`, `LampConfig::DEFAULT`). Combat has its own limit of lamps apart from the world's. Campfires give their glow in the grade at any time, but only at night (`rendering::grade::night_share`) do they model faces in the scene shader and cast shadows: by day they are not seen.
