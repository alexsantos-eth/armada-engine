# Touch

This client domain implements the on-screen control for touch devices: a single **floating analogue joystick**. It has no fixed position: the first finger that touches the screen puts the base under the thumb; without a finger, it rests at the bottom right. The base stays where it was put: dragging the knob beyond the edge goes on in the finger's direction, and on releasing it the player stops. The joystick moves the player like the keyboard, but in analogue: the walking vector scales with the deflection, and pushing to the limit turns `run` on, the touch equivalent of holding `Shift`.

The same finger does the rest, with gestures:

- **Holding still** the joystick (inside the dead zone) for `HOLD_MS` gathers: it publishes `gather_held` like the `E` key. When the finger moves again it stops gathering, and does it again when it rests for another `HOLD_MS`.
- **Jump** — while the joystick moves the player, touching any part of the screen publishes `jump_pressed`; another touch while still moving publishes it again, which in the air is the double jump (the `jump_pressed` edge acts like the keyboard's `Space`). While the jumping finger is down it publishes `jump_held`: the variable jump — on lifting the finger the rise is cut, like Space on the keyboard. There is no run lock: sliding the finger beyond the edge follows the finger's direction with the knob at the edge; on releasing it the player stops.

While the joystick has a finger, the other fingers are ignored except those that jump: a new touch while the player moves jumps. The inventory button (the `backpack_hit` rectangle of `ui`) is a rectangle that blocks jumps: a touch on it neither jumps nor places the joystick; a new touch on the backpack toggles the inventory, which keeps its state when the finger is lifted. There is no JUMP button nor touch action button: the HUD (`ui`) does not draw the action button with touch controls.

The module decides where the joystick rests and its size (`layout`), how the deflection is turned into the world (`stick`) and what the finger does (`controls`). `platform` brings the platform's hint: the web build asks the browser with the FFI import `iso_pointer_coarse` (`(pointer: coarse)` or `maxTouchPoints > 0`), the same pattern as `iso_route_path` and `iso_storage_*` of `web/adapter.js`; outside WASM it always brings `false`. On any platform, the first touch reveals the controls for the rest of the process. On desktop with a mouse they never appear.

The joystick is painted **always on top of the overlay**, whatever the route: it is game input, not decoration of the overlay. With the exported UI kit it is drawn by `ui::draw_clay_stick` (clay base and knob, a red knob when running, and the tool for what is within reach over the knob, swinging while gathering); without the kit, `TouchControls::draw` paints plain circles. The stick rests invisible: it is only drawn while the player uses it.

`MacroquadInput` (domain `services`) mixes the keyboard with `TouchFrame`; when both are active the vector is added and clamped to length 1.

## Public API

This catalog documents the functions, methods and constants this domain exports. It includes the signature and a link to the implementation; private helpers stay next to the code because they are not part of the stable contract.

### `mod.rs`

#### Re-exports

- [`TouchControls`](controls.rs) — The touch controls: visibility, the stick finger, the jump touches and the inventory block.
  - Signature: `pub(crate) use controls::{RawTouch, RawTouchPhase, StickView, TouchControls};`
- [`StickView`](controls.rs) — Where the stick is drawn this frame and what it is doing.
  - Signature: `pub(crate) use controls::{RawTouch, RawTouchPhase, StickView, TouchControls};`
- [`RawTouch`](controls.rs) — One touch as the state machine sees it, in screen pixels.
  - Signature: `pub(crate) use controls::{RawTouch, RawTouchPhase, StickView, TouchControls};`
- [`RawTouchPhase`](controls.rs) — The lifecycle phase of one touch, mirroring macroquad's `TouchPhase` without it.
  - Signature: `pub(crate) use controls::{RawTouch, RawTouchPhase, StickView, TouchControls};`
- [`coarse_pointer`](platform.rs) — Whether the platform's primary pointer is coarse (touch-first device).
  - Signature: `pub(crate) use platform::coarse_pointer;`
- [`audio_unlocked`](platform.rs) — `true` when the player has touched the screen after the download ended and the browser lets audio play (FFI `iso_audio_unlocked`, answered by `web/audio-unlock.js` and `web/index.html`); always `true` in native. The loading screen waits here with "Tap to start", and that touch (always after the download) starts the opening shot: the touch (`touchend`/`click`) resumes miniquad's AudioContexts and asks for `audioSession = "playback"` or a silent audio to get round iOS's mute switch.
  - Signature: `pub(crate) fn audio_unlocked() -> bool {`
- [`loading_done`](platform.rs) — Tells the page (FFI `iso_loading_done`, answered by `web/adapter.js`) that the download is done: from that moment the touch "Tap to start" waits for counts. It does nothing in native.
  - Signature: `pub(crate) fn loading_done() {`

- [`TouchLayout`](layout.rs), [`RUN_THRESHOLD`](stick.rs) — The guide's glove ([`src/guide`](../guide/mod.md)) uses them too, to show a stick just like the real one.

### `layout.rs`

- [`TouchLayout`](layout.rs) — Screen geometry for one frame: where the stick rests and its radii, in screen pixels.
  - Signature: `pub(crate) struct TouchLayout { pub(crate) rest: (f32, f32), pub(crate) radius: f32, pub(crate) knob_radius: f32 }`
- [`TouchLayout::new`](layout.rs) — The layout for a `width` × `height` viewport: radii scaled with the height (0.75–1.4).
  - Signature: `pub(crate) fn new(width: f32, height: f32) -> Self {`

### `stick.rs`

#### Constants

- [`DEADZONE`](stick.rs) — Deflection below which the stick reads as idle.
  - Declaration: `pub(crate) const DEADZONE: f64 = 0.18;`
- [`RUN_THRESHOLD`](stick.rs) — Deflection at which the run modifier kicks in, mirroring Shift on the keyboard.
  - Declaration: `pub(crate) const RUN_THRESHOLD: f64 = 0.8;`

- [`RUN_RELEASE`](stick.rs) — Deflection below which a running stick goes back to walking: the margin keeps a thumb resting near `RUN_THRESHOLD` from alternating between the two paces.
  - Declaration: `pub(crate) const RUN_RELEASE: f64 = 0.65;`

- [`stick_speed`](stick.rs) — Columns per second the stick asks for: walking speed in proportion up to `RUN_THRESHOLD` and from there to full running speed, without a jump where running starts (it used to go from 2.4 to 3.2 columns/s at once and felt like a jerk).
  - Signature: `pub(crate) fn stick_speed(magnitude: f64) -> f64 {`

#### Types and functions

- [`StickReading`](stick.rs) — What one stick sample produces: the walk vector, the analog magnitude and the run flag.
  - Signature: `pub(crate) struct StickReading { pub(crate) walk: GridPoint, pub(crate) magnitude: f64, pub(crate) run: bool }`
- [`stick_reading`](stick.rs) — Turns a displacement in screen pixels from the centre into the world: it applies the same transformation as the keyboard (`x = across + up`, `y = up - across`), normalises it and gives it the length `stick_speed` asks for relative to the pace's speed (walk or run); `dy` grows downwards, so it is inverted for `up`. `was_running` is the `run` of the previous reading, for the `RUN_RELEASE` margin.
  - Signature: `pub(crate) fn stick_reading(dx: f64, dy: f64, radius: f64, was_running: bool) -> StickReading {`
- [`clamp_offset`](stick.rs) — The knob position for an offset, clamped to `radius` so it never escapes the base.
  - Signature: `pub(crate) fn clamp_offset(dx: f64, dy: f64, radius: f64) -> (f64, f64) {`

### `controls.rs`

#### Constants

- [`HOLD_MS`](controls.rs) — How long the stick must rest in its dead zone before it gathers, in milliseconds.

#### Types and functions

- [`RawTouchPhase`](controls.rs) — The lifecycle phase of one touch, mirroring macroquad's `TouchPhase` without it.
  - Signature: `pub(crate) enum RawTouchPhase { Started, Stationary, Moved, Ended, Cancelled }`
- [`RawTouch`](controls.rs) — One touch as the state machine sees it, in screen pixels.
  - Signature: `pub(crate) struct RawTouch { pub(crate) id: u64, pub(crate) phase: RawTouchPhase, pub(crate) x: f32, pub(crate) y: f32 }`
- [`TouchFrame`](controls.rs) — What the controls ask for this frame: analogue `walk`, `magnitude`, `run`, `jump_pressed` (edge), `jump_held` (the variable jump: the jumping finger is still down) and `gather_held`.
- [`StickView`](controls.rs) — Where the stick is drawn this frame and what it is doing.
- [`TouchControls::new`](controls.rs) — `coarse_pointer` is the platform hint (false on the desktop); the first touch flips it on for the rest.
  - Signature: `pub(crate) fn new(coarse_pointer: bool) -> Self {`
- [`TouchControls::visible`](controls.rs) — Whether the controls are shown: either the platform reports a coarse pointer.
  - Signature: `pub(crate) fn visible(&self) -> bool {`
- [`TouchControls::set_jump_block`](controls.rs) — The rect the game paints the inventory button in: a touch inside it neither jumps nor places the stick.
  - Signature: `pub(crate) fn set_jump_block(&mut self, rect: Option<Rect>) {`
- [`TouchControls::update`](controls.rs) — Advances the state machine with the frame's fingers at the instant `now_ms`: the first `Started` without a joystick places it under the finger; the finger moves the knob; still for `HOLD_MS` it gathers; on releasing the stick the player stops; while the stick moves the player, a new `Started` (outside the inventory rectangle) publishes `jump_pressed` (the double jump with the second one) and, while that finger is down, `jump_held` (variable jump). Returns the `TouchFrame`.
  - Signature: `pub(crate) fn update( &mut self, width: f32, height: f32, touches: &[RawTouch], now_ms: f64, ) -> TouchFrame {`
- [`TouchControls::view`](controls.rs) — Where the stick is drawn: under the finger while one is down, resting in the corner otherwise.
  - Signature: `pub(crate) fn view(&self, width: f32, height: f32) -> StickView {`
- [`TouchControls::draw`](controls.rs) — Paints the plain joystick (circles; the knob orange when running) for when the UI kit is missing; it is not painted while the stick rests idle. No-op when not visible.
  - Signature: `pub(crate) fn draw(&self) {`

## Implementation details

The conversion from `macroquad::input::Touch` and the clock (`get_time`) live in `services::macroquad_adapters::poll`. The tests cover placing under the finger, the fixed base, jumps by a new touch while the joystick moves the player (single and double), the blocked touch on the inventory, cancelling and a second finger. The drawing pass and the real reading of `touches()` depend on macroquad/GPU and are checked in the web build with an emulated phone.


**Camera:** a second finger that touches with the stick still (not pushed) hands both fingers to the camera (`CameraGesture`: displacement of the midpoint and pinch ratio); with the stick pushed, the second finger still jumps.
