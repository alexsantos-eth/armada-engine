# Player

This domain holds the player's state, movement, physics and the game effects shared by the clients. It keeps the rules that turn simulation inputs into changes of position and state.

Physics must be independent of the render rate and work with world data, not with backend objects. Domain effects express events or playable state, not particular particles or sounds.

It does not draw the player, play audio or read devices directly. Those adaptations are done outside the domain crate.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `dust.rs`

#### Functions and methods

- [`get_dust`](dust.rs) — A puff of dust `ms` real milliseconds after it rose: how far through its life of `duration`
  - Signature: `pub fn get_dust(ms: f64, duration: f64, alpha: f64) -> Option<DustLook> {`

- [`mix_color`](dust.rs) — The colour `share` (`0` → `1`) of the way from `from` to `to`, channel by channel, rounded towards `from`.
  - Signature: `pub fn mix_color(colors: (u32, u32), share: f64) -> u32 {`

- [`get_dust_voxels`](dust.rs) — The voxels of a puff of dust of `shape`, scattered by the engine's [`RandomStream`](../../../../../engine/crates/iso-engine-core/src/random/mod.md) of `seed`.
  - Signature: `pub fn get_dust_voxels( shape: DustShape, seed: u64, kick: GridPoint, origin: GridPoint, ) -> Vec<DustVoxel> {`

- [`get_dust_voxel_at`](dust.rs) — Where `voxel` is `progress` of the way through its puff's life (`0` → `1`): in columns from the feet.
  - Signature: `pub fn get_dust_voxel_at(voxel: DustVoxel, progress: f64) -> DustVoxelState {`

- [`get_dust_column`](dust.rs) — The column a voxel of dust at `point` (on the ground, in columns) is drawn with, for feet at `feet`.
  - Signature: `pub fn get_dust_column( point: GridPoint, feet: GridPoint, level: f64, top_at: impl Fn(i32, i32) -> Option<f64>, ) -> DustColumn {`

- [`voxel_faces`](dust.rs) — A small voxel standing on the ground, `size` tiles wide, its bottom centred on a point: its top.
  - Signature: `pub fn voxel_faces(size: f64, tile_width: f64, tile_height: f64, box_height: f64) -> VoxelFaces {`

- [`jet_nozzle`](dust.rs) — Where a jetpack's nozzles are, in columns from the feet, on the back of a player drawn in `facing`.
  - Signature: `pub fn jet_nozzle(facing: usize, facings: usize) -> GridPoint {`

#### Constants

- [`DUST_MS`](dust.rs) — Real milliseconds a puff of dust lasts, at a take-off or a landing.
  - Declaration: `pub const DUST_MS: f64 = 360.0;`

- [`DUST_ALPHA`](dust.rs) — Opacity of a puff of dust as it rises, fading to `0` over [`DUST_MS`].
  - Declaration: `pub const DUST_ALPHA: f64 = 0.85;`

- [`DUST_MIN_IMPACT`](dust.rs) — Landings softer than this, in blocks per tick (a small step down), raise no dust.
  - Declaration: `pub const DUST_MIN_IMPACT: f64 = 0.1;`

- [`DUST_COLORS`](dust.rs) — Shades of dust: white to a light grey.
  - Declaration: `pub const DUST_COLORS: (u32, u32) = (0xffffff, 0xdbdbdb);`

- [`BURST_DUST`](dust.rs) — The puff of a take-off or a landing: a ring of voxels that bursts out from the feet.
  - Declaration: `pub const BURST_DUST: DustShape = DustShape {`

- [`RIPPLE_DUST`](dust.rs) — The ring left on the surface where a body broke it, and the one that spreads from a swimmer floating.
- [`SPLASH_DUST`](dust.rs) / [`splash_of`](dust.rs) — The crown of water of a plunge, scaled by the speed the body went in with.
- [`WAKE_DUST`](dust.rs) — One crest of the V a swimmer drags behind it: it runs outwards and back along its own arm of the V.

- [`JET_FIRE`](dust.rs) / [`JET_FIRE_COLORS`](dust.rs) — The flame a jetpack spits from its nozzles while flying: small voxels, yellow to orange, that go down and die out in 200 ms.
  - Declaration: `pub const JET_FIRE: DustShape = DustShape {`

- [`JET_SMOKE`](dust.rs) / [`JET_SMOKE_COLORS`](dust.rs) — The smoke it leaves behind: big voxels, grey to almost black, that spread and rise slowly for almost a second.
  - Declaration: `pub const JET_SMOKE: DustShape = DustShape {`

- [`JET_NOZZLE_BACK`](dust.rs) — Columns behind the feet a jetpack's nozzles are, on the player's back.
  - Declaration: `pub const JET_NOZZLE_BACK: f64 = 0.12;`

- [`JET_NOZZLE_LIFT`](dust.rs) — Blocks above the feet a jetpack's nozzles are.
  - Declaration: `pub const JET_NOZZLE_LIFT: f64 = 0.1;`
- [`WATER_COLORS`](dust.rs) — Shades of water thrown up by a swimmer: white foam to a pale blue.

- [`KICK_DUST`](dust.rs) — The small puff a running or skidding player kicks up behind its feet.
  - Declaration: `pub const KICK_DUST: DustShape = DustShape {`

- [`BUMP_DUST`](dust.rs) — The puff a bump against a body lets out: a short burst at the point of contact (`feedback.bump_at`), thrown to where the player bounces (`feedback.bump_away`) and a little upwards along their side.
  - Declaration: `pub const BUMP_DUST: DustShape = DustShape {`
- [`SPLASH_MS`](dust.rs) — Real milliseconds a spray of water lasts: longer than dust, because it falls back.
  - Declaration: `pub const SPLASH_MS: f64 = 460.0;`
- [`SPLASH_FULL_SPEED`](dust.rs) — How hard a body has to hit the water for the full crown of [`SPLASH_DUST`]: at this speed.
  - Declaration: `pub const SPLASH_FULL_SPEED: f64 = 0.5;`

### `motion.rs`

#### Functions and methods

- [`transition_player_motion`](motion.rs) — Applies one event to `state` and returns the resulting motion state.
  - Signature: `pub fn transition_player_motion( state: PlayerMotionType, event: PlayerMotionEvent, ) -> PlayerMotionType {`

### `swim.rs`

#### Functions and methods

- [`entering`](swim.rs) — A swim just begun in water with its top at `level`, entered at `sink` blocks per tick (`0` on slipping in from the shore) with the body already `depth` blocks below.
  - Signature: `pub fn entering(level: f64, depth: f64, sink: f64) -> Self {`

- [`next_float`](swim.rs) — One tick of the water holding the body: the buoyancy spring towards [`PLAYER_FLOAT_DEPTH`] plus the water's drag, limited to the surface and to [`PLAYER_PLUNGE_MAX`]. Returns the new sinking speed and the new depth.
  - Signature: `pub fn next_float(sink: f64, depth: f64) -> (f64, f64) {`

- [`is_under`](swim.rs) — Whether a body `depth` blocks under the water's top counts as submerged.
  - Signature: `pub fn is_under(depth: f64) -> bool {`

- [`swim_step`](swim.rs) — Columns per tick a swimmer covers: their cruising speed, the fast one with the run key, cut to [`PLAYER_UNDER_SPEED`] while still below the surface.
  - Signature: `pub fn swim_step(fast: bool, depth: f64) -> f64 {`

- [`splashes`](swim.rs) — Whether going into the water at `sink` blocks per tick raises a splash.
  - Signature: `pub fn splashes(sink: f64) -> bool {`

- [`float_bob`](swim.rs) — How far the swell lifts or lowers a floating body on tick `ticks` of its swim, in blocks added to its depth: nothing while still sinking or rising, the whole sway when floating still and [`PLAYER_BOB_SWIMMING`] of it while swimming.
  - Signature: `pub fn float_bob(ticks: i32, settled: f64, moving: bool) -> f64 {`

- [`float_settle`](swim.rs) — How settled on the surface a body `depth` blocks under the water's top is: `1` right at its float depth.
  - Signature: `pub fn float_settle(depth: f64) -> f64 {`
- [`submersion`](swim.rs) — How far under the water a body `depth` blocks down is, from `0` floating at the surface.
  - Signature: `pub fn submersion(depth: f64) -> f64 {`

#### Constants

- [`PLAYER_SWIM_SPEED`](swim.rs) / [`PLAYER_SWIM_STEP`](swim.rs) — Swimming speed, in columns per second of simulation and per tick: slower than walking.
- [`PLAYER_SWIM_FAST_SPEED`](swim.rs) / [`PLAYER_SWIM_FAST_STEP`](swim.rs) — The same with the run key: a faster crawl, still below running on land.
- [`PLAYER_SWIM_ACCEL`](swim.rs) / [`PLAYER_SWIM_BRAKE`](swim.rs) — Change of speed per tick when starting or letting go in the water: it takes longer to start and glides on release.
- [`PLAYER_FLOAT_DEPTH`](swim.rs) — Blocks the body floats below the water's top when it is resting on the surface.
- [`PLAYER_BUOYANCY`](swim.rs) / [`PLAYER_WATER_DRAG`](swim.rs) — The damped spring of buoyancy: how hard the water pushes per block of offset, and what part of the vertical speed it eats each tick.
- [`PLAYER_PLUNGE_MAX`](swim.rs) — Deepest the body goes under the water's top.
- [`PLAYER_UNDER_DEPTH`](swim.rs) / [`PLAYER_UNDER_SPEED`](swim.rs) — How far below [`PLAYER_FLOAT_DEPTH`] one must go to count as submerged, and what part of their speed they keep then.
- [`PLAYER_SURFACE_DEPTH`](swim.rs) — Blocks the body may rise above the water's top: none.
- [`PLAYER_SWIM_EXIT_CLIMB`](swim.rs) — Blocks higher than the water it is in the player pulls itself out onto: a lunge out.
- [`PLAYER_BOB_TICKS`](swim.rs) / [`PLAYER_BOB_DEPTH`](swim.rs) / [`PLAYER_BOB_SWIMMING`](swim.rs) — The swell that rocks a floating body: how long one rise and fall takes, how many blocks it goes up and down, and what part of that a swimmer feels.
- [`PLAYER_SPLASH_MIN_SPEED`](swim.rs) — Downward speed, in blocks per tick, under which going into the water raises no splash: a swimmer sliding.

#### Types

- [`PlayerSwim`](swim.rs) — The swim in progress: the top of the water, the body's depth, its vertical speed and the ticks spent swimming (which the swell comes from).

### `physics.rs`

The body is the engine's: [`actors`](../../../../../engine/crates/iso-engine-core/src/actors/mod.md) walks, runs, jumps, takes stairs, climbs ledges, bumps and is rescued. Here are its configuration ([`PLAYER`](physics.rs)) and what only Armada has: swimming, the jetpack, gathering and the motion state of its poses.

- [`PLAYER`](physics.rs) — The engine's `WalkerConfig::DEFAULT`, for a body that climbs ledges (`climbs_ledges`) and goes into the water (`wades`). To change how the player feels, override a field here; `engine/docs/CONFIGURATION.md` lists them all.
- [`PlayerState`](physics.rs) — A `Walker` plus `jetpack`, `gathering`, `swim`, `motion`, `splashes` and `splash_impact`. It dereferences to its `Walker`, so `player.x` or `player.feedback` are the body's.
- [`PlayerGround`](physics.rs), [`PlayerObstacle`](physics.rs), [`PlayerClimb`](physics.rs), [`PlayerFeedback`](physics.rs), [`PlayerPosition`](physics.rs), [`PlayerRenderPosition`](physics.rs), [`PlayerJumpPhase`](physics.rs), [`ScreenDirections`](physics.rs), [`PLAYER_FACINGS`](physics.rs) and [`get_player_column`](physics.rs) — The engine's types, under the game's names.

#### Functions

- [`create_player`](physics.rs) / [`find_player_spawn`](physics.rs) — A player standing at a point, and where a new one appears: the nearest column it can stand on within `PLAYER_SPAWN_RADIUS`.
- [`step_player`](physics.rs) — Advances the player a number of fixed steps over a `PlayerGround`.
- [`can_stand_on`](physics.rs) — Whether the player can stand in the middle of a column, coming from a level.
- [`jump_player`](physics.rs) / [`set_player_jump_held`](physics.rs) / [`cancel_player_jump`](physics.rs) — Asks for a jump, holds it longer, and forgets it.
- [`set_player_run`](physics.rs) / [`set_player_jetpack`](physics.rs) — Running and the jetpack, on or off.
- [`set_player_gathering`](physics.rs) — Marks whether the player is gathering (key held over something within reach). While gathering they stand still: it drops the walk and the run, so it is called after setting the walk. On the ground and still, the machine goes to `Gathering` (event `Gather`); any other ground, air or water event takes it out of there.
- [`get_walk_direction`](physics.rs) / [`get_player_facing`](physics.rs) — The way on the ground of the keys pressed, and the facing of the sixteen that fits it.
- [`get_player_render_position`](physics.rs) / [`get_player_jump_phase`](physics.rs) / [`get_player_climb_progress`](physics.rs) / [`is_player_skidding`](physics.rs) — Where and how to draw it. Flying counts as the apex of a jump, and swimming as the ground.
- [`get_climb_rise`](physics.rs) / [`get_climb_advance`](physics.rs) / [`get_stairs_rise`](physics.rs) / [`get_stairs_hop`](physics.rs) — The curves of a climb and of a flight, which the animals and the camera share.

#### Constants

- [`PLAYER_SPEED`](physics.rs), [`PLAYER_STEP`](physics.rs), [`PLAYER_RUN_SPEED`](physics.rs), [`PLAYER_RADIUS`](physics.rs), [`PLAYER_MAX_CLIMB`](physics.rs), [`PLAYER_JUMP_SPEED`](physics.rs), [`PLAYER_GRAVITY`](physics.rs), [`PLAYER_CLIMB_TICKS`](physics.rs) and [`PLAYER_CLIMB_MS`](physics.rs) — Values of [`PLAYER`](physics.rs) that other modules read.
- [`PLAYER_FLY_SPEED`](physics.rs), [`PLAYER_FLY_THRUST`](physics.rs) and [`PLAYER_FLY_MAX_HEIGHT`](physics.rs) — The jetpack: 0.15 blocks per tick at most, 0.04 more each tick, up to 10 blocks over the last ground.
- [`PLAYER_SPAWN_RADIUS`](physics.rs) — Columns around the centre a new player's spawn is searched in: 32.

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `dust.rs`

#### Internal functions

- [`remaining`](dust.rs) — How much of an effect lasting `duration` is left `ms` after it started: `1` → `0`, `0` after.
  - Signature: `fn remaining(ms: f64, duration: f64) -> f64 {`

- [`between`](dust.rs) — `share` of the way from the low to the high end of a range.
  - Signature: `fn between(range: (f64, f64), share: f64) -> f64 {`

### `motion.rs`

#### Internal functions

- [`next_state`](motion.rs) — Finds the next state for `event` in `transitions`, or `None` when the event is not handled.
  - Signature: `fn next_state( transitions: &[(PlayerMotionEvent, PlayerMotionType)], event: PlayerMotionEvent, ) -> Option<PlayerMotionType> {`

#### Internal constants

- [`GROUND`](motion.rs) — Transitions out of every ground state: idle, walking, running, skidding, bumped and gathering.
  - Declaration: `const GROUND: &[(PlayerMotionEvent, PlayerMotionType)] = &[ (PlayerMotionEvent::Walk, PlayerMotionType::Walking), (PlayerMotionEvent::Run, PlayerMotionType::Running), (PlayerMotionEvent::Skid, PlayerMotionType::Skidding), (PlayerMotionEvent::Stop, PlayerMotionType::Idle), (PlayerMotionEvent::Jump, PlayerMotionType::Jumping), (PlayerMotionEvent::Fall, PlayerMotionType::Falling), (PlayerMotionEvent::Climb, PlayerMotionType::Climbing), (PlayerMotionEvent::Swim, PlayerMotionType::Swimming), (PlayerMotionEvent::Sink, PlayerMotionType::Sinking), (PlayerMotionEvent::Bump, PlayerMotionType::Bumped), (PlayerMotionEvent::Gather, PlayerMotionType::Gathering), ];`

- [`AIR`](motion.rs) — Transitions out of the air: jumping, falling or flying.
  - Declaration: `const AIR: &[(PlayerMotionEvent, PlayerMotionType)] = &[ (PlayerMotionEvent::Fall, PlayerMotionType::Falling), (PlayerMotionEvent::Fly, PlayerMotionType::Flying), (PlayerMotionEvent::LandIdle, PlayerMotionType::Idle), (PlayerMotionEvent::LandWalking, PlayerMotionType::Walking), (PlayerMotionEvent::LandRunning, PlayerMotionType::Running), (PlayerMotionEvent::LandSkidding, PlayerMotionType::Skidding), (PlayerMotionEvent::Climb, PlayerMotionType::Climbing), (PlayerMotionEvent::Swim, PlayerMotionType::Swimming), (PlayerMotionEvent::Sink, PlayerMotionType::Sinking), (PlayerMotionEvent::Bump, PlayerMotionType::Bumped), ];`

- [`AIR_JUMP`](motion.rs) — A jump press while already airborne keeps the player jumping or flying.
  - Declaration: `const AIR_JUMP: &[(PlayerMotionEvent, PlayerMotionType)] = &[ (PlayerMotionEvent::Jump, PlayerMotionType::Jumping), ];`

- [`CLIMBING`](motion.rs) — Transitions out of climbing.
  - Declaration: `const CLIMBING: &[(PlayerMotionEvent, PlayerMotionType)] = &[ (PlayerMotionEvent::ClimbTick, PlayerMotionType::Climbing), (PlayerMotionEvent::ClimbDoneIdle, PlayerMotionType::Idle), (PlayerMotionEvent::ClimbDoneWalking, PlayerMotionType::Walking), (PlayerMotionEvent::Swim, PlayerMotionType::Swimming), (PlayerMotionEvent::Sink, PlayerMotionType::Sinking), (PlayerMotionEvent::Bump, PlayerMotionType::Bumped), ];`

### `physics.rs`

- [`PlayerMoves`](physics.rs) — The engine's `Moves` for a player, which borrows the special part of `PlayerState` during a step. `float` is a tick in the water (the spring of `swim.rs`, and the splash on going in), `gait` and `reach` are a swimmer's pace and lunge onto the shore, and `lift` is the jetpack, which takes the presses in the air (`jumps_in_air`).
- [`is_flying`](physics.rs) — Whether the jetpack pushes: key held, and already flying or past the apex of the jump (within `APEX_SLACK`).
- [`event_of`](physics.rs) — The event of the tick that just ended for the machine of `motion.rs`; `ticked` applies it. Stairs count as walking, and being pushed without touching the keys as standing.
- **Bumps.** What the player runs into throws them back; while it lasts, on the ground, the state is `Bumped`. `feedback.bumps`, `bump_impact`, `bump_at`, `bump_level` and `bump_away` tell the client when, how hard and where: the `BUMP_DUST` dust comes from there. Animals are not displaced: their step goes from tile to tile along their way and pushing them would break the route.
