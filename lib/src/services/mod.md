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

- [`poll`](macroquad_adapters.rs) — Reads the keyboard and the fingers (the engine's `read_touches`), advances the touch controls (`TouchControls::update`), adds the keyboard's vector to the analogue one without going over length 1 (`add_walks`), and publishes the normalised input. `jump_pressed`, `jump_held` and `run` combine both sources; `gather_held` is `E` held; `jetpack_pressed` is the press of `J` (a press, not a hold: the client toggles the gear with it).
  - Signature: `fn poll(&mut self) -> NormalizedInput {`
  - MacroquadInput is `pub struct MacroquadInput<'a> { pub touch: &'a mut TouchControls }`: the caller (`game::frame::update`) lends its `TouchControls` to the input pass.

- `SOUND_FILES`, `LOOP_FILES` and `AMBIENT_FILES` — Fixed mapping event/loop/background → WAV generated in `content/sounds/` (the one-shots, including the two inventory touches and three bird phrases `BirdCall(0..3)`; 9 loops: walking and running for each `Footing` plus the jetpack; 2 backgrounds: wind and geyser). A test checks that each WAV exists and has its `.strudel` in `music/`.
- `FILES` — Those three lists for the engine's `SoundFiles`, where each file is fetched from and what also comes at higher notes: the pick-up chime, up to `MAX_PITCH` semitones.
- [`sound_path`](macroquad_adapters.rs) — Resolves a sound's path: `./content/…` in WASM and `app::asset_path` in native (development: path relative to the CWD; `.app`: `Contents/Resources`).

- `MacroquadAudio` — The port `AudioService` over the engine's `Mixer` (`iso_engine::audio`), which loads, plays, repeats and mixes. `default` has no sounds: it remembers what was asked for (`mixer.played()`), for the tests. `play_pitched` plays the sound as it is when it has no raised copy.
  - `mixer.bed_level` is the volume a background plays at; the testbed writes it in `report.json` (`ambience`).
- [`load`](macroquad_adapters.rs) — Loads the effects and the loops at once; the beds, the largest WAVs, arrive later and `Game::update_soundscape` takes them in with `mixer.poll`. A file that does not load logs a warning and stays silent.
  - Signature: `pub async fn load() -> Self {`

- [`push`](macroquad_adapters.rs) — Adds the received value to the collection or sequence.
  - Signature: `fn push(&mut self, event: UiEvent) {`
