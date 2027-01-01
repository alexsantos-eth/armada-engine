# Services

This domain declares the ports for input, audio and interface the client must implement. It sets explicit limits between game rules and outside effects through traits and exchange types.

Interfaces must be small, about capabilities, and not leak backend types. Concrete implementations live in the clients or in infrastructure adapters.

It holds no visual logic and no direct access to the platform. Changes to a port must come with contract tests in its consumers.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `audio.rs`

#### Internal functions

- [`play`](audio.rs) — Plays a one-shot sound.
  - Signature: `fn play(&mut self, event: SoundEvent);`

- `play_with_volume` — Plays a one-shot sound scaled to `volume` (0.0..=1.0). The default implementation ignores the volume and hands over to `play`.
  - Signature: `fn play_with_volume(&mut self, event: SoundEvent, volume: f64) { ... }`

- `play_loop` — Replaces the current loop with `sound` (`None` stops it). The default implementation does nothing.
  - Signature: `fn play_loop(&mut self, sound: Option<SoundLoop>) { ... }`

- `set_ambient` — Keeps the background `sound` (`AmbientLoop`) playing at `volume` (0.0..=1.0), or silent at `0.0`. The default implementation does nothing.
  - Signature: `fn set_ambient(&mut self, sound: AmbientLoop, volume: f64) { ... }`

- `set_volume` — Sets the master volume (0.0..=1.0).
  - Signature: `fn set_volume(&mut self, volume: f64);`

The exchange types are `SoundEvent` (`Jump`, `AirJump`, `Land`, `Footstep`, `Climb`, `Skid`, `HarvestHit`, `HarvestFell`, `ItemDrop`, `ItemCollect`, the twenty-four of combat (`Throw`, `DartShot`, `BoulderShot`, `BoulderBurst`, `RaiderHit`, `RaiderFall`, `SparkCollect`, `PlayerHurt`, `PlayerFall`, `LevelUp`, `Upgrade`, `RaidHorn`, `RaidCleared`, `TowerBuild`, `GateSwing`, `TowerFall`, `WispLeap`, `WispStrike`, `RaiderBurst`, `TowerReady`, `Nova`, `FlameBreath`, `Bolt`, `Boon`), `InventoryOpen`, `InventoryClose`, `RabbitHop`, `CrabStep`, `BirdCall(n)` with `n < BIRD_CALLS`; it is `Copy`), `SoundLoop` (`Walk(Footing)`, `Run(Footing)`, `Jetpack`), `Footing` (`Grass`, `Sand`, `Dirt`, `Stone`; `Footing::of` groups terrain surfaces by how they sound: road and stairs are `Stone`, earth is `Dirt`, water has none) and `AmbientLoop` (`Wind`, `Geyser`), the backgrounds that all play at once, each at its own volume.

#### Functions and methods

- [`Footing::of`](audio.rs) — How walking on `surface` sounds; `None` on water, where nobody walks.
  - Signature: `pub fn of(surface: TerrainMaterial) -> Option<Self> {`

#### Constants

- [`BIRD_CALLS`](audio.rs) — How many different bird phrases the client bundles.
  - Declaration: `pub const BIRD_CALLS: u8 = 3;`

### `soundscape.rs`

How loud the world sounds from where the player is. Pure; the client gathers the sources (`src/game/soundscape.rs`) and plays them.

- `distance_gain(distance)` — `1.0` up to `HEARING_NEAR` (1.5 columns), then falls with the square of what is left to `0.0` at `HEARING_FAR` (12 columns).
- `distance(a, b)` — Columns between two points of the grid.
- `combined(gains)` — Several sources of a kind heard together, `1 − Π(1 − g)`: two fires sound louder than one without ever passing `1.0`.
- `ease_volume(current, target, elapsed_ms)` — A background on the way to its level, with half-life `AMBIENT_EASE_HALF_LIFE_MS` (180 ms), so that what enters the screen or a gust grows instead of jumping.
- `wind_level(strength, time_ms)` — The wind by the biome's `windStrength`, with slow gusts.
- `bird_level(phase)` — How much the birds sing: most at dawn, less by day, little at dusk, nothing at night.
- `bird_call_due(level, elapsed_ms, since_last_ms, roll)` — Whether a bird calls now: never before `BIRD_CALL_GAP_MS` (two minutes) since the last one, and past that gap with a probability per minute of `BIRD_CALLS_PER_MINUTE` times `level`. With many trees at dawn there is a call every three minutes or so; with few, farther apart. Birds are not a continuous background.
- `geyser_level(gain, blow)` — A geyser: `GEYSER_QUIET` of the volume while it only steams, full at the height of the eruption.
- `footfall_of(kind)` and `footfall_sounds(before, npcs, listener)` — Each animal's footstep, by its species (`Npc::species`), and those of the ones that stepped since `before` (ids and `Npc::footfalls`): one per kind, at the volume of the nearest, so that a herd does not pile up; the ones out of hearing are left out.
- Constants: `HEARING_NEAR`, `HEARING_FAR`, `AMBIENT_EASE_HALF_LIFE_MS`, `BIRDS_PER_TREE` (what one tree adds to the singing), `BIRD_CALL_GAP_MS`, `BIRD_CALLS_PER_MINUTE`, `GEYSER_QUIET`.

#### Functions and methods

- [`distance_gain`](soundscape.rs) — How loud a source `distance` columns away sounds, from `1.0` within [`HEARING_NEAR`] down.
  - Signature: `pub fn distance_gain(distance: f64) -> f64 {`
- [`distance`](soundscape.rs) — Columns between two points of the grid.
  - Signature: `pub fn distance(a: GridPoint, b: GridPoint) -> f64 {`
- [`combined`](soundscape.rs) — The level of several sources of one kind heard together: each adds.
  - Signature: `pub fn combined(gains: impl IntoIterator<Item = f64>) -> f64 {`
- [`ease_volume`](soundscape.rs) — A bed's level `elapsed_ms` after it was at `current`, on its way to `target`.
  - Signature: `pub fn ease_volume(current: f64, target: f64, elapsed_ms: f64) -> f64 {`
- [`wind_level`](soundscape.rs) — How loud the wind blows for a biome of `strength` (its `windStrength`, about 1.5 to 5).
  - Signature: `pub fn wind_level(strength: f64, time_ms: f64) -> f64 {`
- [`bird_level`](soundscape.rs) — How much the birds sing in `phase`: most at dawn, less through the day, a few at sunset and none at night.
  - Signature: `pub fn bird_level(phase: BakePhase) -> f64 {`
- [`bird_call_due`](soundscape.rs) — Whether a bird sings now: never within [`BIRD_CALL_GAP_MS`] of the last call (`since_last_ms`).
  - Signature: `pub fn bird_call_due(level: f64, elapsed_ms: f64, since_last_ms: f64, roll: f64) -> bool {`
- [`geyser_level`](soundscape.rs) — A geyser's level from its distance gain and how hard it is blowing (`0.0..=1.0`).
  - Signature: `pub fn geyser_level(gain: f64, blow: f64) -> f64 {`
- [`waves_level`](soundscape.rs) — How loud the surf sounds `nearest` columns from the water (`None` when there is none about).
  - Signature: `pub fn waves_level(nearest: Option<f64>) -> f64 {`
- [`crickets_sing`](soundscape.rs) — Whether crickets chirp in `phase`: only at night.
  - Signature: `pub fn crickets_sing(phase: BakePhase) -> bool {`
- [`cricket_call_due`](soundscape.rs) — Whether a cricket calls now: never within [`CRICKET_CALL_GAP_MS`] of the last call (`since_last_ms`).
  - Signature: `pub fn cricket_call_due(elapsed_ms: f64, since_last_ms: f64, roll: f64) -> bool {`
- [`flies_level`](soundscape.rs) — The buzz of a swarm `distance` columns away: it only carries a short way.
  - Signature: `pub fn flies_level(distance: f64) -> f64 {`
- [`footfall_of`](soundscape.rs) — The sound an animal of `kind` makes when it sets a step down.
  - Signature: `pub fn footfall_of(kind: NpcKind) -> Option<SoundEvent> {`
- [`footfall_sounds`](soundscape.rs) — The footfalls of the animals that set a step down since `before` (their ids and [`Npc::footfalls`] then).
  - Signature: `pub fn footfall_sounds<'a>( before: &[(u64, u32)], npcs: impl IntoIterator<Item = &'a Npc>, listener: GridPoint, ) -> Vec<(SoundEvent, f64)> {`

#### Constants

- [`HEARING_NEAR`](soundscape.rs) — Columns within which a source sounds at its full volume.
  - Declaration: `pub const HEARING_NEAR: f64 = 1.5;`
- [`HEARING_FAR`](soundscape.rs) — Columns beyond which a source is not heard at all.
  - Declaration: `pub const HEARING_FAR: f64 = 12.0;`
- [`AMBIENT_EASE_HALF_LIFE_MS`](soundscape.rs) — Real milliseconds a bed takes to cover half the way to a new level.
  - Declaration: `pub const AMBIENT_EASE_HALF_LIFE_MS: f64 = 180.0;`
- [`BIRDS_PER_TREE`](soundscape.rs) — What one tree adds to the birdsong at its full volume: a stand of trees sings, one tree barely does.
  - Declaration: `pub const BIRDS_PER_TREE: f64 = 0.22;`
- [`BIRD_CALL_GAP_MS`](soundscape.rs) — Least real time between two bird calls, however many trees there are: two minutes, so a call is an event.
  - Declaration: `pub const BIRD_CALL_GAP_MS: f64 = 120_000.0;`
- [`BIRD_CALLS_PER_MINUTE`](soundscape.rs) — Chance a minute, past the gap and at full birdsong (a grove close by at dawn), that a bird sings.
  - Declaration: `pub const BIRD_CALLS_PER_MINUTE: f64 = 1.0;`
- [`GEYSER_QUIET`](soundscape.rs) — Geyser level while it only steams, as a share of its level at the height of a burst.
  - Declaration: `pub const GEYSER_QUIET: f64 = 0.3;`
- [`WAVES_REACH`](soundscape.rs) — Columns from the water within which the surf is heard.
  - Declaration: `pub const WAVES_REACH: f64 = 8.0;`
- [`WAVES_LOUDEST`](soundscape.rs) — Loudest the surf gets, at the water's edge.
  - Declaration: `pub const WAVES_LOUDEST: f64 = 0.7;`
- [`CRICKET_CALL_GAP_MS`](soundscape.rs) — Least real time between two cricket calls: 40 seconds.
  - Declaration: `pub const CRICKET_CALL_GAP_MS: f64 = 40_000.0;`
- [`CRICKET_CALLS_PER_MINUTE`](soundscape.rs) — Chance a minute, past the gap, that a cricket calls.
  - Declaration: `pub const CRICKET_CALLS_PER_MINUTE: f64 = 1.5;`
- [`FLIES_HEARING_SCALE`](soundscape.rs) — How far a swarm of flies carries, as a share of how far other sources do.
  - Declaration: `pub const FLIES_HEARING_SCALE: f64 = 2.0;`

### `input.rs`

#### Internal functions

- [`poll`](input.rs) — Polls the current input state. Called once per frame.
  - Signature: `fn poll(&mut self) -> NormalizedInput;`
  - `NormalizedInput` carries `walk`, `jump_pressed`, `jump_held`, `run`, `jetpack_pressed` and `gather_held` (the harvest key held: work on what is within reach advances while it is held). `jetpack_pressed` is the press of the key that puts the jetpack on, not a hold: the client toggles the gear with it, and flying is holding the jump key.

### `ui.rs`

#### Internal functions

- [`push`](ui.rs) — Pushes an event to the UI layer.
  - Signature: `fn push(&mut self, event: UiEvent);`
