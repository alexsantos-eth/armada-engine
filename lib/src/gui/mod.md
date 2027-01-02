# Gui

This client domain writes the **data (stats) as plain text** over the scene, without frames, buttons or a title: the reading of the world (position, movement, chunks, time `HH:MM`), the seed, the performance and the passing messages, stacked at the bottom left. It touches neither the world nor the camera. The data start hidden: `H` shows them in `/` and, in `/maker`, the "Show data" switch of Settings (or `H`). The `/playground` route and its development interface no longer exist.

The data are **hidden on start** on every route. The route also decides **what is started**: `/maker` loads a single flat chunk and opens the world editor (see [`src/maker/`](../maker/mod.md)) instead of streaming the procedural world. The native build has no route and takes it from its arguments: `--maker` opens the editor, without arguments it runs the game as presented; the `H` key shows or hides the data in `Plain`, `--space` opens the space minigame (see [`src/space/`](../space/mod.md); `/space` on the web), which on landing hands control over to the normal game, and `--scene <file>` runs a scripted scene (see [`src/testbed/`](../testbed/mod.md)), which neither paints an overlay nor touches the save. The rule lives in `route.rs` and is asked once per process, before the loop starts.

The **jetpack** works on any route. It is toggled with the `J` key or, with the overlay visible, with the button after the phase ones, and the state lives in `game::state::Game` (`jetpack`), which the loop passes to the HUD and `game::frame` hands to the player with `iso::player::set_player_jetpack`. Wearing it does not fly by itself: flying is holding the jump key in the air.

The split is deliberate: `push_hud_update` publishes what the player is doing through the UI service (`UiEvent::HudUpdate`), and `draw_hud` renders what that service holds, including the passing messages, which are emptied when painted.

The game's HUD (slot bar, notice bubble, action button and flying numbers) lives in the subdomain [`ui/`](../ui/mod.md): the UI kit exported to sprites (`content/ui/`) and drawn with Macroquad, the same in native and on the web.

## Public API

This catalog documents the functions, methods and constants this domain exports. It includes the signature and a link to the implementation; private helpers stay next to the code because they are not part of the stable contract.

### `mod.rs`

#### Re-exports

- [`draw_hud`](hud.rs) — The stats: text only, stacked in the bottom left corner; transient messages sit above them.
  - Signature: `pub(crate) use hud::{PerfCounts, draw_hud, push_hud_update};`
- [`push_hud_update`](hud.rs) — Publishes this frame's reading (position, elevation, movement, chunks) to the UI service.
  - Signature: `pub(crate) use hud::{draw_hud, push_hud_update};`
- [`Route`](route.rs) — What this process runs: `Plain`, `Maker`, `Script` or `Space`.
  - Signature: `pub(crate) use route::{Route, current};`
- [`current`](route.rs) — The route this process runs: the page's path on the web, the arguments natively.
  - Signature: `pub(crate) use route::{Route, current};`
- [`open_maker`](route.rs) — Opens the world editor: the web goes to `/maker` (`iso_open_maker` of `web/adapter.js`); a native run starts itself again with `--maker` and leaves.

### `route.rs`

#### Types

- [`Route`](route.rs) — This process's route: `Plain` (the game), `Maker` (the editor), `Script` (a scripted run, native only) or `Space` (the space minigame; it neither paints an overlay nor touches the save).
  - Declaration: `pub(crate) enum Route { Plain, Maker, Script, Space }`

#### Functions and methods

  - Signature: `pub(crate) fn shows_overlay(self) -> bool {`
- [`starts_in_space`](route.rs) — Whether this route starts in space and lands in the plain game.
  - Signature: `pub(crate) fn starts_in_space(self) -> bool {`

- [`keeps_the_save`](route.rs) — Whether this route loads and writes the player's save: `Plain` does; the editor and a scripted run work on a world of their own and do not touch it.
  - Signature: `pub(crate) fn keeps_the_save(self) -> bool {`
- [`edits_the_world`](route.rs) — Whether this route edits one chunk by hand instead of streaming the world.
  - Signature: `pub(crate) fn edits_the_world(self) -> bool {`
- [`current`](route.rs) — In WASM it asks for `window.location.pathname` through the bundle's `iso_route_path` import and applies `route_for_path`; outside WASM it reads the process's arguments with `native_route`.
  - Signature: `pub(crate) fn current() -> Route {`

### `hud.rs`

#### Functions and methods

- [`push_hud_update`](hud.rs) — Queues `UiEvent::HudUpdate` with the position, the elevation, the movement and the discovered chunks.
  - Signature: `pub(crate) fn push_hud_update(ui: &mut MacroquadUi, player: &PlayerState, animation: &PlayerAnimation, elevation: i32, chunks: usize) {`
- [`draw_hud`](hud.rs) — Draws the data as text at the bottom left: the world's readout with `ui.hud` (including the `HH:MM` time of the world's clock, as `clock`), the seed, the performance lines and, above them, the messages, which it empties.
  - Signature: `pub(crate) fn draw_hud(ui: &mut MacroquadUi, perf: &PerfLog, counts: PerfCounts, frame_ms: f64, world: HudWorld<'_>) -> HudClicks {`

#### Types

- [`HudWorld`](hud.rs) — What the overlay tells of the world this frame: whether the touch controls are on screen, the selectable phase, whether the player wears the jetpack and the clock's time.
  - Declaration: `pub(crate) struct HudWorld<'a> { pub touch_visible: bool, pub phase: Option<BakePhase>, pub jetpack: bool, pub clock: &'a str }`

## Implementation details

### `route.rs`

#### Internal functions

- [`MAKER_FLAG`](route.rs) — The argument that opens the editor on a native build.
  - Signature: `const MAKER_FLAG: &str = "--maker";`
- [`SCENE_FLAG`](route.rs) — The argument that runs a scene file; the scene itself is read by `testbed::scene_path`.
  - Signature: `const SCENE_FLAG: &str = "--scene";`
- [`browser_path`](route.rs) — Reads `window.location.pathname` in WASM through the `iso_route_path` import (the same bounded FFI pattern as `save::persistence`); returns `None` when the host fails.
  - Signature: `fn browser_path() -> Option<String> {`
- [`route_for_path`](route.rs) — The route rule: `/maker` is the editor, `/space` the space minigame, optionally with a trailing slash.
  - Signature: `fn route_for_path(path: &str) -> Route {`
- [`native_route`](route.rs) — The route a native run takes: the game as it is presented, unless its arguments ask for the editor.
  - Signature: `fn native_route<'a>(arguments: impl Iterator<Item = &'a String>) -> Route {`

### `hud.rs`

#### Internal functions

- [`Readout`](hud.rs) — The data of the world's readout line, with the clock's time already formatted as `HH:MM`. `fps` is that of the performance window (`iso_engine::perf::PerfLog::fps`), not macroquad's instant reciprocal, which a hitch sends wild.
  - Declaration: `struct Readout<'a> { x: f64, y: f64, elevation: i32, motion: &'a str, chunks: usize, clock: &'a str, fps: f64, frame_ms: f64, }`

- [`world_readout_line`](hud.rs) — The world's readout line: position, elevation, movement, chunks, time of the world's clock and cost of the frame. Tested in `hud.test.rs`.
  - Signature: `fn world_readout_line(readout: &Readout<'_>) -> String {`
- [`readout_colour`](hud.rs) — Colour of the frame readout, escalating past the 60 Hz frame budget and past two refreshes.
  - Signature: `fn readout_colour(frame_max: f64) -> Color {`
