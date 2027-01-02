# Testbed

This portable domain holds the rules of a **scripted run**: what a `scene.json`
describes, what its edits do to the world and what it
answers with. The format, the order of the steps and the report come from
[`iso_engine_core::testbed`](../../../../../engine/crates/iso-engine-core/src/testbed/mod.md); here is what this game adds to them, as
`ArmadaScenes`. It exists so that an AI (or anyone) can try the game without touching the
keyboard: write a file, run a command, and get PNG screenshots and a report.

The split is the usual one: the decisions live here, tested without a window; the client
([`src/testbed/`](../../../../src/testbed/mod.md)) reads the file, carries out each frame and
writes the PNGs. The user guide is in [docs/TESTBED.md](../../../../docs/TESTBED.md).

`modes` and `settings` keep the mode choice and the key settings on screen; `signIn`, the dialog that offers signing in with Google; `paused`, the menu the game goes back to after the guide.

Three decisions that are not obvious (the last two are the engine's):

- **Edits have no rules of their own.** An `edit` of the script is turned into a `MakerBrush` and
  applied with `iso::maker::apply_brush` to an `EditedWorld`, the same stroke the hand makes in `/maker`. So what a
  scene describes and what is built by hand land the same way, and an entity the editor would
  reject is rejected by the script too.
- **A step either ends the frame or does not.** Those that only change the world (`phase`,
  `teleport`, `edit`) are taken on the way and the machine goes on to the next within the same
  frame; those that move the player, let time pass or take a shot (`walk`, `jump`, `jetpack`,
  `gather`, `wait`, `shot`) end it; `trade` (a merchant's shop) does not: it travels in the next step's frame. A `shot` right after a `gather` keeps holding the harvest key, so that the screenshot shows the strike halfway and not the player standing. That is why a `shot` is never tainted by the step after it.
- **`settle` does not count seconds, it waits for the light to be up to date.** The client answers
  whether what is on screen is generated and has its shadows baked and blended; the script repeats
  the frame until it is. That was the problem that made `/maker` screenshots useless, where the
  bake takes a few seconds. A `phase`, a `teleport`, an `edit` or any step that takes no time, right before it, makes it wait for
  at least one more frame, so the screenshot never shows the light of before. The frame budget (`maxFrames`) bounds it all the same, and
  the report says that it ran out.

## Public API

### `mod.rs`

#### Re-exports

- [`apply_edit`](mod.rs) — The scene's edits over the world.
  - Signature: `pub use apply::apply_edit;`
- [`Report`, `ReportEntity`, `ReportPlayer`, `SceneRun`](mod.rs) — The engine's: what a run answers with, and the run itself.
  - Signature: `pub use iso_engine_core::testbed::{Report, ReportEntity, ReportPlayer, SceneRun};`
- [`ReportSpace`, `entities_in`, `player_of`, `refusal_note`](mod.rs) — What this game puts in the report.
- [`ArmadaScenes`, `Scene`, `SceneStep`, `SceneExtras`, `SceneAct`, `SceneEdit`, `ScenePhase`, …](mod.rs) — What the scenes of this game may say.
- [`ScriptFrame`](mod.rs) — A frame of the engine's script, sorted by who carries it out in the client.
- [`stage_space`](mod.rs) — The placing of the ship of a flight.

### `scene.rs`

#### Types

- [`SceneWorld`](scene.rs) — What opens a run: `procedural` (the streamed world) or `blank` (a flat chunk of grass, like the editor).
  - Declaration: `pub enum SceneWorld { Procedural, Blank }`
- [`ScenePhase`](scene.rs) — A phase of the day a scene can pin the light to.
  - Declaration: `pub enum ScenePhase { Dawn, Day, Sunset, Night }`
- [`SceneEdit`](scene.rs) — One change to the world, in the terms the editor's brush already understands.
  - Declaration: `pub enum SceneEdit { Raise, Lower, Surface, Tint, Top, Place, Erase }`
- [`SceneStep`](scene.rs) — One step of a run, in the order the scene lists them.
  - Declaration: `pub type SceneStep = iso_engine_core::testbed::Step<ArmadaScenes>;`
- [`SceneAct`](scene.rs) — The steps only this game has; `frames` says how long each lasts, and a `Gather` goes on through the shot after it.
  - Declaration: `pub enum SceneAct { Jetpack, Gather, Trade, Pack, Raid, Minimap, Clock, Fly, Land }`
- [`ScenePack`](scene.rs) — What the player does with the backpack's panel: `Open`, `Items`, `Tools`, `Build`, `Close`.
- [`SceneRaid`](scene.rs) — What a scene does with the hordes and the defences: `Start`, `Build`, `Upgrade`, `Boon`, `Blast` (an explosion for show on a cell, in tenths of a column: it breaks what is near but hurts nobody), `Wound` (every raider looks hit for that damage, critical or not, and keeps its health), `Show` (what a blow of the fight looks like, a `SceneBlow`), `Ail`, `Give` (material into the backpack), `Learn`, `Pick`, `Shelf`, `More` and `Row` (the build list), `Put` (puts something from it for free), `Turn`, `Hold`, `Place` and `Cancel` (the placing buttons), `Owned` (the buttons of what is built next to the player, or of the ship, [`SceneOwned`](scene.rs): `open`, `raise`, `raze`, `close`), `Guide` (sets the guide to a step) and `Lesson` (teaches that gesture with the glove and no other). It goes in `ScriptFrame::raid`.
- [`SceneBlow`](scene.rs) — A blow of the fight a scene can show on its own: `Stone`, `Dart`, `Scorch`, `Storm`, `Bolt`, `Breath`, `Pulse`, `Nova`, `Hard`, `Burst`.
- [`SceneTrade`](scene.rs) — What the player does at a shop: `Open`, `Sell`, `Buy`, `Up`, `Down`, `Confirm`, `Close`.
- [`SceneSpace`](scene.rs) — Where a scene starts a flight through space: the system, the ship's pose and the clock.
- [`SceneFly`](scene.rs) — Steering held for a number of frames of a flight.
- [`SceneCarry`](scene.rs) — Units of an item the scripted player starts out carrying.
- [`ArmadaScenes`](scene.rs) — What the scenes of this game are made of (`SceneKind` of the engine). Its `check` refuses an edit that repeats zero times and a clock of a flight that is not finite.
- [`SceneExtras`](scene.rs) — The fields of the header that only this game has, in `Scene::extras`: `world`, `centre`, `carry`, `tools`, `wallet`, `touch`, `lite`, `maker`, `space`…
- [`Scene`](scene.rs) — One scripted run, as `scene.json` describes it. `Scene::parse` reads it, and refuses unknown fields and screenshot names that leave the output folder.
  - Declaration: `pub type Scene = iso_engine_core::testbed::Scene<ArmadaScenes>;`

#### Functions and methods

- [`bake`](scene.rs) — The bake phase this one names.
  - Signature: `pub const fn bake(self) -> BakePhase {`
- [`at`](scene.rs) — The cell this edit works on.
  - Signature: `pub const fn at(&self) -> [i32; 2] {`
- [`times`](scene.rs) — How many strokes this edit takes.
  - Signature: `pub const fn times(&self) -> u32 {`
### `space.rs`

- [`stage_space`](space.rs) — Leaves the `SpaceState` as the `space` header asks: the system, the clock and the ship (`approach`, `gate`, `belt` or `ship`, with `facing` on top). Returns the notes on what it could not honour (a planet or a belt that does not exist).
  - Signature: `pub fn stage_space(state: &mut SpaceState, setup: &SceneSpace) -> Vec<String> {`

### `script.rs`

- [`ScriptFrame`](script.rs) — What a scripted frame does, made `From` the engine's: the player's input, the phase, the teleport, the edits, the heading and the action of a flight (`ship`, `land`), the screenshots and whether the run has ended. The `SceneAct`s go to the field of who carries them out.
  - Declaration: `pub struct ScriptFrame { input, phase, teleport, edits, trade, pack, raid, minimap, clock, ship, land, shots, done }`

### `apply.rs`

#### Functions and methods

- [`blueprint_index`](apply.rs) — Where a blueprint is in the catalog, by the name the scene calls it, turned a quarter turn when asked.
  - Signature: `pub fn blueprint_index(catalog: &EntityCatalog, id: &str, turned: bool) -> Result<usize, String> {`
- [`brush_for`](apply.rs) — The brush that takes `edit`, for a catalog that holds its blueprint.
  - Signature: `pub fn brush_for(catalog: &EntityCatalog, edit: &SceneEdit) -> Result<MakerBrush, String> {`
- [`apply_edit`](apply.rs) — Applies an edit as many times as it asks and answers with the most telling stroke; `Nothing` means the cell rejected it or already was like that, and an `Err` that the scene is badly written.
  - Signature: `pub fn apply_edit(manager: &mut ChunkManager, dressing: &mut Dressing, edit: &SceneEdit) -> Result<MakerStroke, String> {`

### `report.rs`

#### Types

- [`ReportSpace`](report.rs) — Where the ship of a flight ended: system, position, hull, verb of the action button and time. It goes in the report as `space`, only in runs that flew.

#### Functions and methods

- [`refusal_note`](report.rs) — What the report says about an edit that changed nothing, with the state of the cell (surface, elevation and what stands on it) so that the scene can be fixed without opening the game.
  - Signature: `pub fn refusal_note(at: [i32; 2], column: Option<TerrainColumn>, standing: Option<&str>) -> String {`
- [`player_of`](report.rs) — The player's own line of the report.
  - Signature: `pub fn player_of(x: f64, y: f64, elevation: f64) -> ReportPlayer {`
- [`entities_in`](report.rs) — What stands in `chunks`, sorted by cell so two runs of the same scene answer the same way.
  - Signature: `pub fn entities_in(manager: &ChunkManager, chunks: &[ChunkCoord]) -> Vec<ReportEntity> {`
