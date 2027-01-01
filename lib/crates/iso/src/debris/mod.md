# Debris

This domain knows which pieces each entity is put together from and how they fly off when it is gathered. Every entity is born from the pieces of the voxel kit (`artifacts/vox/clay/vox_prefabs.py`); the pipeline stores how in one JSON per model and renders each piece with Blender, and the game uses it so that, when what is gathered falls, its pieces burst out instead of just vanishing.

- **The pieces** (`parts.rs`): `content/json/entity-parts.json` (from `vox_parts_pack.py`) holds, per entity sprite, the pieces in the order it was assembled: the name in the kit, the voxel where it is planted (`at`, over its lowest point) and the sprite it is drawn with (`debris/p_<hash>`, rendered with Blender and the same clay finish by `artifacts/vox/clay/vox_debris.py`, with the piece's origin at the foot of the anchor tile). A piece wider than the tile is rendered shifted (`shift`, in voxels) and the view puts it back. Only entities with a harvest rule are there. The voxels are the pipeline's: 128 per tile (`VOXELS_PER_TILE`) and 85 per block of height (`VOXELS_PER_BLOCK`); the file carries its unit and `parse_parts` rejects it when it does not match. The model's axis runs opposite to the grid's (its x goes down to the right): `model_to_grid` changes it.
- **The blast** (`blast.rs`): `blast` throws each piece from the middle of the entity's volume towards where it was, with a spin and a speed that come from a seeded stream (`DustRandom`), higher the higher it was. `pose_at` is a closed function of the time since the blast, without state: an arc, a single bounce (`DEBRIS_BOUNCE`), rest and, from `DEBRIS_FADE_AT_MS`, it shrinks to `DEBRIS_MIN_SCALE` and fades; at `DEBRIS_MS` nothing is left. The same seed always breaks the entity the same way. A piece that starts buried (the plate of a mine) and whose push is not enough to come out does not bounce: `flights` never takes the root of a negative.
- **The construction** (`build.rs`): the inverse experiment. `build_pose_at` runs the blast backwards: each piece leaves from where it would end up lying (`rest_of`), flies in an arc and settles where it was planted, growing from `DEBRIS_MIN_SCALE` to its size and turning opaque. Pieces wait `BUILD_DELAY_PER_BLOCK_MS` per block of height, so a tree rises from trunk to crown; `build_ms` says when the last one lands. It is a closed function of time, without state and without terrain (the view uses the entity's base as the ground).
- **How a loose item looks** (`looks` in the same file): each item, and each horde boon, with the sprite of the piece that stands for it on the ground when it comes from no entity (`PartsCatalog::look`).
- **The fall** (`fall.rs`): `Body` is a piece that obeys the terrain, advanced in fixed steps (`FALL_STEP`): gravity, a bounce on top of the column it treads (a lower level, the sand), a taller column sends it back, and water keeps it and it floats (`afloat`). `settle` lets it settle; `Drops::spawn_pieces` uses it so that drops fall to the level below or into the water, and the view (`debris_view.rs`) moves the bodies of the blast over the real terrain.

The view (`src/harvest/debris_view.rs`) puts each piece's sprite on screen and keeps the clocks; none of this is saved or touches the simulation.

## Public API

### `parts.rs`

#### Functions and methods

- [`parse_parts`](parts.rs) — Reads `content/json/entity-parts.json`.
  - Signature: `pub fn parse_parts(json: &str) -> Result<PartsCatalog, PartsError> {`
- [`parts_key`](parts.rs) — The key a sprite is found by: its path without the `/assets/` in front or the extension behind.
  - Signature: `pub fn parts_key(sprite: &str) -> &str {`
- [`PartsCatalog::of_sprite`](parts.rs) — The parts of the entity drawn with `sprite` (`/assets/tree/block_2.png`), if it has any.
  - Signature: `pub fn of_sprite(&self, sprite: &str) -> Option<&EntityParts> {`
- [`model_to_grid`](parts.rs) — Where a point of the model, `(x, y)` voxels from the anchor tile's foot, lies on the ground.
  - Signature: `pub fn model_to_grid(x: f64, y: f64) -> GridPoint {`
- [`PartsCatalog::len`](parts.rs) — How many entities the catalog knows.
  - Signature: `pub fn len(&self) -> usize {`
- [`PartsCatalog::is_empty`](parts.rs) — Whether the catalog knows no entity at all.
  - Signature: `pub fn is_empty(&self) -> bool {`
- [`footprint_offset`](parts.rs) — How far the entity's volume sits from its anchor tile's centre, in columns: a footprint runs towards +x.
  - Signature: `pub fn footprint_offset(tiles: [u32; 3]) -> GridPoint {`
- [`shift_to_grid`](parts.rs) — The columns a wide piece's sprite was rendered off its foot: it sits on the 2x2 canvas.
  - Signature: `pub fn shift_to_grid(shift: [f64; 2]) -> GridPoint {`

#### Constants

- [`VOXELS_PER_TILE`](parts.rs) — Voxels across one tile: the unit the pieces are measured in, along the ground.
  - Declaration: `pub const VOXELS_PER_TILE: f64 = 128.0;`
- [`VOXELS_PER_BLOCK`](parts.rs) — Voxels in one block of height.
  - Declaration: `pub const VOXELS_PER_BLOCK: f64 = 85.0;`

#### Types

- [`Part`](parts.rs) — A kit piece placed in an entity: its name, where it is planted, its sprite and how far it was moved when rendered.
  - Declaration: `pub struct Part { pub piece: String, pub at: [f64; 3], pub sprite: String, pub shift: [f64; 2] }`
- [`EntityParts`](parts.rs) — An entity as the pieces it is made of, in the order they were assembled.
  - Declaration: `pub struct EntityParts { pub tiles: [u32; 3], pub parts: Vec<Part> }`
- [`PartsCatalog`](parts.rs) — The parts of every entity that can be blown apart, found by their sprite.
  - Declaration: `pub struct PartsCatalog { .. }`
- [`PartsError`](parts.rs) — Why the pieces were not read: something that is not JSON, or units other than the engine's.
  - Declaration: `pub enum PartsError { Json(..), Units }`

### `blast.rs`

#### Functions and methods

- [`blast`](blast.rs) — Throws every piece of `parts` out from the middle of the entity, scattered by the stream of `seed`.
  - Signature: `pub fn blast(parts: &EntityParts, seed: u64) -> Vec<Fragment> {`
- [`pose_at`](blast.rs) — How `fragment` looks `ms` after the blast; `None` once it is gone.
  - Signature: `pub fn pose_at(fragment: &Fragment, ms: f64) -> Option<Pose> {`
- [`rest_of`](blast.rs) — Where `fragment` ends up lying, in columns from the anchor's centre: where its bounce ends.
  - Signature: `pub fn rest_of(fragment: &Fragment) -> [f64; 2] {`
- [`look_at`](blast.rs) — The share of its size a piece is drawn at and how opaque it is `ms` after the blast; `None` once it is gone.
  - Signature: `pub fn look_at(ms: f64) -> Option<(f64, f64)> {`

#### Constants

- [`DEBRIS_MS`](blast.rs) — Real milliseconds from the blast until the last piece is gone.
  - Declaration: `pub const DEBRIS_MS: f64 = 1900.0;`
- [`DEBRIS_FADE_AT_MS`](blast.rs) — Real milliseconds from the blast at which the pieces start to fade and shrink.
  - Declaration: `pub const DEBRIS_FADE_AT_MS: f64 = 1300.0;`
- [`DEBRIS_MIN_SCALE`](blast.rs) — Smallest share of its size a piece shrinks to as it goes.
  - Declaration: `pub const DEBRIS_MIN_SCALE: f64 = 0.55;`
- [`DEBRIS_GRAVITY`](blast.rs) — Blocks per second squared the pieces fall at.
  - Declaration: `pub const DEBRIS_GRAVITY: f64 = 22.0;`
- [`DEBRIS_BOUNCE`](blast.rs) — Share of its speed a piece keeps when it first hits the ground.
  - Declaration: `pub const DEBRIS_BOUNCE: f64 = 0.3;`
- [`DEBRIS_SLIDE`](blast.rs) — Share of its sideways speed a piece keeps through that bounce.
  - Declaration: `pub const DEBRIS_SLIDE: f64 = 0.4;`
- [`DEBRIS_SPEED`](blast.rs) — Columns per second the pieces fly out at, slowest and fastest.
  - Declaration: `pub const DEBRIS_SPEED: (f64, f64) = (0.8, 2.2);`
- [`DEBRIS_THROW`](blast.rs) — Blocks per second the pieces are thrown up at, lowest and highest.
  - Declaration: `pub const DEBRIS_THROW: (f64, f64) = (2.4, 4.4);`
- [`DEBRIS_THROW_PER_BLOCK`](blast.rs) — Blocks per second of throw added for each block of height a piece stood at.
  - Declaration: `pub const DEBRIS_THROW_PER_BLOCK: f64 = 0.35;`

#### Types

- [`Fragment`](blast.rs) — One piece of an entity in flight: where it stood and how it was thrown.
  - Declaration: `pub struct Fragment { pub part: usize, pub start: [f64; 3], pub velocity: [f64; 3] }`
- [`Pose`](blast.rs) — Where a fragment is and how it looks `ms` after the blast.
  - Declaration: `pub struct Pose { pub at: [f64; 3], pub scale: f64, pub alpha: f64 }`

**Long entities.** A footprint of several tiles runs towards +x and +y from its anchor, so the model is drawn from the far corner: `footprint_offset(tiles)` adds `tiles - 1` columns to the starting point of each piece (`blast`), and a 1×1 entity stays the same.

### `build.rs`

#### Functions and methods

- [`build_ms`](build.rs) — Milliseconds from the first piece leaving the ground to the last one settling in place.
  - Signature: `pub fn build_ms(fragments: &[Fragment]) -> f64 {`
- [`build_pose_at`](build.rs) — How `fragment` looks `ms` into a build: the blast run backwards, from where it lay to where it stood.
  - Signature: `pub fn build_pose_at(fragment: &Fragment, ms: f64) -> Option<Pose> {`

#### Constants

- [`BUILD_DELAY_PER_BLOCK_MS`](build.rs) — Milliseconds a piece waits for each block of height it stands at, so a build rises from the ground.
  - Declaration: `pub const BUILD_DELAY_PER_BLOCK_MS: f64 = 320.0;`
- [`BUILD_FADE_IN`](build.rs) — Share of its flight a piece takes to grow back to full size and opacity.
  - Declaration: `pub const BUILD_FADE_IN: f64 = 0.35;`

### `fall.rs`

#### Functions and methods

- [`Body::thrown`](fall.rs) — The body of `fragment` thrown from the tile centred at `origin`, whose entity stood on the block `base`.
  - Signature: `pub fn thrown(fragment: &Fragment, origin: [f64; 2], base: f64) -> Self {`
- [`Body::step`](fall.rs) — Advances the fall by one [`FALL_STEP`] over `ground`, which tells what each column holds.
  - Signature: `pub fn step(&mut self, ground: &dyn Fn(i32, i32) -> Option<Floor>) {`
- [`settle`](fall.rs) — Lets `fragment` fly from the tile centred at `origin` (its entity on the block `base`) until it comes.
  - Signature: `pub fn settle( fragment: &Fragment, origin: [f64; 2], base: f64, ground: &dyn Fn(i32, i32) -> Option<Floor>, ) -> Body {`

#### Constants

- [`FALL_STEP`](fall.rs) — Seconds of one step of the fall.
  - Declaration: `pub const FALL_STEP: f64 = 1.0 / 120.0;`
- [`FALL_LIMIT`](fall.rs) — Seconds after which a piece that has not settled is put to rest where it is.
  - Declaration: `pub const FALL_LIMIT: f64 = 4.0;`
- [`REST_SPEED`](fall.rs) — Blocks per second under which a bounce is not a bounce: the piece lies there.
  - Declaration: `pub const REST_SPEED: f64 = 0.9;`
- [`WALL_BOUNCE`](fall.rs) — Share of its sideways speed a piece keeps when it hits a taller column and is turned back.
  - Declaration: `pub const WALL_BOUNCE: f64 = 0.35;`
- [`WATER_DRAG`](fall.rs) — Share of its sideways speed a piece keeps when it lands in water, which takes it all but a drift.
  - Declaration: `pub const WATER_DRAG: f64 = 0.15;`
