# Testbed (client)

This client domain runs the game **from a scene file** instead of from a person at the
keyboard: it reads `scene.json`, builds the world it describes, drives the player through the
same input port the keyboard uses, writes the frames it is asked for to PNG and
answers with a `report.json`. The rules live in
[`iso::testbed`](../../crates/iso/src/testbed/mod.md); the file, the window and the
disk are here. The user guide is in [docs/TESTBED.md](../../docs/TESTBED.md).

It is started with `--scene <file>` in the native build (`scripts/run-scene.sh scene/scene.json`),
which is also what the `Route::Script` route picks: without overlay, without saving and with the
jetpack available. The web build has no arguments, so it never runs a scene.

Hordes and loose items are off in scenes until one takes a `raid` step (`drive.rs`, `take_raid_step`), so that no existing screenshot changes. `shelf` and `more` move the build list and `row` starts placing a row; `place`, `cancel` and `turn` are the buttons and `hold` keeps the build one pressed. The `ail` step leaves the player with a single ailment, to see its camera effect. With the editor open (`maker`) a `raid` step does not turn them on: `place`, `turn`, `hold` and `cancel` move the entity being placed.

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

- [`advance`, `begin`, `write_shots`](mod.rs) — Open the run, carry out a frame and write its screenshots.
  - Signature: `pub(crate) use drive::{advance, begin, write_shots};`
- `conclude` writes the report: its `sounds` and `ambience` are what the mixer was asked for (`mixer.played()`, `mixer.bed_level`).
- [`Turn`, `advance_space`, `begin_space`](space_drive.rs) — A space scene: it places the ship and carries out each frame of the flight.
  - Signature: `pub(crate) use space_drive::{Turn, advance_space, begin_space};`
- [`ScriptInput`](input.rs) — The input of one scripted frame.
  - Signature: `pub(crate) use input::ScriptInput;`
- [`ScriptRun`](run.rs) — A scripted run and what it has produced so far.
  - Signature: `pub(crate) use run::ScriptRun;`
- [`load_scene`, `out_dir`, `scene_path`](mod.rs) — Where the scene comes from and where what it produces goes.
  - Signature: `pub(crate) use scene_file::{load_scene, out_dir, scene_path};`

### `scene_file.rs`

#### Functions and methods

- [`scene_argument`](scene_file.rs) — The scene named by `arguments`, if any: the value after `--scene`, or the tail of `--scene=…`.
  - Signature: `pub(crate) fn scene_argument<'a>(arguments: impl Iterator<Item = &'a String>) -> Option<String> {`
- [`scene_path`](scene_file.rs) — The scene this process was asked to run, if it was asked to run one.
  - Signature: `pub(crate) fn scene_path() -> Option<PathBuf> {`
- [`out_dir`](scene_file.rs) — Where a run's output goes: `out` as the scene wrote it when it is absolute, and next.
  - Signature: `pub(crate) fn out_dir(scene: &Path, out: &str) -> PathBuf {`
- [`shot_path`](scene_file.rs) — Where one shot is written, for a name the scene already had checked.
  - Signature: `pub(crate) fn shot_path(out: &Path, name: &str) -> Option<PathBuf> {`
- [`load_scene`](scene_file.rs) — Reads the scene at `path`, saying what is wrong with it rather than panicking.
  - Signature: `pub(crate) fn load_scene(path: &Path) -> Result<Scene, String> {`

#### Constants

- [`SCENE_FLAG`](scene_file.rs) — The argument that runs a scene.
  - Declaration: `pub(crate) const SCENE_FLAG: &str = "--scene";`
- [`REPORT_FILE`](scene_file.rs) — What the report of a run is called.
  - Declaration: `pub(crate) const REPORT_FILE: &str = "report.json";`

### `input.rs`

#### Types

- [`ScriptInput`](input.rs) — The input of a scripted frame, handed over through the same port as the keyboard.
  - Declaration: `pub(crate) struct ScriptInput { pub frame: NormalizedInput }`

### `run.rs`

#### Types

- [`ScriptRun`](run.rs) — A run in flight: the steps left, where its output goes and what it has to tell.
  - Declaration: `pub(crate) struct ScriptRun { script, out, written, notes }`

#### Functions and methods

- [`new`](run.rs) — A run of `scene`'s steps writing into `out`.
  - Signature: `pub(crate) fn new(scene: &Scene, out: PathBuf) -> Self {`
- [`out`](run.rs) — Where this run's shots and report are written.
  - Signature: `pub(crate) fn out(&self) -> &Path {`
- [`frame`](run.rs) — The frame to take now, recording anything the script had to say about it.
  - Signature: `pub(crate) fn frame(&mut self, lit: bool) -> ScriptFrame {`
- [`note`](run.rs) — Records something worth reporting.
  - Signature: `pub(crate) fn note(&mut self, text: String) {`
- [`wrote`](run.rs) — Records a shot that reached the disk.
  - Signature: `pub(crate) fn wrote(&mut self, name: &str) {`
- [`report`](run.rs) — The report of the run as it stands, for the state the client reads off the world.
  - Signature: `pub(crate) fn report(&self, player: Option<ReportPlayer>, entities: Vec<ReportEntity>, phase: BakePhase) -> Report {`
- [`phase_name`](run.rs) — The name a report gives a phase of the day.
  - Signature: `pub(crate) const fn phase_name(phase: BakePhase) -> &'static str {`
- [`summary`](run.rs) — The one line a finished run prints, so a terminal says what happened without opening the report.
  - Signature: `pub(crate) fn summary(report: &Report) -> String {`
- [`shots_asked`](run.rs) — How many shots a scene asks for, so a run can say up front what it is about to write.
  - Signature: `pub(crate) fn shots_asked(scene: &Scene) -> Vec<String> {`

### `space_drive.rs`

Glue of the flight (the session is loaded with a GPU), with the pure decision `turn_after` tested apart. `app::run` first looks at whether the scene brings `space`: when it does, `loops::run_space_scripted` flies the script and, when `land` lands the ship, hands the already started `ScriptRun` to `begin_with` so that the rest of the steps run in the planet's world (frames and steps count together).

- [`begin_space`](space_drive.rs) — Opens the flight `setup` describes: the touch controls, the system, the clock and the ship.
  - Signature: `pub(crate) fn begin_space(session: &mut SpaceSession, scene: &Scene, setup: &SceneSpace, out: PathBuf) -> ScriptRun {`
- [`advance_space`](space_drive.rs) — Takes the frame that is due: it advances the flight with what the script holds and says whether it has to be drawn (`Frame`, with its screenshots), whether it landed (`Landed`) or whether the script ended in space (`Over`, with the report written).
  - Signature: `pub(crate) fn advance_space(session: &mut SpaceSession, run: &mut ScriptRun) -> Turn {`

### `drive.rs`

Glue with the window, the world and the disk: without decisions of its own, it is checked with a
real run (`scripts/run-scene.sh`), by the FILE_STRUCTURE exception for code tied to the GPU
y E/S.

#### Functions and methods

- [`begin`](drive.rs) — Opens the run `scene` describes: pins its light, frames its camera.
  - Signature: `pub(crate) fn begin(game: &mut Game, scene: &Scene, out: PathBuf) {`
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
