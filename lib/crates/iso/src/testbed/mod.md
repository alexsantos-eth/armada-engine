# Testbed

This portable domain holds the rules of a **scripted run**: what a `scene.json`
describes, what its edits do to the world, how its steps follow one another and what it
answers with. It exists so that an AI (or anyone) can try the game without touching the
keyboard: write a file, run a command, and get PNG screenshots and a report.

The split is the usual one: the decisions live here, tested without a window; the client
([`src/testbed/`](../../../../src/testbed/mod.md)) reads the file, carries out each frame and
writes the PNGs. The user guide is in [docs/TESTBED.md](../../../../docs/TESTBED.md).

`modes` and `settings` keep the mode choice and the key settings on screen; `signIn`, the dialog that offers signing in with Google; `paused`, the menu the game goes back to after the guide.

Three decisions that are not obvious:

- **Edits have no rules of their own.** An `edit` of the script is turned into a `MakerBrush` and
  applied with `iso::maker::apply_brush`, the same stroke the hand makes in `/maker`. So what a
  scene describes and what is built by hand land the same way, and an entity the editor would
  reject is rejected by the script too.
- **A step either ends the frame or does not.** Those that only change the world (`phase`,
  `teleport`, `edit`) are taken on the way and the machine goes on to the next within the same
  frame; those that move the player, let time pass or take a shot (`walk`, `jump`, `jetpack`,
  `gather`, `wait`, `shot`) end it; `trade` (a merchant's shop) does not: it travels in the next step's frame. A `shot` right after a `gather` keeps holding the harvest key, so that the screenshot shows the strike halfway and not the player standing. That is why a `shot` is never tainted by the step after it.
- **`settle` does not count seconds, it waits for the light to be up to date.** The client answers
  whether what is on screen is generated and has its shadows baked and blended; the script repeats
  the frame until it is. That was the problem that made `/maker` screenshots useless, where the
  bake takes a few seconds. The frame budget (`maxFrames`) bounds it all the same, and
  the report says that it ran out.

## Public API

### `mod.rs`

#### Re-exports

- [`apply_edit`](mod.rs) — The scene's edits over the world.
  - Signature: `pub use apply::apply_edit;`
- [`Report`, `ReportEntity`, `ReportPlayer`, `entities_in`, `player_of`, `refusal_note`](mod.rs) — What a run answers with.
  - Signature: `pub use report::{Report, ReportEntity, ReportPlayer, entities_in, player_of, refusal_note};`
- [`Scene`, `SceneEdit`, `ScenePhase`, `SceneStep`, `SceneWorld`, …](mod.rs) — The `scene.json` schema.
  - Signature: `pub use scene::{Scene, SceneEdit, ScenePhase, SceneStep, SceneWorld, is_shot_name, parse_scene};`
- [`SceneSpace`, `SceneFly`, `stage_space`, `ReportSpace`](mod.rs) — The `space` header of a scene, the `fly` step, the placing of the ship and the part of the report about the flight.
  - Signature: `pub use space::stage_space;`
- [`Script`, `ScriptFrame`](mod.rs) — The machine that decides what each frame does.
  - Signature: `pub use script::{Script, ScriptFrame};`

### `scene.rs`

#### Types

- [`SceneWorld`](scene.rs) — What opens a run: `procedural` (the streamed world) or `blank` (a flat chunk of grass, like the editor).
  - Declaration: `pub enum SceneWorld { Procedural, Blank }`
- [`ScenePhase`](scene.rs) — A phase of the day a scene can pin the light to.
  - Declaration: `pub enum ScenePhase { Dawn, Day, Sunset, Night }`
- [`SceneEdit`](scene.rs) — One change to the world, in the terms the editor's brush already understands.
  - Declaration: `pub enum SceneEdit { Raise, Lower, Surface, Tint, Top, Place, Erase }`
- [`SceneStep`](scene.rs) — One step of a run, in the order the scene lists them.
  - Declaration: `pub enum SceneStep { Walk, Jump, Jetpack, Gather, Wait, Settle, Teleport, Phase, Edit, Trade, Pack, Fly, Land, Shot }`
- [`ScenePack`](scene.rs) — What the player does with the backpack's panel: `Open`, `Items`, `Tools`, `Build`, `Close`.
- [`SceneRaid`](scene.rs) — What a scene does with the hordes and the defences: `Start`, `Build`, `Upgrade`, `Boon`, `Ail`, `Give` (material into the backpack), `Learn`, `Pick`, `Shelf`, `More` and `Row` (the build list), `Put` (puts something from it for free), `Turn`, `Hold`, `Place` and `Cancel` (the placing buttons), `Owned` (the buttons of what is built next to the player, or of the ship, [`SceneOwned`](scene.rs): `open`, `raise`, `raze`, `close`), `Guide` (sets the guide to a step) and `Lesson` (teaches that gesture with the glove and no other). It goes in `ScriptFrame::raid`.
- [`SceneTrade`](scene.rs) — What the player does at a shop: `Open`, `Sell`, `Buy`, `Up`, `Down`, `Confirm`, `Close`.
- [`SceneSpace`](scene.rs) — Where a scene starts a flight through space: the system, the ship's pose and the clock.
- [`SceneFly`](scene.rs) — Steering held for a number of frames of a flight.
- [`SceneCarry`](scene.rs) — Units of an item the scripted player starts out carrying.
- [`Scene`](scene.rs) — One scripted run, as `scene.json` describes it.
  - Declaration: `pub struct Scene { world, seed, centre, window, zoom, phase, player, carry, tools, no_gadgets, wallet, touch, lite, edits, steps, out, max_frames }` (`carry`: items the player starts with; `tools`: extra tools by id; `wallet`: their coins; `lite`: draws with the half-size art of phones; `space`: the header of a space scene)

#### Functions and methods

- [`bake`](scene.rs) — The bake phase this one names.
  - Signature: `pub const fn bake(self) -> BakePhase {`
- [`at`](scene.rs) — The cell this edit works on.
  - Signature: `pub const fn at(&self) -> [i32; 2] {`
- [`times`](scene.rs) — How many strokes this edit takes.
  - Signature: `pub const fn times(&self) -> u32 {`
- [`ends_the_frame`](scene.rs) — Whether this step ends the frame it is taken in: anything that moves the player, lets time pass.
  - Signature: `pub const fn ends_the_frame(&self) -> bool {`
- [`default_steps`](scene.rs) — The steps an empty scene takes: settle the light, then one shot named after the scene.
  - Signature: `pub fn default_steps() -> Vec<SceneStep> {`
- [`is_shot_name`](scene.rs) — Whether `name` is a shot the run may write: a plain file name ending in `.png`, with no directory of its own.
  - Signature: `pub fn is_shot_name(name: &str) -> bool {`
- [`parse_scene`](scene.rs) — Reads a scene and says what is wrong with it instead of panicking; it rejects unknown fields and screenshot names that leave the output folder.
  - Signature: `pub fn parse_scene(json: &str) -> Result<Scene, String> {`

#### Constants

- [`DEFAULT_MAX_FRAMES`](scene.rs) — The most frames a run may take when the scene does not say: thirty seconds at the fixed step, enough.
  - Declaration: `pub const DEFAULT_MAX_FRAMES: u32 = 600;`

### `space.rs`

- [`stage_space`](space.rs) — Leaves the `SpaceState` as the `space` header asks: the system, the clock and the ship (`approach`, `gate`, `belt` or `ship`, with `facing` on top). Returns the notes on what it could not honour (a planet or a belt that does not exist).
  - Signature: `pub fn stage_space(state: &mut SpaceState, setup: &SceneSpace) -> Vec<String> {`

### `script.rs`

#### Types

- [`ScriptFrame`](script.rs) — What a scripted frame does: the player's input, the phase, the teleport, the edits, the heading and the action of a flight (`ship`, `land`), the screenshots and whether the run has ended.
  - Declaration: `pub struct ScriptFrame { input, phase, teleport, edits, trade, pack, ship, land, shots, done, note }`
- [`Script`](script.rs) — The steps of a run and where it has got to.
  - Declaration: `pub struct Script { steps, at, left, frames, max_frames }`

#### Functions and methods

- [`new`](script.rs) — A run of `steps` that gives up after `max_frames`.
  - Signature: `pub fn new(steps: Vec<SceneStep>, max_frames: u32) -> Self {`
- [`frames`](script.rs) — How many frames the run has taken.
  - Signature: `pub const fn frames(&self) -> u32 {`
- [`step`](script.rs) — Which step the run is on, counted from zero.
  - Signature: `pub const fn step(&self) -> usize {`
- [`steps`](script.rs) — How many steps the run has.
  - Signature: `pub const fn steps(&self) -> usize {`
- [`frame`](script.rs) — The frame to take now; `lit` says whether what is on screen is already generated with its light baked.
  - Signature: `pub fn frame(&mut self, lit: bool) -> ScriptFrame {`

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

- [`ReportSpace`](report.rs) — Where the ship of a flight ended: system, position, hull, verb of the action button and time. It only comes out in runs that flew.
- [`ReportPlayer`](report.rs) — Where the player ended, in world coordinates.
  - Declaration: `pub struct ReportPlayer { x, y, elevation, cell }`
- [`ReportEntity`](report.rs) — One entity standing in the world when the run ended.
  - Declaration: `pub struct ReportEntity { blueprint, cell, elevation }`
- [`Report`](report.rs) — Everything a run answers with.
  - Declaration: `pub struct Report { frames, steps_taken, steps, shots, phase, player, entities, notes }`

#### Functions and methods

- [`refusal_note`](report.rs) — What the report says about an edit that changed nothing, with the state of the cell (surface, elevation and what stands on it) so that the scene can be fixed without opening the game.
  - Signature: `pub fn refusal_note(at: [i32; 2], column: Option<TerrainColumn>, standing: Option<&str>) -> String {`
- [`player_of`](report.rs) — The player's own line of the report.
  - Signature: `pub fn player_of(x: f64, y: f64, elevation: f64) -> ReportPlayer {`
- [`entities_in`](report.rs) — What stands in `chunks`, sorted by cell so two runs of the same scene answer the same way.
  - Signature: `pub fn entities_in(manager: &ChunkManager, chunks: &[ChunkCoord]) -> Vec<ReportEntity> {`
