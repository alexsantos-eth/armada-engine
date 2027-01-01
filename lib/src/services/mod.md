# Services

This client domain implements with Macroquad the ports for input, audio, interface and chunk loading declared by `iso::services`. It gathers the contact with the platform so that the simulation can depend on interfaces and not on concrete APIs.

Each adapter must keep the meaning of the trait it implements and turn backend errors into results the client understands. Macroquad dependencies must not escape to the domain modules.

`SOUND_FILES` ties each `SoundEvent` to its WAV in `content/sounds/`, including those of combat and that of the opening gate (`GateSwing`).

It adds no game rules to the ports. Policies and decisions still live in the `iso` crate.

Keys are read by actions of [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), never by `KeyCode`; the ones this document names are the default ones.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `macroquad_adapters.rs`

#### Internal functions

- [`touch_phase`](macroquad_adapters.rs) — Turns the phase of `macroquad::input::Touch` into the raw phase `touch::TouchControls` understands.
  - Signature: `const fn touch_phase(phase: TouchPhase) -> RawTouchPhase {`
- [`poll`](macroquad_adapters.rs) — Reads the keyboard and the fingers (converted from `macroquad::input::Touch` to `RawTouch`), advances the touch controls (`TouchControls::update`), adds the keyboard's vector to the analogue one, clamped to length 1, and publishes the normalised input. `jump_pressed`, `jump_held` and `run` combine both sources; `gather_held` is `E` held; `jetpack_pressed` is the press of `J` (a press, not a hold: the client toggles the gear with it).
  - Signature: `fn poll(&mut self) -> NormalizedInput {`
  - MacroquadInput is `pub struct MacroquadInput<'a> { pub touch: &'a mut TouchControls }`: the caller (`game::frame::update`) lends its `TouchControls` to the input pass.

- `SOUND_FILES`, `LOOP_FILES` and `AMBIENT_FILES` — Fixed mapping event/loop/background → WAV generated in `content/sounds/` (the one-shots, including the two inventory touches and three bird phrases `BirdCall(0..3)`; 9 loops: walking and running for each `Footing` plus the jetpack; 2 backgrounds: wind and geyser). A test checks that each WAV exists and has its `.strudel` in `music/`.
- `load_sounds` — Loads one of those lists at once (in groups of `join_in_groups`); a file that does not load warns and stays silent.
- `beds_to_start` — Which beds should already have been playing when their sound arrived, and at what level.
- `AMBIENT_SILENCE` — Below this volume a background stops instead of playing inaudibly.
- `EVENTS_KEPT` — Limit of the `events` log; when full the oldest half is thrown away.
- [`sound_path`](macroquad_adapters.rs) — Resolves a sound's path: `./content/…` in WASM and `app::asset_path` in native (development: path relative to the CWD; `.app`: `Contents/Resources`).

- `ambient_level` — The volume a background is playing at now; `0.0` when stopped. `Game::update_soundscape` uses it as the starting point of the easing, and the testbed writes it in `report.json` (`ambience`).
- `set_ambient` — Starts looping, adjusts or stops the background by the volume asked for; each background is independent and plays at the same time as the player's loop.
- [`load`](macroquad_adapters.rs) — Loads the effects and the loops at once; the ambient beds (wind and geyser, the largest WAVs) are downloaded in the background and picked up by `poll_ambient`. A file that does not load logs a warning and that event stays silent, as before.
  - Signature: `pub async fn load() -> Self {`
- [`poll_ambient`](macroquad_adapters.rs) — Takes the ambient beds in once they have loaded, starting any that was already meant to be audible.
  - Signature: `pub fn poll_ambient(&mut self) {`
  - Signature: `pub async fn load() -> Self {`
- [`default`](macroquad_adapters.rs) — `Default`: an adapter without sounds (events recorded, in silence) for the tests.
  - Signature: `fn default() -> Self {`
- [`effective_volume`](macroquad_adapters.rs) — The effective loudness of a one-shot played at `gain` (0.0..=1.0), scaled by the master volume.
  - Signature: `fn effective_volume(&self, gain: f64) -> f32 {`
- [`stop_current_loop`](macroquad_adapters.rs) — Stops the current loop, if any, and forgets which it was.
  - Signature: `fn stop_current_loop(&mut self) {`

- [`play`](macroquad_adapters.rs) — Records `event` and plays its WAV (when loaded) at the master volume.
  - Signature: `fn play(&mut self, event: SoundEvent) {`
- [`play_with_volume`](macroquad_adapters.rs) — Like `play`, with the WAV also scaled by `volume` (0.0..=1.0); landing uses it, whose intensity follows the impact.
  - Signature: `fn play_with_volume(&mut self, event: SoundEvent, volume: f64) {`
- [`play_loop`](macroquad_adapters.rs) — Replaces the current loop (silence with `None`) with that of `sound`; repeating the same loop is a no-op.
  - Signature: `fn play_loop(&mut self, sound: Option<SoundLoop>) {`
- [`set_volume`](macroquad_adapters.rs) — Sets the master volume in `0.0..=1.0` and applies it to the loop being played and to the backgrounds playing.
  - Signature: `fn set_volume(&mut self, volume: f64) {`

- [`push`](macroquad_adapters.rs) — Adds the received value to the collection or sequence.
  - Signature: `fn push(&mut self, event: UiEvent) {`

#### Functions and methods

- [`MacroquadAudio::ambient_level`](macroquad_adapters.rs) — The level bed `sound` plays at now; `0.0` when it is stopped.
  - Signature: `pub fn ambient_level(&self, sound: AmbientLoop) -> f64 {`
