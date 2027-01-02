# Loops

This client domain holds the frame loop and nothing else: the order of a frame — `update` → scene → drawing → overlay — and the performance books. No game rule lives here; each step hands over to its domain (`game::frame` updates, `game::scene` puts the sprites together, the engine's `draw_sorted` sorts and draws them with the scene material, `gui` paints the overlay). The data (plain text, without a frame) are only written when `game.show_overlay` is on (`H` or the editor's switch); otherwise the loop skips that pass and empties the messages so that they do not pile up. When the editor asks for a world with a seed, `run` returns that seed and `app::bootstrap` starts the normal game with it. The editor's panel (`maker`) is painted after the overlay, when there is an editing session, and the touch controls (`touch`) go through no filter: they are game input and are always painted on top.

The domain also owns the **frame clock** (`clock.rs`): how long the previous frame counts as having lasted. In the web build that figure does not come from the wall clock but from the instant the browser passes to its `requestAnimationFrame` callback (import `iso_frame_timestamp`, the same FFI pattern as `gui::route`); in native it still comes from the window's measurement (`get_frame_time`). On top of that the clock **keeps the pace**: it learns the cadence the browser really delivers (median of the last 11 measurements), rounds to that cadence what falls close enough to a whole multiple of it, and a frame the browser put off is not handed whole to the simulation: it is spread over the following ones.

It exists so that the shape of the frame can be read at a glance and so that adding a new stage means editing a single file.

Before drawing, the frame paints the light maps of the fires and the windows (the engine's `LightMap`) and the last pass gets a `FrameLook`. The frame's lights include those of combat (`fight_lamps`), chosen apart from the world's fires and with their own limit, and the presentation receives what the player feels (`combat.feeling.lens`). The frame paints combat's bars under the HUD (`draw_combat_bars`) and, over it, combat's menus (`draw_combat`) and at the end the toasts. With the upgrades menu open no other button receives the touch, nor the touch that chose the upgrade (`Front::took_press`). `B` opens the build list and `1`–`4` pick its row.
The HUD receives no text note: with a full backpack the backpack itself tells by shaking.

Keys are read by actions of [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), never by `KeyCode`; the ones this document names are the default ones.

## Public API

This catalog documents the functions, methods and constants this domain exports. It includes the signature and a link to the implementation; private helpers stay next to the code because they are not part of the stable contract.

### `mod.rs`

#### Re-exports

- [`run`](frame_loop.rs) — The main loop: runs the game until the player asks to quit; with a toast in view the HUD steps aside, except the open backpack. The time in the overlay comes from `iso::time::clock_time` and the dial's from `iso::time::dial_at`.
  - Signature: `pub(crate) use frame_loop::run;`

### `frame_loop.rs`

#### Functions and methods

- [`run`](frame_loop.rs) — The loop (with the route the game started with, which decides whether `H` toggles the overlay): it measures the frame, lets the world update or quit, clears the background, puts the scene together, gives the engine's `SceneMaterial` the light (`SceneLight`) and the water (`SceneWater`) of the frame, draws in order, paints clouds, (when the route allows it) the overlay, the touch controls and feeds the `PerfLog`. What is pressed when placing a construction (`place_layout`, `place_key`) is attended to after painting the HUD, and meanwhile the action button does not come out. The same goes for what is pressed on the buttons and the dialog of what is built (`owned_press`, `press_owned`). With the minimap open, it lets `MinimapView::update` redraw it when it is due and then gathers the marks of the markets, the ship and the built towers (`MarkKind`). Without a compass or a clock in the backpack it closes the minimap or the dial and ignores `M` and `C` (`ClayHud::lacks_compass`, `lacks_clock`). It passes the screen's size to `fire_lights` so that distant lights come in dimmed. The guide's note comes out with a menu open too while it asks for a click (`guide_clicks`). The placing buttons are attended to here in survival; in the editor `maker::placing` does it and, without a HUD, the loop only paints them.
  - At night the glows and the white flashes of the raiders that are hit are painted together as light, over the grade and under what stands in front.
  - Signature: `pub(crate) async fn run(mut game: Game, route: Route) {`

### `space_loop.rs`

#### Functions

- [`run_space`](space_loop.rs) — The loop of the space minigame: it raises the capacity of Macroquad's draw calls (the meshes are split to fit), runs `SpaceSession` until the ship lands and returns the `SpaceExit`; `None` when the session could not start (meshes or shaders). It is window and GPU glue without logic of its own, which is why it has no `.test.rs`: the rules belong to `iso::space` and each frame's work to `SpaceSession`.
  - Signature: `pub(crate) async fn run() -> Option<SpaceExit> {` (re-exported as `run_space`)
- [`run_scripted`](space_loop.rs) — The same loop driven by the script of a scene with `space`: it returns the `SpaceExit` along with the `ScriptRun` when `land` lands the ship (the rest of the steps go on in the world) and `None` when the script ended in space.
  - Signature: `pub(crate) async fn run_scripted(file: &SceneFile, setup: &SceneSpace) -> Option<(SpaceExit, ScriptRun)> {` (re-exported as `run_space_scripted`)

### `clock.rs`

#### Constants

- [`DEFAULT_FRAME_MS`](clock.rs) — How long a frame lasts at sixty: what the clock reports when the measurement it receives is not a duration.
  - Signature: `pub(crate) const DEFAULT_FRAME_MS: f64 = 1000.0 / 60.0;`
- [`MAX_FRAME_MS`](clock.rs) — The longest frame the clock reports: past it the page was not running.
  - Signature: `pub(crate) const MAX_FRAME_MS: f64 = 250.0;`

#### Functions and methods

- [`frame_timestamp_seconds`](clock.rs) — The instant the browser gave to this rendering update, in seconds, when the platform has one; in native, `None`. The domain's only `unsafe`: the page's `iso_frame_timestamp` import (declared in `web/adapter.js`).
  - Signature: `pub(crate) fn frame_timestamp_seconds() -> Option<f64> {`
- [`FrameClock::new`](clock.rs) — A clock that has not seen a frame yet.
  - Signature: `pub(crate) fn new() -> Self {`
- [`FrameClock::tick`](clock.rs) — How long this frame counts as having lasted, in milliseconds: it starts from the browser's timestamp when there is one and from the window's measurement when not, and applies the pacing.
  - Signature: `pub(crate) fn tick(&mut self, timestamp_seconds: Option<f64>, fallback_ms: f64) -> f64 {`

#### Types

- [`FrameClock`](clock.rs) — The frame clock: the previous instant, the window of measurements the cadence comes from and the time a put-off frame still owes.
  - Signature: `pub(crate) struct FrameClock { last_seconds: Option<f64>, history: [f64; HISTORY_LEN], samples: usize, cursor: usize, debt_ms: f64 }`

## Implementation details

### `clock.rs`

#### Internal constants and functions

- [`HISTORY_LEN`](clock.rs) — How many measurements the cadence is the median of.
- [`SNAP_TOLERANCE`](clock.rs) — How far from a whole number of cadences a measurement may be and still snap onto it.
- [`MAX_SNAP_MULTIPLE`](clock.rs) — The largest number of cadences a measurement is snapped onto.
- [`CATCH_UP_SHARE`](clock.rs) — The share of a cadence a frame may run long or short while paying back a deferred frame.
- [`MAX_DEBT_MULTIPLE`](clock.rs) — The most time, in cadences, the clock keeps owing before it writes the rest off.
- [`sanitised_ms`](clock.rs) — A measurement as a duration: what is not one becomes `DEFAULT_FRAME_MS`, and what goes over a quarter of a second is cut to `MAX_FRAME_MS`.
  - Signature: `fn sanitised_ms(value: f64) -> f64 {`
- [`snap_to_cadence`](clock.rs) — `raw_ms` rounded onto the nearest whole number of cadences when it is close enough to one.
  - Signature: `fn snap_to_cadence(raw_ms: f64, cadence_ms: f64) -> f64 {`
- [`FrameClock::measure_ms`](clock.rs) — The gap between this rendering update and the previous one, falling back.
  - Signature: `fn measure_ms(&mut self, timestamp_seconds: Option<f64>, fallback_ms: f64) -> f64 {`
- [`FrameClock::record`](clock.rs) — Keeps the measurement in the rolling window the cadence is read from.
  - Signature: `fn record(&mut self, raw_ms: f64) {`
- [`FrameClock::cadence_ms`](clock.rs) — The cadence the browser is actually delivering, once the window has filled: the median of its measurements.
  - Signature: `fn cadence_ms(&self) -> Option<f64> {`
- [`FrameClock::paced_ms`](clock.rs) — The measurement as the simulation sees it: a frame that lasted too long hands over at most a quarter of a cadence extra and owes the rest; the following ones pay it back at a quarter of a cadence per frame.
  - Signature: `fn paced_ms(&mut self, raw_ms: f64, cadence_ms: f64) -> f64 {`

### `frame_loop.rs`

#### Internal types and functions

- [`FrameMarks`](frame_loop.rs) — The instants the loop takes in a frame (start, end of the simulation, end of the gathering, end of the drawing), in macroquad's seconds.
  - Signature: `struct FrameMarks { frame_start: f64, after_simulation: f64, after_collect: f64, after_draw: f64 }`
- [`frame_sample`](frame_loop.rs) — The frame's sample for the perf log: each section costs the gap between two marks, in milliseconds; it carries apart the milliseconds of chunk lifecycle (`stream_ms`) and of shadow baking (`bake_ms`) `FrameView` measured.
  - Signature: `fn frame_sample( frame_ms: f64, marks: FrameMarks, stream_ms: f64, bake_ms: f64, sprites: usize, chunks: usize, chunks_alive: usize, ) -> FrameSample {`

### `frame_loop.rs`

#### Internal constants

- [`SCRIPTED_FRAME_MS`](frame_loop.rs) — How long a frame counts as while a script is running: one fixed step of the simulation, instead of what the window measured, so that two runs of the same scene give the same image.
  - Declaration: `const SCRIPTED_FRAME_MS: f64 = iso::simulation::STEP_MS;`

Under the menus it paints the guide's note (`draw_guide`), and a touch on its X dismisses it (`close_guide`). The glove that teaches touching (`Game::glove`, `draw_glove`), or on desktop the keys (`Game::keys`, `draw_keys`), goes on top of everything, the backpack too, and before the screenshots.

After the scene and before the HUD it paints the single veil of the menus (`ui::draw_scrim`, see [`ui`](../ui/mod.md)); with a menu open or a horde notice (`Game::hud_cleared`) the guide, the bars, the wallet and the touch stick (the engine's `StickStyle` when the kit is missing) step aside, and `ClayHud::menu_up` hides the HUD.

Before painting the HUD it calls `update_news`, which tells the backpack whether there is something new to build.

The mode choice at the start (`draw_modes`) adds, with online saving, the account's line and its button at the top (`ModeSet`, `save::cloud_status`, `save::cloud_email`).
