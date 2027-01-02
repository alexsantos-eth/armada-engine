# Testbed (client)

This client domain runs the game **from a scene file** instead of from a person at the
keyboard: it reads `scene.json`, builds the world it describes, drives the player through the
same input port the keyboard uses, writes the frames it is asked for to PNG and
answers with a `report.json`. The rules live in
[`iso::testbed`](../../crates/iso/src/testbed/mod.md), and the file and the
disk in the engine ([`iso_engine::testbed`](../../../engine/crates/iso-engine/src/testbed/mod.md)); here is how this game carries out each frame. The user guide is in [docs/TESTBED.md](../../docs/TESTBED.md).

It is started with `--scene <file>` in the native build (`scripts/run-scene.sh scene/scene.json`),
which is also what the `Route::Script` route picks: without overlay, without saving and with the
jetpack available. The web build has no arguments, so it never runs a scene.

Hordes and loose items are off in scenes until one takes a `raid` step (`drive.rs`, `take_raid_step`), so that no existing screenshot changes. `shelf` and `more` move the build list and `row` starts placing a row; `place`, `cancel` and `turn` are the buttons and `hold` keeps the build one pressed. `blast` shows an explosion on a cell that hurts nobody but breaks the trees and rocks near it (`ground_at` finds its ground), and `show` what a blow of the fight looks like (`show_blow`). `wound` has every raider look as if a blow took that damage off it (`wound_all`). The `ail` step leaves the player with a single ailment, to see its camera effect. With the editor open (`maker`) a `raid` step does not turn them on: `place`, `turn`, `hold` and `cancel` move the entity being placed.

Four decisions that are not obvious:

- **The player is driven through the port, not the keyboard.** `ScriptInput` implements
  `iso::services::InputService` like `MacroquadInput`, so physics, animation and
  audio do not notice the difference. That is why this works where injecting events into
  macroquad's canvas does not.
- **The frame's clock is fixed while there is a script** (`SCRIPTED_FRAME_MS`, one step of the
  simulation), not what the window measured. Two runs of the same scene advance the simulation,
  the swell, the dust and the clouds exactly the same, however fast the machine drew.
- **The screenshot is taken after composing the scene**, right after `scene_target.present`, so
  it carries the phase's colour grade and no overlay.
- **The report lists what is seen**, not everything loaded: the chunks the last frame
  drew (`Game::shown`). When an edit did not go in, the report says what was in that cell.

## Public API

### `mod.rs`

#### Re-exports

- [`advance`, `begin`, `begin_with`, `write_shots`, `write_run_shots`](mod.rs) — Open the run, carry out a frame and write its screenshots.
- [`Turn`, `advance_space`, `begin_space`](space_drive.rs) — A space scene: it places the ship and carries out each frame of the flight.
  - Signature: `pub(crate) use space_drive::{Turn, advance_space, begin_space};`
- [`ScriptInput`](input.rs) — The input of one scripted frame.
  - Signature: `pub(crate) use input::ScriptInput;`
- [`ScriptRun`](run.rs) — A scripted run and what it has produced so far.
  - Signature: `pub(crate) use run::ScriptRun;`
- [`SceneFile`](mod.rs) — A scene and the file it came from, which says where its output goes: `from_args` reads the one of `--scene`.
  - Declaration: `pub(crate) type SceneFile = iso_engine::testbed::SceneFile<iso::testbed::ArmadaScenes>;`

### `input.rs`

#### Types

- [`ScriptInput`](input.rs) — The input of a scripted frame, handed over through the same port as the keyboard.
  - Declaration: `pub(crate) struct ScriptInput { pub frame: NormalizedInput }`

### `run.rs`

#### Types

- [`ScriptRun`](run.rs) — A run in flight: the engine's `SceneRun` and the file it goes by.
  - Declaration: `pub(crate) struct ScriptRun { run, file }`

#### Functions and methods

- [`new`](run.rs) — A run of the steps of a file.
  - Signature: `pub(crate) fn new(file: &SceneFile) -> Self {`
- [`frame`](run.rs) — The frame to take now.
  - Signature: `pub(crate) fn frame(&mut self, lit: bool) -> ScriptFrame {`
- [`note`](run.rs) — Records something worth reporting.
- [`keep_shots`](run.rs) — Keeps what is on screen, or records why it could not.
  - Signature: `pub(crate) fn keep_shots(&mut self, names: &[String]) {`
- [`report`](run.rs) — The report of the run as it stands, for the state the client reads off the world.
  - Signature: `pub(crate) fn report(&self, player: Option<ReportPlayer>, entities: Vec<ReportEntity>, phase: &str) -> Report {`
- [`conclude`](run.rs) — Writes the report and prints its summary.
- [`phase_name`](run.rs) — The name a report gives a phase of the day.

### `space_drive.rs`

Glue of the flight (the session is loaded with a GPU), with the pure decision `turn_after` tested apart. `app::run` first looks at whether the scene brings `space`: when it does, `loops::run_space_scripted` flies the script and, when `land` lands the ship, hands the already started `ScriptRun` to `begin_with` so that the rest of the steps run in the planet's world (frames and steps count together).

- [`begin_space`](space_drive.rs) — Opens the flight `setup` describes: the touch controls, the system, the clock and the ship.
  - Signature: `pub(crate) fn begin_space(session: &mut SpaceSession, file: &SceneFile, setup: &SceneSpace) -> ScriptRun {`
- [`advance_space`](space_drive.rs) — Takes the frame that is due: it advances the flight with what the script holds and says whether it has to be drawn (`Frame`, with its screenshots), whether it landed (`Landed`) or whether the script ended in space (`Over`, with the report written).
  - Signature: `pub(crate) fn advance_space(session: &mut SpaceSession, run: &mut ScriptRun) -> Turn {`

### `drive.rs`

Glue with the window and the world: it is checked with real runs (`scripts/run-scene.sh` and `rendering::gpu_check`). `heard` fills
`sounds` and `ambience` of the report with what the mixer was asked for.

#### Functions and methods

- [`begin`](drive.rs) — Opens the run `scene` describes: pins its light, frames its camera.
  - Signature: `pub(crate) fn begin(game: &mut Game, file: &SceneFile) {`
- [`advance`](drive.rs) — The frame the script asks for, carried out: the world changed, the player placed.
  - Signature: `pub(crate) fn advance(game: &mut Game) -> Option<(NormalizedInput, Vec<String>)> {`
- [`begin_with`](drive.rs) — Opens the world part of `run`, which may already have taken its first steps in space.
  - Signature: `pub(crate) fn begin_with(game: &mut Game, scene: &Scene, run: ScriptRun) {`
- [`write_shots`](drive.rs) — Writes the shots this frame asked for, now that the frame is on screen.
  - Signature: `pub(crate) fn write_shots(game: &mut Game, names: &[String]) {`
- [`write_run_shots`](drive.rs) — Writes the shots `names` of `run`, now that the frame is on screen.
  - Signature: `pub(crate) fn write_run_shots(run: &mut ScriptRun, names: &[String]) {`

The scene's header also hands out tools (`tools`, ids `Tools::gain` accepts) besides `carry` and `wallet`.

`raid` steps with `owned` and `guide` touch the buttons of what is built, or of the ship, next to the player, and set the guide to a step, with every lesson learnt (`Lessons::all`); in scenes the guide is off until then. `lesson` teaches a single gesture with the glove (it asks for `touch`, which starts the touch controls with `touch::touch_controls`). A scene that fells or mines declares its tools in `tools`: the player no longer starts with any.

The `raid` step with `give` puts material in the backpack halfway through a scene.
