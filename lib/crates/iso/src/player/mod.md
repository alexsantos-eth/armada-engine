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

- [`new`](dust.rs) — The stream of `seed`, which is the count of puffs raised so far.
  - Signature: `pub fn new(seed: u64) -> Self {`

- [`roll`](dust.rs) — The next number of the stream, in `[0, 1)`. SplitMix64, as `terrain::noise` hashes.
  - Signature: `pub fn roll(&mut self) -> f64 {`

- [`get_dust_voxels`](dust.rs) — The voxels of a puff of dust of `shape`, scattered by the stream of `seed`.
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

- [`is_swimmable`](swim.rs) — Whether a column of that material is water to swim in. Every water column is: water has no bottom to wade on, so there is no shallow part.
  - Signature: `pub fn is_swimmable(surface: crate::terrain::TerrainMaterial) -> bool {`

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

#### Functions and methods

- [`get_climb_rise`](physics.rs) — Share of its rise a climb's feet have risen at `progress` (0–1).
  - Signature: `pub fn get_climb_rise(progress: f64) -> f64 {`

- [`get_climb_advance`](physics.rs) — Share of the way from `from` to `to` a climb has gone at `progress` (0–1).
  - Signature: `pub fn get_climb_advance(progress: f64) -> f64 {`

- [`get_climb_shares`](physics.rs) — Share of its rise and share of its advance a climb has covered at `progress` (0–1). Over a ledge the player hauls up first and moves across after; a stair advances at a steady pace and rises from tread to tread (`get_stairs_rise`), which is what makes it look like taking the steps.
  - Signature: `pub fn get_climb_shares(stairs: bool, progress: f64) -> (f64, f64) {`

- [`get_stairs_rise`](physics.rs) — Share of its rise a stair has covered at `progress` (0–1): from tread to tread, lifting the foot to each step and resting on it, instead of sliding up a ramp. Negative rises, the descents, take their treads the same way.
  - Signature: `pub fn get_stairs_rise(progress: f64) -> f64 {`

- [`get_stairs_hop`](physics.rs) — Blocks the player's body is above the tread under their feet at `progress` (0–1) of a stair: a little hop to each step, nothing on landing on one.
  - Signature: `pub fn get_stairs_hop(progress: f64) -> f64 {`

- [`get_stairs_align`](physics.rs) — Share of the sideways correction towards the stairs' centre line the flight has walked at `progress` (0–1): the first stretch of the stairs, with the same easing as a tread. From there on, the rest of the flight goes down the middle.
  - Signature: `pub fn get_stairs_align(progress: f64) -> f64 {`

- [`flight_shove`](physics.rs) — The push the game gives a player standing still on a flight and floating above the treads: a velocity along the downward axis, one step's distance per tick, or `None` when walking, in the air, with a flight in progress, or standing on the last tread level with the top. It slides them off the flight and the engine resolves the drop to the foot as a fall.
  - Signature: `fn flight_shove<G: PlayerGround>(player: &PlayerState, ground: &G) -> Option<GridPoint> {`

- [`blocked_side`](physics.rs) — Side of the square that blocks the column: `0.0` when it can be walked on, its `collision_at` otherwise (`1.0` when it declares none).
  - Signature: `pub fn blocked_side(&self, _x: f64, _y: f64) -> f64 {`

- [`centre_on`](physics.rs) — Centre of the square it blocks, reported on column `(x, y)`: its own `centre` when it moves (a character passing by), the column's when not.
  - Signature: `pub fn centre_on(&self, x: i32, y: i32) -> GridPoint {`

- [`get_player_column`](physics.rs) — Column the ground point `point` belongs to.
  - Signature: `pub fn get_player_column(point: GridPoint) -> WorldCoord {`

- [`can_stand_on`](physics.rs) — Whether the player can stand on the centre of column `(x, y)` coming from `from_elevation`.
  - Signature: `pub fn can_stand_on<G: PlayerGround>(ground: &G, x: i32, y: i32, from_elevation: f64) -> bool {`

- [`find_player_spawn`](physics.rs) — Looks for the initial standing position around `centre`, exploring in a spiral up to `PLAYER_SPAWN_RADIUS`.
  - Signature: `pub fn find_player_spawn<G: PlayerGround>(ground: &G, centre: GridPoint) -> PlayerPosition {`

- [`create_player`](physics.rs) — Creates the `PlayerState` standing at `at` with the default values.
  - Signature: `pub fn create_player<G: PlayerGround>(ground: &G, at: GridPoint) -> PlayerState {`

- [`get_walk_direction`](physics.rs) — Normalised direction of movement from the input: `x = across + up`, `y = up − across`; `0` on both axes without input.
  - Signature: `pub fn get_walk_direction(directions: &ScreenDirections) -> GridPoint {`

- [`get_player_facing`](physics.rs) — Facing (0..`PLAYER_FACINGS`−1) derived from `walk`; `None` when still.
  - Signature: `pub fn get_player_facing(walk: GridPoint) -> Option<usize> {`

- [`set_player_jetpack`](physics.rs) — Turns the jetpack on or off.
  - Signature: `pub fn set_player_jetpack(player: &mut PlayerState, jetpack: bool) {`
- [`set_player_gathering`](physics.rs) — Marks whether the player is gathering (key held over something within reach). While gathering they stand still: it drops the walk and the run, so it is called after setting the walk. On the ground and still, the machine goes to `Gathering` (event `Gather`); any other ground, air or water event takes it out of there.
  - Signature: `pub fn set_player_gathering(player: &mut PlayerState, gathering: bool) {`

- [`set_player_run`](physics.rs) — Turns running on or off.
  - Signature: `pub fn set_player_run(player: &mut PlayerState, running: bool) {`

- [`is_player_skidding`](physics.rs) — Whether they slide with leftover speed and zero walking input (`walk` ≈ 0, `velocity` ≠ 0).
  - Signature: `pub fn is_player_skidding(player: &PlayerState) -> bool {`

- [`jump_player`](physics.rs) — Starts the jump when possible (buffer/coyote or valid obstacle); otherwise rejects it with the reason.
  - Signature: `pub fn jump_player(player: &mut PlayerState) {`

- [`set_player_jump_held`](physics.rs) — Sets whether the jump key is held (variable jump).
  - Signature: `pub fn set_player_jump_held(player: &mut PlayerState, held: bool) {`

- [`cancel_player_jump`](physics.rs) — Cuts the rise of the jump in progress (the key was released).
  - Signature: `pub fn cancel_player_jump(player: &mut PlayerState) {`

- [`step_player`](physics.rs) — Advances the player's simulation `ticks` fixed steps over `ground`.
  - Signature: `pub fn step_player<G: PlayerGround>(player: &mut PlayerState, ground: &mut G, ticks: u32) {`

- [`get_player_jump_phase`](physics.rs) — Phase of the jump for the animation; on the ground (or swimming) it answers `Ground`.
  - Signature: `pub fn get_player_jump_phase(player: &PlayerState) -> PlayerJumpPhase {`

- [`get_player_climb_progress`](physics.rs) — How much of a climb over a ledge the player has covered, for the climbing poses. A stair is walked up, so it reports nothing and the view goes on walking.
  - Signature: `pub fn get_player_climb_progress(player: &PlayerState, alpha: f64) -> Option<f64> {`

- [`get_player_render_position`](physics.rs) — The player's render position: cubic Hermite interpolation between the position at the start of the tick (`previous`, with its speeds) and the current one, with tangents equal to the horizontal and vertical speed at each tick boundary; it is C1 at each boundary and reproduces arcs of constant acceleration (a jump) exactly.
  - Signature: `pub fn get_player_render_position(player: &PlayerState, alpha: f64) -> PlayerRenderPosition {`

- [`get_player_cells`](physics.rs) — The rectangle of tiles the body centred at `point` takes.
  - Signature: `pub fn get_player_cells(point: GridPoint) -> crate::grid::WorldRect {`

#### Constants

- [`PLAYER_SPEED`](physics.rs) — Walking speed of the player, in columns per second of simulation.
  - Declaration: `pub const PLAYER_SPEED: f64 = 3.0;`

- [`PLAYER_STEP`](physics.rs) — Maximum horizontal columns a walking player moves in one tick.
  - Declaration: `pub const PLAYER_STEP: f64 = PLAYER_SPEED / TICKS_PER_SECOND as f64;`

- [`PLAYER_RUN_SPEED`](physics.rs) — Running speed of the player, in columns per second of simulation.
  - Declaration: `pub const PLAYER_RUN_SPEED: f64 = 5.0;`

- [`PLAYER_RUN_STEP`](physics.rs) — Maximum horizontal columns a running player moves in one tick.
  - Declaration: `pub const PLAYER_RUN_STEP: f64 = PLAYER_RUN_SPEED / TICKS_PER_SECOND as f64;`

- [`PLAYER_GROUND_ACCEL`](physics.rs) — Horizontal velocity change per tick while starting or redirecting on land.
  - Declaration: `pub const PLAYER_GROUND_ACCEL: f64 = 0.05;`

- [`PLAYER_GROUND_BRAKE`](physics.rs) — Horizontal velocity removed per tick when releasing movement on land.
  - Declaration: `pub const PLAYER_GROUND_BRAKE: f64 = 0.03;`

- [`PLAYER_AIR_ACCEL`](physics.rs) — Horizontal velocity change per tick while steering in the air.
  - Declaration: `pub const PLAYER_AIR_ACCEL: f64 = 0.04;`

- [`PLAYER_AIR_BRAKE`](physics.rs) — Horizontal velocity removed per tick when releasing movement in the air.
  - Declaration: `pub const PLAYER_AIR_BRAKE: f64 = 0.025;`

- [`PLAYER_CORNER_NUDGE`](physics.rs) — Maximum sideways displacement used to clear a small corner.
  - Declaration: `pub const PLAYER_CORNER_NUDGE: f64 = 0.04;`

- [`PLAYER_BUMP_RESTITUTION`](physics.rs) — Share of the speed it walked into a body with that the player is thrown back with.
  - Declaration: `pub const PLAYER_BUMP_RESTITUTION: f64 = 0.9;`

- [`PLAYER_BUMP_MIN_IMPACT`](physics.rs) — Minimum bump speed, in columns per tick, that bounces the player: above one tick of ground acceleration, so leaning on a body from a standstill never bounces.
  - Declaration: `pub const PLAYER_BUMP_MIN_IMPACT: f64 = PLAYER_GROUND_ACCEL * 1.2;`

- [`PLAYER_BUMP_DECAY`](physics.rs) — Share of the push back that survives each tick: half, so it dies within three or four.
  - Declaration: `pub const PLAYER_BUMP_DECAY: f64 = 0.5;`

- [`PLAYER_BUMP_REST`](physics.rs) — Push back, in columns per tick, below which it is over.
  - Declaration: `pub const PLAYER_BUMP_REST: f64 = 0.01;`

- [`PLAYER_EMBED_MAX_PUSH`](physics.rs) — Hardest push, in columns per tick, a body the player ends up inside throws it out with.
  - Declaration: `pub const PLAYER_EMBED_MAX_PUSH: f64 = 0.3;`

- [`PLAYER_BUMP_COOLDOWN_TICKS`](physics.rs) — Ticks after a bump during which another body only stops the player, as before bumps.
  - Declaration: `pub const PLAYER_BUMP_COOLDOWN_TICKS: i32 = 12;`

- [`PLAYER_RADIUS`](physics.rs) — Half the side of the square the player's feet take on the ground.
  - Declaration: `pub const PLAYER_RADIUS: f64 = 0.2;`

- [`PLAYER_BODY_HEIGHT`](physics.rs) — Vertical extent of the player's collision body above its feet, in blocks.
  - Declaration: `pub const PLAYER_BODY_HEIGHT: f64 = 0.6;`

- [`PLAYER_RESCUE_DROP`](physics.rs) — Distance below the last stable surface at which a fall is rescued.
  - Declaration: `pub const PLAYER_RESCUE_DROP: f64 = 2.0;`

- [`PLAYER_MAX_CLIMB`](physics.rs) — Most blocks the player climbs up or down from one column to the next.
  - Declaration: `pub const PLAYER_MAX_CLIMB: f64 = 1.0;`

- [`PLAYER_JUMP_HEIGHT`](physics.rs) — Blocks the player's feet rise at the top of a jump.
  - Declaration: `pub const PLAYER_JUMP_HEIGHT: f64 = 0.85;`

- [`PLAYER_JUMP_TICKS`](physics.rs) — Ticks a jump lasts on flat ground, from take-off to landing.
  - Declaration: `pub const PLAYER_JUMP_TICKS: i32 = 10;`

- [`PLAYER_JUMP_BUFFER_TICKS`](physics.rs) — Ticks for which a jump press can wait for landing.
  - Declaration: `pub const PLAYER_JUMP_BUFFER_TICKS: i32 = 2;`

- [`PLAYER_BOXED_RESCUE_TICKS`](physics.rs) — Ticks boxed in on the ground while trying to walk after which the player is put back where it jumped.
  - Declaration: `pub const PLAYER_BOXED_RESCUE_TICKS: i32 = 30;`

- [`PLAYER_COYOTE_TICKS`](physics.rs) — Ticks for which jumping remains possible after leaving a ledge.
  - Declaration: `pub const PLAYER_COYOTE_TICKS: i32 = 2;`

- [`PLAYER_AIR_JUMPS`](physics.rs) — Jumps the player can take in the air before it lands.
  - Declaration: `pub const PLAYER_AIR_JUMPS: i32 = 1;`

- [`PLAYER_JUMP_SPEED`](physics.rs) — Blocks per tick the feet rise at take-off.
  - Declaration: `pub const PLAYER_JUMP_SPEED: f64 = (4.0 * PLAYER_JUMP_HEIGHT) / PLAYER_JUMP_TICKS as f64;`

- [`PLAYER_JUMP_CUT_SPEED`](physics.rs) — Upward speed retained when a jump key is released.
  - Declaration: `pub const PLAYER_JUMP_CUT_SPEED: f64 = PLAYER_JUMP_SPEED * 0.6;`

- [`PLAYER_MAX_FALL_SPEED`](physics.rs) — Fastest downward speed in blocks per simulation tick.
  - Declaration: `pub const PLAYER_MAX_FALL_SPEED: f64 = 0.6;`

- [`PLAYER_GRAVITY`](physics.rs) — Blocks per tick its feet's upward speed drops each tick in the air.
  - Declaration: `pub const PLAYER_GRAVITY: f64 = (8.0 * PLAYER_JUMP_HEIGHT) / ((PLAYER_JUMP_TICKS as f64) * (PLAYER_JUMP_TICKS as f64));`

- [`PLAYER_STEP_HEIGHT`](physics.rs) — Blocks a top may stand above the player's feet and still be stepped onto in one tick.
  - Declaration: `pub const PLAYER_STEP_HEIGHT: f64 = 0.25;`

- [`PLAYER_CLIMB_TICKS`](physics.rs) — Ticks a climb of one block lasts.
  - Declaration: `pub const PLAYER_CLIMB_TICKS: i32 = 12;`

- [`PLAYER_CLIMB_MS`](physics.rs) — Real milliseconds a climb of one block lasts.
  - Declaration: `pub const PLAYER_CLIMB_MS: f64 = (PLAYER_CLIMB_TICKS as f64 * 1000.0) / TICKS_PER_SECOND as f64;`

- [`PLAYER_CLIMB_RISE_SHARE`](physics.rs) — Share of a climb its feet take to rise to the top.
  - Declaration: `pub const PLAYER_CLIMB_RISE_SHARE: f64 = 0.7;`

- [`PLAYER_CLIMB_REACH`](physics.rs) — Columns past where it reaches the higher top the player walks on during a climb.
  - Declaration: `pub const PLAYER_CLIMB_REACH: f64 = 0.25;`

- [`PLAYER_STAIRS_TICKS`](physics.rs) — Ticks a flight of stairs of one block lasts: it is walked up, not pulled up.
  - Declaration: `pub const PLAYER_STAIRS_TICKS: i32 = 16;`

- [`PLAYER_STAIRS_REACH`](physics.rs) — Columns of the stairs block the player has crossed on reaching the top, measured from the edge they came in by: they cross almost the whole block. When the entity on the next block closes the way, the flight ends at the furthest point whose body fits without overlapping it (`farthest_clear_point`), not back at the foot.
  - Declaration: `pub const PLAYER_STAIRS_REACH: f64 = 0.95;`

- [`PLAYER_STAIRS_DESCENT_SHARE`](physics.rs) — Share of a stair's top face the player crosses from its upper edge before starting down the steps: the last stretch of flat top they stand on.
  - Declaration: `pub const PLAYER_STAIRS_DESCENT_SHARE: f64 = 0.2;`

- [`PLAYER_STAIRS_STEPS`](physics.rs) — Treads a flight of stairs is taken in, one step of the artwork each.
  - Declaration: `pub const PLAYER_STAIRS_STEPS: i32 = 4;`

- [`PLAYER_STAIRS_LIFT_SHARE`](physics.rs) — Share of a tread's time the player spends moving onto it; the rest it stands on it.
  - Declaration: `pub const PLAYER_STAIRS_LIFT_SHARE: f64 = 0.6;`

- [`PLAYER_STAIRS_HOP`](physics.rs) — Blocks the player's body pops over the tread as it hops onto the next one.
  - Declaration: `pub const PLAYER_STAIRS_HOP: f64 = 0.08;`

- [`PLAYER_STAIRS_ALIGN_SHARE`](physics.rs) — Share of the flight over which the sideways correction towards the stairs' centre line is walked, from the start; the rest of the flight goes down the middle.
  - Declaration: `pub const PLAYER_STAIRS_ALIGN_SHARE: f64 = 0.4;`

- [`PLAYER_FLY_SPEED`](physics.rs) — Blocks per tick a flying player's feet rise at most.
  - Declaration: `pub const PLAYER_FLY_SPEED: f64 = 0.15;`

- [`PLAYER_FLY_THRUST`](physics.rs) — Blocks per tick its jetpack speeds a flying player's feet up by each tick.
  - Declaration: `pub const PLAYER_FLY_THRUST: f64 = 0.04;`

- [`PLAYER_FLY_MAX_HEIGHT`](physics.rs) — Highest a flying player's feet go above the last land it stood on.
  - Declaration: `pub const PLAYER_FLY_MAX_HEIGHT: f64 = 10.0;`

- [`PLAYER_LANDING_TICKS`](physics.rs) — Ticks the player shows its landing pose after it lands.
  - Declaration: `pub const PLAYER_LANDING_TICKS: i32 = 3;`

- [`PLAYER_TAKEOFF_TICKS`](physics.rs) — Ticks after a take-off it shows its take-off pose.
  - Declaration: `pub const PLAYER_TAKEOFF_TICKS: i32 = 2;`

- [`PLAYER_APEX_SPEED`](physics.rs) — Vertical speed under which a jump is at its apex.
  - Declaration: `pub const PLAYER_APEX_SPEED: f64 = PLAYER_GRAVITY;`

- [`PLAYER_FACINGS`](physics.rs) — The facings the player is drawn in: the sixteen points of the compass.
  - Declaration: `pub const PLAYER_FACINGS: [&str; 16] = [ "east", "east-north-east", "north-east", "north-north-east", "north", "north-north-west", "north-west", "west-north-west", "west", "west-south-west", "south-west", "south-south-west", "south", "south-south-east", "south-east", "east-south-east", ];`

- [`PLAYER_SPAWN_RADIUS`](physics.rs) — Columns around the centre a new player's spawn is searched in.
  - Declaration: `pub const PLAYER_SPAWN_RADIUS: i32 = 32;`
- [`PLAYER_ICE_GRIP`](physics.rs) — How much of the ground's grip (acceleration and braking) is left on ice.
  - Declaration: `pub const PLAYER_ICE_GRIP: f64 = 0.2;`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

**Bouncing off bodies.** When `step_once` finds no possible movement (neither the diagonal, nor the axis ones, nor the corner push) and what stops the step is an occupant (a placed entity or an NPC's body, never the terrain), `bump_away` gives the direction player − obstacle and `bump` loads `PlayerState::knockback` with the component of the velocity that went against it. That push lives apart from `velocity`: `push_player` applies it right after `step_once` in the very tick of the bump and halves it each tick, so the recoil lasts 3–4 ticks. While it lasts, input does not accelerate (`velocity` stays at zero) and the movement machine is in `Bumped` (event `Bump`, only with the feet on the ground; in the air or in the water the push moves but the state is still the jump's or the swim's). `bump_cooldown` prevents a second bounce for `PLAYER_BUMP_COOLDOWN_TICKS`, and `PLAYER_BUMP_MIN_IMPACT` keeps leaning from standing from ever bouncing. **Inside a body.** When the player falls on an entity or an NPC, or an NPC walks into them, `support_at` used to give no ground, the player went through the terrain and the rescue took them back to `last_safe`. Now `step_air` lands on the ground under the body (`ground_under`, without touching `last_safe`) and each tick `eject_player` checks with `embedded_away` whether the player's body is inside another; if so, it throws them out with the same damped push as the bounce, in the direction player − obstacle. The gait only counts as walking what their own velocity moved (or a stair), so being pushed without touching the keys ends in `Idle`. `feedback.bumps`, `bump_impact`, `bump_at`, `bump_level` and `bump_away` tell the client when, how hard and where the hit was: the `BUMP_DUST` dust comes from there, and they are there for a sound or a shake. NPCs are not displaced: their step goes from tile to tile along their way and pushing them would break the route.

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

#### Internal functions

- [`harmonic`](physics.rs) — Easing `(1 − cos(π t)) / 2` over `[0, 1]` (sideways correction of the stair flight).
  - Signature: `fn harmonic(t: f64) -> f64 {`

- [`column_at`](physics.rs) — The terrain column at `(x, y)`; `None` when not available (method of the `PlayerGround` trait).
  - Signature: `fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn>;`

- [`occupancy_at`](physics.rs) — Obstacles touching the column `(x, y)`.
  - Signature: `fn occupancy_at(&self, x: i32, y: i32) -> Vec<PlayerObstacle>;`

- [`chunk_has`](physics.rs) — Whether the chunk of `(x, y)` is loaded; `true` by default (`PlayerGround` trait).
  - Signature: `fn chunk_has(&self, _coord: ChunkCoord) -> bool {`

- [`load_around`](physics.rs) — Hook to load/prefetch around `point`; empty by default.
  - Signature: `fn load_around(&mut self, _point: GridPoint) {} } /// Column the ground point `point` belongs to. pub fn get_player_column(point: GridPoint) -> WorldCoord {`

- [`is_steppable`](physics.rs) — Whether the player can move onto the column `(x, y)` from `from_elevation`.
  - Signature: `fn is_steppable<G: PlayerGround>(ground: &G, x: i32, y: i32, from_elevation: f64) -> bool {`

- [`clears_standing_body`](physics.rs) — Whether `occ` (an obstacle) does not reach the body standing on the column.
  - Signature: `fn clears_standing_body(occ: &PlayerObstacle, column: &TerrainColumn) -> bool {`

- [`support_at`](physics.rs) — The column that supports the point `point` (its top at its height or below), or `None`.
  - Signature: `fn support_at<G: PlayerGround>(ground: &G, point: GridPoint) -> Option<TerrainColumn> {`

- [`fits_in_air`](physics.rs) — Whether the body fits in the air at `point` without overlapping obstacles.
  - Signature: `fn fits_in_air<G: PlayerGround>(ground: &G, point: GridPoint, feet: f64) -> bool {`

- [`can_leave_edge`](physics.rs) — Whether the edge of the column `(x, y)` can be left (it counts as a fall; water is an edge too).
  - Signature: `fn can_leave_edge<G: PlayerGround>(ground: &G, point: GridPoint, feet: f64) -> bool {`

- [`block_reason_at`](physics.rs) — Why the body cannot be at `point`, or `None` when it is free.
  - Signature: `fn block_reason_at<G: PlayerGround>( ground: &G, point: GridPoint, elevation: f64, feet: f64, airborne: bool, ) -> Option<PlayerBlockReason> {`

- [`farthest_clear_point`](physics.rs) — The furthest point of the segment `[near, far]` whose tile the body takes without overlapping anything. The end of a stair closed by an entity uses it: the flight ends as far as possible inside the block, never back at the foot.
  - Signature: `fn farthest_clear_point<G: PlayerGround>( ground: &G, near: GridPoint, far: GridPoint, elevation: f64, reach: f64, ) -> GridPoint {`

- [`fits_at`](physics.rs) — Whether the body fits standing at `point`, using `from_elevation` as the height reference.
  - Signature: `fn fits_at<G: PlayerGround>(ground: &G, point: GridPoint, from_elevation: f64) -> bool {`

- [`elevation_at`](physics.rs) — Height of the ground under `point` (the top of its column).
  - Signature: `fn elevation_at<G: PlayerGround>(ground: &G, point: GridPoint) -> f64 {`

- [`approach_velocity`](physics.rs) — Brings `current` closer to `desired` at the pace `rate` (acceleration or braking), axis by axis.
  - Signature: `fn approach_velocity(current: GridPoint, desired: GridPoint, rate: f64) -> GridPoint {`

- [`is_faster_than_walk`](physics.rs) — Whether the current speed is above walking speed.
  - Signature: `fn is_faster_than_walk(player: &PlayerState) -> bool {`

- [`is_sliding`](physics.rs) — Whether it keeps leftover speed without walking drive (skid).
  - Signature: `fn is_sliding(player: &PlayerState) -> bool {`

- [`get_gait`](physics.rs) — The cadence of the walk cycle by state: `IDLE`/`WALKING`/`RUNNING`/`SKIDDING`.
  - Signature: `fn get_gait(player: &PlayerState, moved: bool) -> &'static str {`

- [`get_motion_event`](physics.rs) — The event that results from the state and the conditions (jump, fall, water, landing, …).
  - Signature: `fn get_motion_event(player: &PlayerState, flying: bool) -> PlayerMotionEvent {`

- [`update_motion`](physics.rs) — Applies the movement machine with this tick's event.
  - Signature: `fn update_motion(player: &mut PlayerState, flying: bool) {`

- [`take_off`](physics.rs) — Carries out a jump or air jump and starts the rise (`PLAYER_JUMP_SPEED`).
  - Signature: `fn take_off(player: &mut PlayerState, air: bool) {`

- [`reject_jump`](physics.rs) — Records the rejection of the jump with its reason (counter and `rejected`).
  - Signature: `fn reject_jump(player: &mut PlayerState, reason: PlayerBlockReason) {`

- [`land`](physics.rs) — Lands: counters, `PLAYER_LANDING_TICKS` and refilled air jumps.
  - Signature: `fn land(player: &mut PlayerState) {`

- [`accelerate_player`](physics.rs) — Integrates horizontal acceleration/braking and the tick's gravity/vertical motion.
  - Signature: `fn accelerate_player(player: &mut PlayerState) {`

- [`obstacle_stops`](physics.rs) — Whether an occupant of column `at` stops a body going to `point`: its square takes part of the body there, more than from `from` (an overlap can be left, never deepened), and it is in the way (on the ground, when not standing on it; in the air, when the feet do not clear it). `block_reason_at` and `bump_away` share it.
  - Signature: `fn obstacle_stops( occ: &PlayerObstacle, at: (i32, i32), column: Option<TerrainColumn>, point: GridPoint, from: Option<GridPoint>, feet: f64, airborne: bool, ) -> bool {`

- [`bump_away`](physics.rs) — Unit vector to get out of the bodies that stop the way from `from` to `to`: from their centres to the player's (the direction player − obstacle). `None` when the terrain or nothing stops it.
  - Signature: `fn bump_away<G: PlayerGround>( ground: &G, from: GridPoint, to: GridPoint, feet: f64, airborne: bool, ) -> Option<GridPoint> {`

- [`bump`](physics.rs) — Bounces the player off the body they were running into at `velocity`: `knockback` = `away` × bump component × `PLAYER_BUMP_RESTITUTION`, sets the cooldown and counts the hit in `feedback`. A brush under `PLAYER_BUMP_MIN_IMPACT` or within the cooldown only slows.
  - Signature: `fn bump(player: &mut PlayerState, away: GridPoint, velocity: GridPoint) {`

- [`record_bump`](physics.rs) — Counts a bounce in `feedback` and notes where it struck: `bump_at` (the edge of the player's body facing what they hit), `bump_level` (level of the feet) and `bump_away`, for the dust the client raises there.
  - Signature: `fn record_bump(player: &mut PlayerState, away: GridPoint) {`

- [`embedded_away`](physics.rs) — When the player's body is inside other bodies at `point` with the feet at `feet`: unit vector from their centres to the player's and distance to get out of the shallowest one. `None` when inside none.
  - Signature: `fn embedded_away<G: PlayerGround>( ground: &G, point: GridPoint, feet: f64, ) -> Option<(GridPoint, f64)> {`

- [`eject_player`](physics.rs) — Drives the player out of the body they are inside with a push that, as it decays, is enough to leave them free (limit `PLAYER_EMBED_MAX_PUSH`). It counts as a bounce in `feedback`.
  - Signature: `fn eject_player<G: PlayerGround>(player: &mut PlayerState, ground: &G) {`

- [`ground_under`](physics.rs) — The ground under `point` for a body that cannot stand there only because another body takes the place: its column, unless it is water or missing. `step_air` lands on it so as not to go through the terrain, but does not keep it as `last_safe`.
  - Signature: `fn ground_under<G: PlayerGround>(ground: &G, point: GridPoint) -> Option<TerrainColumn> {`

- [`is_knocked_back`](physics.rs) — Whether the player still has push left from a bounce.
  - Signature: `fn is_knocked_back(player: &PlayerState) -> bool {`

- [`push_player`](physics.rs) — Moves the player one tick of their push and decays it (`PLAYER_BUMP_DECAY`). It slides along what it meets, dies against what it cannot slide along, and never climbs a block or starts a stair, though it can throw them off an edge.
  - Signature: `fn push_player<G: PlayerGround>(player: &mut PlayerState, ground: &G) {`

- [`may_step_onto`](physics.rs) — Whether the walking player with their feet at `feet` can move from `from` to `to`. A stair is only entered along its axis: by the foot to go up and by the downward edge to go down; from any other tile, at any height including the top, it is a wall that stops the body like any block (the overlap cannot grow on any axis).
  - Signature: `fn may_step_onto<G: PlayerGround>(ground: &G, from: GridPoint, to: GridPoint, feet: f64) -> bool {`

- [`step_once`](physics.rs) — A whole simulation tick over `ground`: intent, gravity, collisions, movement and state.
  - Signature: `fn step_once<G: PlayerGround>( player: &mut PlayerState, ground: &G, diagnose: bool, ) -> Option<PlayerBlockReason> {`

- [`step_air`](physics.rs) — A tick in the air: flight, gravity, hitting a ceiling and landing.
  - Signature: `fn step_air<G: PlayerGround>( player: &mut PlayerState, ground: &G, flying: bool, ) -> Option<&'static str> {`

- [`ceiling_at`](physics.rs) — Height of the ceiling over `point` (head bump), or `None` when there is none.
  - Signature: `fn ceiling_at<G: PlayerGround>( ground: &G, point: GridPoint, head: f64, next_head: f64, ) -> Option<f64> {`

- [`is_boxed_in`](physics.rs) — Whether none of the eight columns around the player's own can be walked, dropped or swum onto.
  - Signature: `fn is_boxed_in<G: PlayerGround>(player: &PlayerState, ground: &G) -> bool {`

- [`rescue_boxed_in`](physics.rs) — Puts a player that stays boxed in on the ground, trying to walk, back where it last jumped from.
  - Signature: `fn rescue_boxed_in<G: PlayerGround>(player: &mut PlayerState, ground: &G) -> bool {`

- [`is_flying`](physics.rs) — Whether the jetpack is on (flight).
  - Signature: `fn is_flying(player: &PlayerState) -> bool {`

#### Internal constants

- [`LANDING`](physics.rs) — Tolerance `ε` to compare `f64` heights on landing.
  - Declaration: `const LANDING: f64 = 1e-9;`
