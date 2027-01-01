# Player

This client domain shows the player and their visual effects using the state and physics of `iso::player`. It turns domain state into sprites, facing, interpolation and visible Macroquad effects.

It must treat the `iso` crate as the authority on movement and collisions. Presentation decisions can change here without altering the player's simulation or serialisation.

It implements no physics, changes no input rules and persists no playable state. It is a visual adaptation of the player domain.

The player's body is drawn with two presentation leans, both damped springs over `BodyMotion`: on the ground **it leans towards where it advances** (a deformation over the line it treads, feet pinned), and in the air with the jetpack **the whole body rolls** towards where it flies, turning on its centre (`ROLL_PIVOT`) with a slower, floating spring. Both are fed by the speed and the acceleration per tick, not by the key pressed, so starting, braking and skidding show in the body. Only the **sideways** drift on screen leans: going towards the camera or away from it leans nothing. When it stops leaning, the sprite is drawn as a straight rectangle again (`SpriteDraw::whole`/`shaded`); leaning or turned, it goes through `SpriteDraw::leaning`, which draws it in its quadrilateral. Neither the shadow on the ground nor the reflection in the water follow the lean.

The shadow of the player is the engine's `push_silhouette_shadow`; loose pieces and the still figure get its `round_shadow`.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `dust_view.rs`

#### Functions and methods

- [`new`](dust_view.rs) — Builds a new instance with the initial values given by the parameters.
  - Signature: `pub fn new() -> Self {`

- [`live`](dust_view.rs) — How many puffs are still rising, for the heads-up display and the tests.
  - Signature: `pub fn live(&self) -> usize {`

- [`offset`](dust_view.rs), [`colours`](dust_view.rs) — The faces of a cube taken to a point, and its three tones; [`combat::lumps`](../combat/mod.md) shares them.

- [`chip`](dust_view.rs) — Raises a burst of chips of a blow where the hands land, thrown by `kick`; the bursts live in their own group of `CHIP_PUFFS` slots, reused in turn.
  - Signature: `pub fn chip( &mut self, shape: DustShape, at: DustGround, kick: GridPoint, top_at: &impl Fn(i32, i32) -> Option<f64>, ) {`
- [`react`](dust_view.rs) — Notices what the player has done since the last frame and raises the dust for it: a puff at a take-off.
  - Signature: `pub fn react( &mut self, player: &PlayerState, at: DustGround, top_at: &impl Fn(i32, i32) -> Option<f64>, ) {`

- [`advance`](dust_view.rs) — Ages each live puff by `elapsed_ms` of real time, ending those whose life is over.
  - Signature: `pub fn advance(&mut self, elapsed_ms: f64) {`

- [`collect`](dust_view.rs) — Queues every live cube of dust into `draws`, each at the depth it took when its puff rose and at the place.
  - Signature: `pub fn collect(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>) {`

#### Constants

- [`DUST_TOP`](dust_view.rs) — The colours of a voxel of dust, nearly white: its lit top, its left side and its right side.
  - Declaration: `pub const DUST_TOP: u32 = 0xfbf9f4;`

- [`DUST_LEFT`](dust_view.rs) — Picks the horizontal offset of the dust to the player's left.
  - Declaration: `pub const DUST_LEFT: u32 = 0xe6e2d8;`

- [`DUST_RIGHT`](dust_view.rs) — Picks the horizontal offset of the dust to the player's right.
  - Declaration: `pub const DUST_RIGHT: u32 = 0xcfcabd;`

- [`DUST_BEHIND_LAYER`](dust_view.rs) — The layer the dust drawn behind what stands on its column goes in.
  - Declaration: `pub const DUST_BEHIND_LAYER: i32 = crate::lighting::shadow_view::GROUND_SHADOW_LAYER;`

- [`DUST_FRONT_DEPTH`](dust_view.rs) — Depth added to a cube of dust in front of the feet.
  - Declaration: `pub const DUST_FRONT_DEPTH: f64 = 0.00001;`

- [`RUN_DUST_EVERY`](dust_view.rs) — Columns a running player covers between two puffs of dust.
  - Declaration: `pub const RUN_DUST_EVERY: f64 = 0.7;`

- [`SKID_DUST_EVERY`](dust_view.rs) — Columns a skidding player slides between two puffs: more often than running, because a skid is shorter.
  - Declaration: `pub const SKID_DUST_EVERY: f64 = 0.2;`

- [`RUN_PUFFS`](dust_view.rs) — Puffs of running or skidding dust alive at once, reused in turn. A swimmer's wake uses those same puffs.
  - Declaration: `pub const RUN_PUFFS: usize = 6;`

- [`SWIM_WAKE_EVERY`](dust_view.rs) — Columns a swimmer covers between two pairs of crests of their wake: more often than a run's dust, because water closes behind.
  - Declaration: `pub const SWIM_WAKE_EVERY: f64 = 0.4;`

- [`SWIM_WAKE_SPREAD`](dust_view.rs) — How far out from straight behind the swimmer each arm of its wake runs, in radians.
  - Declaration: `pub const SWIM_WAKE_SPREAD: f64 = 0.62;`

- [`SWIM_WAKE_BEHIND`](dust_view.rs) — Columns behind the swimmer the crests of its wake rise, so the water closes behind the body instead.
  - Declaration: `pub const SWIM_WAKE_BEHIND: f64 = 0.16;`

- [`SWIM_RIPPLE_MS`](dust_view.rs) — Real milliseconds between the rings a swimmer floating in place spreads around itself.
  - Declaration: `pub const SWIM_RIPPLE_MS: f64 = 1400.0;`

- [`JET_FIRE_EVERY_MS`](dust_view.rs) / [`JET_SMOKE_EVERY_MS`](dust_view.rs) — Real milliseconds between two puffs of the jetpack's flame and smoke while flying. The burn is timed in real time, not in columns covered: it is an engine running, not a step taken.
  - Declaration: `pub const JET_FIRE_EVERY_MS: f64 = 40.0;`

- [`JET_FIRE_PUFFS`](dust_view.rs) / [`JET_SMOKE_PUFFS`](dust_view.rs) — Puffs of flame and smoke alive at once: one more than fit in a puff's life, so that the oldest has ended before its slot comes round again.
  - Declaration: `pub const JET_FIRE_PUFFS: usize = (JET_FIRE.ms / JET_FIRE_EVERY_MS) as usize + 2;`
- [`CHIP_PUFFS`](dust_view.rs) — Bursts of chips from the player's blows alive at once, reused in turn.
  - Declaration: `pub const CHIP_PUFFS: usize = 12;`

### `body_motion.rs`

#### Types

- [`BodyScale`](body_motion.rs) — The scale of the body around its feet.
  - Signature: `pub struct BodyScale { pub x: f64, pub y: f64 }`
- [`BodyMoment`](body_motion.rs) — Presentation data sampled from the player once per rendered frame.
  - Signature: `pub struct BodyMoment { ... }`
- [`BodyMotion`](body_motion.rs) — Memory of the visual pulses of take-off and landing and of the two lean springs.
  - Signature: `pub struct BodyMotion { ... }`
- [`BodyPose`](body_motion.rs) — How the body is drawn this frame: its scale over the feet, the lean over the line it treads (`tilt`) and the turn over the body's centre (`turned`).
  - Signature: `pub struct BodyPose { pub scale: BodyScale, pub tilt: f64, pub turned: f64 }`
- [`BodyLean`](body_motion.rs) — Where a lean is and how fast it turns, in radians and radians per second: a spring's state.
  - Signature: `pub struct BodyLean { pub angle: f64, pub speed: f64 }`
- [`LeanSpring`](body_motion.rs) — How a lean follows its target: the angular frequency and the damping ratio of a spring.
  - Signature: `pub struct LeanSpring { pub stiffness: f64, pub damping: f64 }`

#### Functions and methods

- [`advance`](body_motion.rs) — Advances the visual pulses and the two leans, and returns how the body is drawn this frame. When flying, the whole body turns towards where it goes instead of leaning, and the standing lean is let go; out of the air it straightens again, each with its spring.
  - Signature: `pub fn advance(&mut self, moment: BodyMoment) -> BodyPose {`
- [`screen_drift`](body_motion.rs) — How far a velocity drifts across the screen, in columns per tick: to the right positive, towards or away from the camera nothing, so only a sideways movement leans.
  - Signature: `pub fn screen_drift(velocity: GridPoint) -> f64 {`
- [`lean_target`](body_motion.rs) — The angle it leans towards on the ground: forward with its speed, more on accelerating and backwards on braking, never beyond `MAX_LEAN`; when skidding it digs its heels in and leans against the slide.
  - Signature: `pub fn lean_target(velocity: GridPoint, acceleration: GridPoint, skidding: bool) -> f64 {`
- [`roll_target`](body_motion.rs) — The angle the whole body turns towards while it flies: head first into where it goes across the screen.
  - Signature: `pub fn roll_target(velocity: GridPoint, acceleration: GridPoint) -> f64 {`
- [`step_body_lean`](body_motion.rs) — Moves a lean towards its target for `ms` along the damped spring, in steps of 16 ms at most; over a target of `0` it stops exactly at `0`.
  - Signature: `pub fn step_body_lean(lean: &mut BodyLean, target: f64, ms: f64, spring: LeanSpring) {`
- [`body_quad`](body_motion.rs) — The four screen corners the body is drawn in: the rectangle leaned `tilt` over the line of the feet and then turned `turned` over the body's centre, `ROLL_PIVOT` blocks above.
  - Signature: `pub fn body_quad(layout: SpriteLayout, feet: (f64, f64), tilt: f64, turned: f64, box_height: f64) -> [(f64, f64); 4] {`

#### Constants

- [`LEAN_PER_SPEED`](body_motion.rs) / [`LEAN_PER_ACCEL`](body_motion.rs) / [`MAX_LEAN`](body_motion.rs) — How much the body leans on the ground per column per tick of sideways drift (0.35: a walk about 3°, a run about 5°), how much per acceleration (1.2: it leans on starting and backwards on braking) and the limit (0.16 rad, about 9°).
  - Declaration: `pub const LEAN_PER_SPEED: f64 = 0.35;`
- [`SKID_LEAN_PER_SPEED`](body_motion.rs) — Lean back, in radians per column per tick, while it skids: heels dug in against the slide.
  - Declaration: `pub const SKID_LEAN_PER_SPEED: f64 = 0.8;`
- [`FLY_ROLL_PER_SPEED`](body_motion.rs) / [`FLY_ROLL_PER_ACCEL`](body_motion.rs) / [`MAX_FLY_ROLL`](body_motion.rs) — The same while flying, but it is a turn of the whole body and much larger (2.3 and 4, up to 0.6 rad, about 34°).
  - Declaration: `pub const FLY_ROLL_PER_SPEED: f64 = 2.3;`
- [`ROLL_PIVOT`](body_motion.rs) — Blocks over its feet the middle of the body is, which it turns about while it flies.
  - Declaration: `pub const ROLL_PIVOT: f64 = 0.28;`
- [`LEAN_SPRING`](body_motion.rs) / [`FLY_ROLL_SPRING`](body_motion.rs) — The two damped springs: the standing one is fast and bounces a little on stopping (18 / 0.45); the flying one is slow and floating, the body hanging from the jetpack (8 / 0.5).
  - Declaration: `pub const LEAN_SPRING: LeanSpring = LeanSpring { stiffness: 18.0, damping: 0.45 };`
- [`LANDING_SQUASH_MS`](body_motion.rs) — Real milliseconds the body squashes after a landing.
  - Declaration: `pub const LANDING_SQUASH_MS: f64 = 180.0;`
- [`TAKEOFF_STRETCH_MS`](body_motion.rs) — Real milliseconds the body stretches after a take-off.
  - Declaration: `pub const TAKEOFF_STRETCH_MS: f64 = 120.0;`
- [`AIR_STRETCH_PER_SPEED`](body_motion.rs) — Stretch of the body in air per block per tick of vertical speed.
  - Declaration: `pub const AIR_STRETCH_PER_SPEED: f64 = 0.25;`
- [`MAX_AIR_STRETCH`](body_motion.rs) — The greatest stretch the body can take in air.
  - Declaration: `pub const MAX_AIR_STRETCH: f64 = 0.12;`
- [`CLIMB_STRETCH`](body_motion.rs) — Stretch at the middle of a climb.
  - Declaration: `pub const CLIMB_STRETCH: f64 = 0.05;`
- [`BOB_PER_SPEED`](body_motion.rs) — Footfall bob per column per tick of ground speed.
  - Declaration: `pub const BOB_PER_SPEED: f64 = 0.2;`
- [`TAKEOFF_SMEAR`](body_motion.rs) — Extra stretch of the body at the instant of a take-off, on top of the pulse's base 0.1: the smear.
  - Declaration: `pub const TAKEOFF_SMEAR: f64 = 0.1;`
- [`TAKEOFF_SHEAR`](body_motion.rs) — Radians the body shears forward at the instant of a take-off, when it leaves at a run.
  - Declaration: `pub const TAKEOFF_SHEAR: f64 = 0.14;`
- [`TAKEOFF_SHEAR_DRIFT`](body_motion.rs) — Column per tick of drift across the screen at which a take-off shears all it can.
  - Declaration: `pub const TAKEOFF_SHEAR_DRIFT: f64 = 0.2;`
- [`LAUNCH_PER_ACCEL`](body_motion.rs) — Stretch of the body per column per tick squared it speeds up on the ground.
  - Declaration: `pub const LAUNCH_PER_ACCEL: f64 = 1.0;`
- [`MAX_LAUNCH`](body_motion.rs) — Most the body stretches from a start on the ground.
  - Declaration: `pub const MAX_LAUNCH: f64 = 0.1;`

### `flip.rs`

#### Types

- [`FlipMoment`](flip.rs) — What the player did since the frame before, as far as the somersault is concerned.
  - Signature: `pub struct FlipMoment { ... }`
- [`FlipMotion`](flip.rs) — The somersault's memory between frames.
  - Signature: `pub struct FlipMotion { ... }`

#### Functions and methods

- [`advance`](flip.rs) — Takes one frame into account and answers with how much of the somersault is turned, from `0.0` to `1.0`.
  - Signature: `pub fn advance(&mut self, moment: FlipMoment) -> Option<f64> {`

#### Constants

- [`FLIP_MS`](flip.rs) — Real milliseconds a whole somersault takes, about the air time of a second jump.
  - Declaration: `pub const FLIP_MS: f64 = 520.0;`

- [`FLIP_LANDING_MS`](flip.rs) — Real milliseconds the rest of a somersault takes once a landing has cut it short.
  - Declaration: `pub const FLIP_LANDING_MS: f64 = 110.0;`

### `player_view.rs`

#### Functions and methods

- [`jump_poses`](player_view.rs) — The columns of the five jump phases in a sheet that names its columns (`data-poses`).
  - Signature: `pub fn jump_poses(poses: &[String], columns: usize) -> Option<[usize; 5]> {`

- [`advance`](player_view.rs) — Takes one frame into account and answers with the pose to draw.
  - Signature: `pub fn advance(&mut self, moment: PlayerMoment, sheets: PlayerSheets) -> PlayerPose {`

- [`face`](player_view.rs) — Turns it to `facing` at once: a throw does not wait for the feet.
- [`facing_name`](player_view.rs) — The name of the facing the player is drawn with, for the heads-up display.
  - Signature: `pub fn facing_name(&self) -> &'static str {`

- [`facing`](player_view.rs) — The facing the player is drawn in, an index into [`PLAYER_FACINGS`]: what is on its back.
  - Signature: `pub fn facing(&self) -> usize {`

- [`walked`](player_view.rs) — Columns travelled through the current walk cycle, including a skid's reverse pedalling.
  - Signature: `pub fn walked(&self) -> f64 {`

#### Constants

- [`WALK_STRIDE`](player_view.rs) — Columns walked per cycle of the walk sheet:
  - Declaration: `pub const WALK_STRIDE: f64 = 1.4;`

- [`SWIM_STRIDE`](player_view.rs) — Columns swum per cycle of the crawl: one stroke of each arm. Shorter than [`WALK_STRIDE`], because a swimmer covers less per stroke than a walker per step.
  - Declaration: `pub const SWIM_STRIDE: f64 = 0.75;`

- [`SWIM_MOVING`](player_view.rs) — Columns per frame under which a swimmer counts as floating still rather than swimming along.
  - Declaration: `pub const SWIM_MOVING: f64 = 0.0005;`

- [`IDLE_PERIOD_MS`](player_view.rs) — Real milliseconds one cycle of the idle sheet lasts: two beats of the monkey's dance.
  - Declaration: `pub const IDLE_PERIOD_MS: f64 = 900.0;`

- [`IDLE_DELAY_MS`](player_view.rs) — Milliseconds the player stands still before its idle cycle starts, so that stopping.
  - Declaration: `pub const IDLE_DELAY_MS: f64 = 300.0;`

- [`AIR_POSE`](player_view.rs) — The walk pose used in the air when there is no jump sheet: the legs furthest apart, a leap.
  - Declaration: `pub const AIR_POSE: i32 = 3;`

- [`SKID_PEDAL`](player_view.rs) — How fast the feet pedal while the player skids: twice walking pace, and backwards when it has let go.
  - Declaration: `pub const SKID_PEDAL: f64 = 2.0;`

- [`START_FACING`](player_view.rs) — The facing the player starts with, before it has walked anywhere: towards the camera, which is `south`.
  - Declaration: `pub const START_FACING: usize = 12;`

- [`TURN_MS_PER_FACING`](player_view.rs) — Real milliseconds the figure spends on each facing it passes through while it turns.
  - Declaration: `pub const TURN_MS_PER_FACING: f64 = 35.0;`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `dust_view.rs`

#### Internal functions

- [`default`](dust_view.rs) — `Default`: the empty dust or player view.
  - Signature: `fn default() -> Self {`

- [`kick`](dust_view.rs) — The trail a running or skidding player kicks up behind its feet, a puff every stretch of ground covered.
  - Signature: `fn kick( &mut self, player: &PlayerState, at: DustGround, top_at: &impl Fn(i32, i32) -> Option<f64>, ) {`

- [`burn`](dust_view.rs) — The flame and the smoke the jetpack burns through its nozzles while flying: both come out of the nozzles on the back (`iso::player::jet_nozzle`, `JET_NOZZLE_LIFT`) and not of the feet, so the drawing order leaves them in front of or behind the body depending on where they drift. On the ground nothing burns and the clocks go back to infinity, so that the first frame of a flight already lights up.
  - Signature: `fn burn( &mut self, player: &PlayerState, at: DustGround, top_at: &impl Fn(i32, i32) -> Option<f64>, ) {`

- [`raise`](dust_view.rs) — Raises the puff in slot `index`, replacing whatever was there: a fresh scatter.
  - Signature: `fn raise( &mut self, index: usize, shape: DustShape, feet: GridPoint, level: f64, kick: GridPoint, origin: GridPoint, tile_height: f64, top_at: &impl Fn(i32, i32) -> Option<f64>, ) {`

- [`voxel_key`](dust_view.rs) — Where a cube of dust sorts in the scene: the column it is over halfway through its life, and the side.
  - Signature: `fn voxel_key( voxel: DustVoxel, feet: GridPoint, level: f64, tile_height: f64, top_at: &impl Fn(i32, i32) -> Option<f64>, ) -> DrawKey {`

- [`offset`](dust_view.rs), [`colours`](dust_view.rs) — The faces of a cube taken to a point, and its three tones; [`combat::lumps`](../combat/mod.md) shares them.

- [`chip`](dust_view.rs) — Raises a burst of chips of a blow where the hands land, thrown by `kick`; the bursts live in their own group of `CHIP_PUFFS` slots, reused in turn.
  - Signature: `pub fn chip( &mut self, shape: DustShape, at: DustGround, kick: GridPoint, top_at: &impl Fn(i32, i32) -> Option<f64>, ) {`
- [`react`](dust_view.rs) — Notices what the player has done since the last frame and raises the dust for it: a puff at a take-off.
  - Signature: `pub fn react( &mut self, player: &PlayerState, at: DustGround, top_at: &impl Fn(i32, i32) -> Option<f64>, ) {`

- [`advance`](dust_view.rs) — Ages each live puff by `elapsed_ms` of real time, ending those whose life is over.
  - Signature: `pub fn advance(&mut self, elapsed_ms: f64) {`

- [`collect`](dust_view.rs) — Queues every live cube of dust into `draws`, each at the depth it took when its puff rose and at the place.
  - Signature: `pub fn collect(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>) {`

#### Constants

- [`DUST_TOP`](dust_view.rs) — The colours of a voxel of dust, nearly white: its lit top, its left side and its right side.
  - Declaration: `pub const DUST_TOP: u32 = 0xfbf9f4;`

- [`DUST_LEFT`](dust_view.rs) — Picks the horizontal offset of the dust to the player's left.
  - Declaration: `pub const DUST_LEFT: u32 = 0xe6e2d8;`

- [`DUST_RIGHT`](dust_view.rs) — Picks the horizontal offset of the dust to the player's right.
  - Declaration: `pub const DUST_RIGHT: u32 = 0xcfcabd;`

- [`DUST_BEHIND_LAYER`](dust_view.rs) — The layer the dust drawn behind what stands on its column goes in.
  - Declaration: `pub const DUST_BEHIND_LAYER: i32 = crate::lighting::shadow_view::GROUND_SHADOW_LAYER;`

- [`DUST_FRONT_DEPTH`](dust_view.rs) — Depth added to a cube of dust in front of the feet.
  - Declaration: `pub const DUST_FRONT_DEPTH: f64 = 0.00001;`

- [`RUN_DUST_EVERY`](dust_view.rs) — Columns a running player covers between two puffs of dust.
  - Declaration: `pub const RUN_DUST_EVERY: f64 = 0.7;`

- [`SKID_DUST_EVERY`](dust_view.rs) — Columns a skidding player slides between two puffs: more often than running, because a skid is shorter.
  - Declaration: `pub const SKID_DUST_EVERY: f64 = 0.2;`

- [`RUN_PUFFS`](dust_view.rs) — Puffs of running or skidding dust alive at once, reused in turn. A swimmer's wake uses those same puffs.
  - Declaration: `pub const RUN_PUFFS: usize = 6;`

- [`SWIM_WAKE_EVERY`](dust_view.rs) — Columns a swimmer covers between two pairs of crests of their wake: more often than a run's dust, because water closes behind.
  - Declaration: `pub const SWIM_WAKE_EVERY: f64 = 0.4;`

- [`SWIM_WAKE_SPREAD`](dust_view.rs) — How far out from straight behind the swimmer each arm of its wake runs, in radians.
  - Declaration: `pub const SWIM_WAKE_SPREAD: f64 = 0.62;`

- [`SWIM_WAKE_BEHIND`](dust_view.rs) — Columns behind the swimmer the crests of its wake rise, so the water closes behind the body instead.
  - Declaration: `pub const SWIM_WAKE_BEHIND: f64 = 0.16;`

- [`SWIM_RIPPLE_MS`](dust_view.rs) — Real milliseconds between the rings a swimmer floating in place spreads around itself.
  - Declaration: `pub const SWIM_RIPPLE_MS: f64 = 1400.0;`

- [`JET_FIRE_EVERY_MS`](dust_view.rs) / [`JET_SMOKE_EVERY_MS`](dust_view.rs) — Real milliseconds between two puffs of the jetpack's flame and smoke while flying. The burn is timed in real time, not in columns covered: it is an engine running, not a step taken.
  - Declaration: `pub const JET_FIRE_EVERY_MS: f64 = 40.0;`

- [`JET_FIRE_PUFFS`](dust_view.rs) / [`JET_SMOKE_PUFFS`](dust_view.rs) — Puffs of flame and smoke alive at once: one more than fit in a puff's life, so that the oldest has ended before its slot comes round again.
  - Declaration: `pub const JET_FIRE_PUFFS: usize = (JET_FIRE.ms / JET_FIRE_EVERY_MS) as usize + 2;`
- [`CHIP_PUFFS`](dust_view.rs) — Bursts of chips from the player's blows alive at once, reused in turn.
  - Declaration: `pub const CHIP_PUFFS: usize = 12;`

### `body_motion.rs`

#### Types

- [`BodyScale`](body_motion.rs) — The scale of the body around its feet.
  - Signature: `pub struct BodyScale { pub x: f64, pub y: f64 }`
- [`BodyMoment`](body_motion.rs) — Presentation data sampled from the player once per rendered frame.
  - Signature: `pub struct BodyMoment { ... }`
- [`BodyMotion`](body_motion.rs) — Memory of the visual pulses of take-off and landing and of the two lean springs.
  - Signature: `pub struct BodyMotion { ... }`
- [`BodyPose`](body_motion.rs) — How the body is drawn this frame: its scale over the feet, the lean over the line it treads (`tilt`) and the turn over the body's centre (`turned`).
  - Signature: `pub struct BodyPose { pub scale: BodyScale, pub tilt: f64, pub turned: f64 }`
- [`BodyLean`](body_motion.rs) — Where a lean is and how fast it turns, in radians and radians per second: a spring's state.
  - Signature: `pub struct BodyLean { pub angle: f64, pub speed: f64 }`
- [`LeanSpring`](body_motion.rs) — How a lean follows its target: the angular frequency and the damping ratio of a spring.
  - Signature: `pub struct LeanSpring { pub stiffness: f64, pub damping: f64 }`

#### Functions and methods

- [`advance`](body_motion.rs) — Advances the visual pulses and the two leans, and returns how the body is drawn this frame. When flying, the whole body turns towards where it goes instead of leaning, and the standing lean is let go; out of the air it straightens again, each with its spring.
  - Signature: `pub fn advance(&mut self, moment: BodyMoment) -> BodyPose {`
- [`screen_drift`](body_motion.rs) — How far a velocity drifts across the screen, in columns per tick: to the right positive, towards or away from the camera nothing, so only a sideways movement leans.
  - Signature: `pub fn screen_drift(velocity: GridPoint) -> f64 {`
- [`lean_target`](body_motion.rs) — The angle it leans towards on the ground: forward with its speed, more on accelerating and backwards on braking, never beyond `MAX_LEAN`; when skidding it digs its heels in and leans against the slide.
  - Signature: `pub fn lean_target(velocity: GridPoint, acceleration: GridPoint, skidding: bool) -> f64 {`
- [`roll_target`](body_motion.rs) — The angle the whole body turns towards while it flies: head first into where it goes across the screen.
  - Signature: `pub fn roll_target(velocity: GridPoint, acceleration: GridPoint) -> f64 {`
- [`step_body_lean`](body_motion.rs) — Moves a lean towards its target for `ms` along the damped spring, in steps of 16 ms at most; over a target of `0` it stops exactly at `0`.
  - Signature: `pub fn step_body_lean(lean: &mut BodyLean, target: f64, ms: f64, spring: LeanSpring) {`
- [`body_quad`](body_motion.rs) — The four screen corners the body is drawn in: the rectangle leaned `tilt` over the line of the feet and then turned `turned` over the body's centre, `ROLL_PIVOT` blocks above.
  - Signature: `pub fn body_quad(layout: SpriteLayout, feet: (f64, f64), tilt: f64, turned: f64, box_height: f64) -> [(f64, f64); 4] {`

#### Constants

- [`LEAN_PER_SPEED`](body_motion.rs) / [`LEAN_PER_ACCEL`](body_motion.rs) / [`MAX_LEAN`](body_motion.rs) — How much the body leans on the ground per column per tick of sideways drift (0.35: a walk about 3°, a run about 5°), how much per acceleration (1.2: it leans on starting and backwards on braking) and the limit (0.16 rad, about 9°).
  - Declaration: `pub const LEAN_PER_SPEED: f64 = 0.35;`
- [`SKID_LEAN_PER_SPEED`](body_motion.rs) — Lean back, in radians per column per tick, while it skids: heels dug in against the slide.
  - Declaration: `pub const SKID_LEAN_PER_SPEED: f64 = 0.8;`
- [`FLY_ROLL_PER_SPEED`](body_motion.rs) / [`FLY_ROLL_PER_ACCEL`](body_motion.rs) / [`MAX_FLY_ROLL`](body_motion.rs) — The same while flying, but it is a turn of the whole body and much larger (2.3 and 4, up to 0.6 rad, about 34°).
  - Declaration: `pub const FLY_ROLL_PER_SPEED: f64 = 2.3;`
- [`ROLL_PIVOT`](body_motion.rs) — Blocks over its feet the middle of the body is, which it turns about while it flies.
  - Declaration: `pub const ROLL_PIVOT: f64 = 0.28;`
- [`LEAN_SPRING`](body_motion.rs) / [`FLY_ROLL_SPRING`](body_motion.rs) — The two damped springs: the standing one is fast and bounces a little on stopping (18 / 0.45); the flying one is slow and floating, the body hanging from the jetpack (8 / 0.5).
  - Declaration: `pub const LEAN_SPRING: LeanSpring = LeanSpring { stiffness: 18.0, damping: 0.45 };`
- [`LANDING_SQUASH_MS`](body_motion.rs) — Real milliseconds the body squashes after a landing.
  - Declaration: `pub const LANDING_SQUASH_MS: f64 = 180.0;`
- [`TAKEOFF_STRETCH_MS`](body_motion.rs) — Real milliseconds the body stretches after a take-off.
  - Declaration: `pub const TAKEOFF_STRETCH_MS: f64 = 120.0;`
- [`AIR_STRETCH_PER_SPEED`](body_motion.rs) — Stretch of the body in air per block per tick of vertical speed.
  - Declaration: `pub const AIR_STRETCH_PER_SPEED: f64 = 0.25;`
- [`MAX_AIR_STRETCH`](body_motion.rs) — The greatest stretch the body can take in air.
  - Declaration: `pub const MAX_AIR_STRETCH: f64 = 0.12;`
- [`CLIMB_STRETCH`](body_motion.rs) — Stretch at the middle of a climb.
  - Declaration: `pub const CLIMB_STRETCH: f64 = 0.05;`
- [`BOB_PER_SPEED`](body_motion.rs) — Footfall bob per column per tick of ground speed.
  - Declaration: `pub const BOB_PER_SPEED: f64 = 0.2;`
- [`TAKEOFF_SMEAR`](body_motion.rs) — Extra stretch of the body at the instant of a take-off, on top of the pulse's base 0.1: the smear.
  - Declaration: `pub const TAKEOFF_SMEAR: f64 = 0.1;`
- [`TAKEOFF_SHEAR`](body_motion.rs) — Radians the body shears forward at the instant of a take-off, when it leaves at a run.
  - Declaration: `pub const TAKEOFF_SHEAR: f64 = 0.14;`
- [`TAKEOFF_SHEAR_DRIFT`](body_motion.rs) — Column per tick of drift across the screen at which a take-off shears all it can.
  - Declaration: `pub const TAKEOFF_SHEAR_DRIFT: f64 = 0.2;`
- [`LAUNCH_PER_ACCEL`](body_motion.rs) — Stretch of the body per column per tick squared it speeds up on the ground.
  - Declaration: `pub const LAUNCH_PER_ACCEL: f64 = 1.0;`
- [`MAX_LAUNCH`](body_motion.rs) — Most the body stretches from a start on the ground.
  - Declaration: `pub const MAX_LAUNCH: f64 = 0.1;`

### `flip.rs`

The flip is only presentation: the domain does not know that the body turns. `FlipMotion` listens to the counters of `PlayerFeedback` — a new jump with `air_jump` starts the turn, a landing ends it — and hands over the part of the turn done, which `player_view` turns into the column of the `flip` sheet (`iso::scene_order::FlipInput`).

The turn advances at a steady pace (one turn in `FLIP_MS`), because a flip that speeds up or brakes reads as a jerk. When the turn is complete the flip ends and the player goes back to their usual sheet. If they land earlier, the rest of the turn is spread over `FLIP_LANDING_MS`: it ends the flip on the ground instead of snapping upright.

**The turn is drawn, not rotated on screen.** Rotating the sprite is a sideways cartwheel, the same for every facing: whoever walks towards the camera would turn sideways. The `flip.png` sheet (`../../../artifacts/vox/player/player_model.py`) bakes the real flip, one row per facing: the figure leans over its own side axis **before** the yaw of the facing, so whoever goes towards the camera falls towards the camera. That is why the client has no sprite turning; when the sheet is missing from the atlas, the second jump goes back to the usual jump poses.

#### Internal functions

- [`default`](flip.rs) — `Default`: nobody is turning yet, and one turn per `FLIP_MS`.
  - Signature: `fn default() -> Self {`

### `player_view.rs`

#### Internal functions

- [`default`](player_view.rs) — `Default`: the empty dust or player view.
  - Signature: `fn default() -> Self {`

- [`turn_towards`](player_view.rs) — Steps the facing towards `target` by the shorter way round, one facing per [`TURN_MS_PER_FACING`].
  - Signature: `fn turn_towards(&mut self, target: usize, elapsed_ms: f64) {`

- [`pose`](player_view.rs) — Pose of the `frame`: sheet, pose and current facing.
  - Signature: `fn pose(&self, frame: PlayerFrame) -> PlayerPose {`

- [`phase_column`](player_view.rs) — Which of the five jump columns a phase uses; `Ground` never reaches here and takes the first.
  - Signature: `fn phase_column(phase: PlayerJumpPhase) -> usize {`

#### Internal constants

- [`PHASES`](player_view.rs) — Phases of the jump: `takeoff`, `rise`, `apex`, `fall`, `landing`.
  - Declaration: `const PHASES: [&str; 5] = ["takeoff", "rise", "apex", "fall", "landing"];`

### Smear on taking off and starting

`body_motion` stretches the body more on taking off (`TAKEOFF_SMEAR`), shears it forward when it leaves
running (`TAKEOFF_SHEAR`) and stretches it on starting on the ground (`LAUNCH_PER_ACCEL`, limit `MAX_LAUNCH`).
Presentation only; the extra lean is added to the `tilt` of the `BodyPose`.
