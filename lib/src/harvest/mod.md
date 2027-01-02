# Harvest (client)

The view of harvesting: the item pieces on the ground, thrown from what was felled and floating over their shadow (`drop_view.rs`), the shake of what is hit and the bursts of chips (`impact.rs`), the pieces that fly off when what was hit falls (`debris_view.rs`), the inventory's slot bar (at the bottom centre; with touch controls, a backpack icon at the top), the progress bar while working, over the entity being harvested, and the note of what was gained (`+3 Log`) for `GAIN_NOTE_MS`.

The rules live in `iso::harvest`, `iso::inventory` (the engine's slots and belt of tools) and `iso::items`; the fixed step that runs them is `Game::step_harvest` (`src/game/frame.rs`), and saving what the player carries is `save::snapshot_of`. This folder only turns state into screen. It is game input, not overlay: it is painted on every route that plays the world (`/` and scripted runs too, before writing the screenshots) and not in `/maker`. The texts go without accents because Macroquad's default font does not draw them.

The hotbar and the gains are painted by the clay and comic HUD ([`ui`](../ui/mod.md), see [`docs/UI-KIT.md`](../../docs/UI-KIT.md)), the same in native and on the web: `hud_frame.rs` turns state into what that HUD draws, and `draw_hotbar` is only left for when the exported pieces (`content/ui/`) are missing.

`draw_hotbar` only paints with Macroquad and has no test: it is checked with `scenes/pr-harvest.json` (GPU exception of `FILE_STRUCTURE.md`); the geometry, the labels and the progress bar are pure and tested in `hotbar.test.rs`.

**Blast** (`debris_view.rs`): when an entity falls, `Game::step_harvest` looks up its pieces by its sprite (`Game::entity_parts`, from `content/json/entity-parts.json`) and calls `DebrisView::spawn`; `Game::collect_dust` ages it with the frame's real time and queues each piece's sprite (`SpriteDraw::whole` with the pose's alpha, shrunk on its foot, sorted by `scene_key` where it is at that moment; when the atlas lacks the sprite, it is skipped). The movement belongs to `iso::debris`; here the pieces are only placed (`Blast::placed`, pure and tested in `debris_view.test.rs`) and drawn. Up to `MAX_BLASTS` entities at once. When an explosion is what felled it, `DebrisView::drive` adds its push to the speed of the pieces. The pieces' ground is the entity's base: when they fall on terrain at another level they are seen at the height of that base.

**Construction** (`assembly.rs`): the opposite of the blast. `DebrisView::assemble` receives the pieces of a defence just placed; `Assembly` makes them fly from the ground to their place with `DEBRIS.build_pose_at` (`iso::debris`), from the bottom up. The entity is already in the world, but `raises` keeps it hidden until the last one lands. [`combat`](../combat/mod.md) uses it when building and levelling up.

**Harvest juice:** `combo.rs` (each pick-up raises the chime along the scale `LADDER`; after `COMBO_WINDOW_MS` without picking up it goes back to the base tone; `AudioService::play_pitched`, with resampled copies of the WAV the engine makes on load, because Macroquad has no playback speed) and the magnet of the drops (`iso::drops::MAGNET_REACH`, `draw_in`), which `DropViews` smooths when drawing (`GLIDE_MS`) with a constant trail of `TRAIL_LEN` ghosts. Scene: `scenes/pr-harvest-juice.json`.

What the player built is not harvested with the action button: it carries its own buttons above it ([`combat`](../combat/mod.md)). At a shop that button opens it (`trades`).

## Public API

### `assembly.rs`

#### Functions and methods

- [`Assembly::new`](assembly.rs) — The build in `length` ms of an entity made of `parts` on the tile `cell` and the block `base`.
- [`Assembly::cell`](assembly.rs) — The tile it goes up on.
- [`Assembly::age`](assembly.rs) — Ages the build by `elapsed_ms` of real time.
- [`Assembly::done`](assembly.rs) — Whether every piece has landed in its place.
- [`Assembly::placed`](assembly.rs) — Every piece that has started to fly, put where the build has taken it.

#### Types

- [`Assembly`](assembly.rs) — An entity going up out of its own debris: the pieces fly in while the entity itself is not drawn.
  - Declaration: `pub(crate) struct Assembly { .. }`

### `hotbar.rs`

#### Functions and methods

- [`slot_rects`](hotbar.rs) — The squares of `capacity` slots in a row centred along the bottom of a `width` × `height` screen.
  - Signature: `pub(crate) fn slot_rects(width: f32, height: f32, capacity: usize) -> Vec<SlotRect> {`
- [`slot_label`](hotbar.rs) — A stack's name and count as the slot writes them.
  - Signature: `pub(crate) fn slot_label(stack: &ItemStack, items: &ItemCatalog) -> (String, String) {`
- [`prompt`](hotbar.rs) — The harvest's progress while it is under way (share 0–1).
  - Signature: `pub(crate) fn prompt(status: &HarvestStatus) -> Option<Prompt> {`
- [`gain_text`](hotbar.rs) — The note of what a harvest gave: `+3 Tronco`, one entry per yield.
  - Signature: `pub(crate) fn gain_text(yields: &[HarvestYield], items: &ItemCatalog) -> String {`
- [`draw_hotbar`](hotbar.rs) — Paints the slots, the progress bar while the harvest is under way and the note of the last harvest.
  - Signature: `pub(crate) fn draw_hotbar( carried: &Carried, items: &ItemCatalog, prompt: Option<&Prompt>, note: Option<&str>, ) {`

#### Constants

- [`SLOT_SIZE`](hotbar.rs) — Largest side of one slot, in screen pixels.
- [`SLOT_GAP`](hotbar.rs) — Gap between slots. `pub(crate) const SLOT_GAP: f32 = 6.0;`
- [`SLOT_MARGIN`](hotbar.rs) — Margin between the bar and the edges of the screen. `pub(crate) const SLOT_MARGIN: f32 = 24.0;`
- [`GAIN_NOTE_MS`](hotbar.rs) — How long the note of a harvest stays up, in milliseconds.

#### Types

- [`SlotRect`](hotbar.rs) — One slot's square on screen.
- [`Prompt`](hotbar.rs) — The progress bar of a harvest under way (share 0–1).

### `hud_frame.rs`

What the HUD knows about harvesting. Pure; tested in `hud_frame.test.rs`.

- [`hud_frame`](hud_frame.rs) — The HUD's frame: each slot with id, name and quantity; the action of the `HarvestStatus` with its tool (Chop/`axe`, Mine/`pickaxe`, Catch/`net`, Break up/`hammer`, Pick up/`hand`, by the rule; a gadget such as the compass or the clock does not harvest and counts as the hand); the progress in hundredths while working, the point above the player where they jump, and the material it is going to drop (the target's first yield, name from the `ItemDef`).
  - Signature: `pub(crate) fn hud_frame( carried: &Carried, items: &ItemCatalog, status: &HarvestStatus, touch: bool, progress_at: Option<(f32, f32)>, trades: bool, ) -> UiFrame {`
- [`gains`](hud_frame.rs) — One flying gain per slot deposit, starting at `at` (shares of the screen).
  - Signature: `pub(crate) fn gains(stacks: &[StackGain], items: &ItemCatalog, at: (f32, f32)) -> Vec<UiGain> {`
- [`screen_share`](hud_frame.rs) — A screen point as a fraction of the width and the height, clamped to the screen; the centre when the screen has no size.
  - Signature: `pub(crate) fn screen_share(x: f64, y: f64, width: f32, height: f32) -> (f32, f32) {`

### `impact.rs`

What a strike does to the view. `Game::step_harvest` passes `Impacts::notice` the harvester's count of strikes, what was hit, what was felled in that step and the colour of the item it gives; a new strike shakes the entity (`SHAKE_MS`, `SHAKE_AMPLITUDE` of the tile's width, `SHAKE_SWINGS` swings that die out) and leaves a burst pending; a felling leaves a large burst. `notice` returns the `Blow` it noticed and `step_harvest` gives it sound (`HarvestHit` or `HarvestFell`). The scene shifts the entity's anchor with `shake_of` when placing it and hands the bursts over to the dust (`DustPuffs::chip`). It is all pure and tested in `impact.test.rs`.

- [`shake_offset`](impact.rs) — Sideways offset of a shaking sprite with `left_ms` of its shake to go, as a share of the tile's width.
  - Signature: `pub(crate) fn shake_offset(left_ms: f64) -> f64 {`
- [`Impacts::notice`](impact.rs) — Takes the harvester's count of blows landed, what is being struck, what was felled this step.
  - Signature: `pub(crate) fn notice( &mut self, strikes: u64, struck: Option<&HarvestTarget>, felled: Option<&HarvestTarget>, color: Option<u32>, ) -> Option<Blow> {`
- [`Impacts::advance`](impact.rs) — Ages the shake by `elapsed_ms` of real time.
  - Signature: `pub(crate) fn advance(&mut self, elapsed_ms: f64) {`
- [`Impacts::shake_of`](impact.rs) — The sideways offset of entity `id`, as a share of the tile's width, while it shakes.
  - Signature: `pub(crate) fn shake_of(&self, id: &str) -> Option<f64> {`
- [`Impacts::take_bursts`](impact.rs) — The bursts due, emptied out.
  - Signature: `pub(crate) fn take_bursts(&mut self) -> Vec<Burst> {`
- [`SHAKE_MS`](impact.rs), [`SHAKE_AMPLITUDE`](impact.rs), [`SHAKE_SWINGS`](impact.rs) — Duration, amplitude and swings of the shake.
- [`Burst`](impact.rs) — A burst of chips the dust is due to raise.
- [`Blow`](impact.rs) — What a step's blow did, for the sound it makes.
- [`Impacts`](impact.rs) — The shakes and bursts in flight.

### `drop_view.rs`

How an item piece looks on the ground. On appearing it flies in an arc from what let it go to where it falls (`TOSS_MS`, `TOSS_HEIGHT`) up to `PIECE_HOVER` over the ground, and then bobs a little (`BOB_LIFT`, `BOB_MS`, with a phase per id so that they do not all float at once). `DropViews` keeps how long each one has been on the ground; those already there on opening the game and the terrain's loose items do not fly (`DropViews::landed`, `Drop::loose`). `Game::collect_drops` (`src/game/scene.rs`) draws each piece with its Blender sprite (`Drop::piece`, the same `debris/p_<hash>` as the blast) over a small shadow (`DROP_SHADOW_SCALE` of the player's), sorted with the figures. The movement rules are pure and tested in `drop_view.test.rs`.

- [`toss`](drop_view.rs) — The pose of `drop` `age_ms` after it was dropped.
  - Signature: `pub(crate) fn toss(age_ms: f64, drop: &Drop) -> DropPose {`
- [`DropViews::landed`](drop_view.rs) — Views of heaps that were already lying there (a save reopened).
  - Signature: `pub(crate) fn landed(drops: &[Drop]) -> Self {`
- [`DropViews::advance`](drop_view.rs) — Ages the heaps; a new one starts flying and one that is gone is forgotten. Returns how many ended their flight in that call, and `collect_drops` plays `ItemDrop` when any did.
  - Signature: `pub(crate) fn advance(&mut self, elapsed_ms: f64, drops: &[Drop]) -> usize {`
- [`DropViews::age`](drop_view.rs) — How long heap `id` has been on the ground; `0.0` for one it does not hold.
  - Signature: `pub(crate) fn age(&self, id: u64) -> f64 {`
- [`TOSS_MS`](drop_view.rs), [`TOSS_HEIGHT`](drop_view.rs), [`BOB_LIFT`](drop_view.rs), [`BOB_MS`](drop_view.rs) — Duration and height of the toss, and height and period of the bobbing.
- [`DropPose`](drop_view.rs) — Where a heap is drawn: its point on the ground and how far above it.
- [`DropViews`](drop_view.rs) — How long each heap on show has been on the ground, in real milliseconds.

**Teaching hand (`marked`).** A rule with `marked` puts the `harvest_mark` piece (a hand) over the entity, always visible, drawn with the market icons (`MarketMark::always`). The crashed ship has it until, next to it, its buttons come out; it is not harvested with the action button.
