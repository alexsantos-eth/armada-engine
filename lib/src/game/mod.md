# Game

This client domain owns the running game: the start (`state.rs`), the game's configuration (`config.rs`), the rules half of the frame — input, fixed ticks, chunk streaming and saving (`frame.rs`) — and the view half — each frame's sprite queue (`scene.rs`). `main.rs` puts none of this together; it only creates the window and hands control to `loops`.

**Lights.** `collect_light_sources` gathers in `lit_fires` the world's fires and the floating flame, all warm (`FireSpot::cold` belongs to combat). The materials of the last pass, its targets, the light map and the performance log are the engine's (`iso_engine::presentation`, `lights` and `perf`).

**Collisions.** `ChunkGround::obstacles_at` gives an obstacle for each square of `Entity::collision_squares`: a fence brings its own and one per side it joins.

**Placing a construction:** while a place is being chosen, `frame.rs` moves it with the player (`follow_placing`, over the engine's `building::Placing`, which on confirming moves them out of it, towards the camera when it can), does not let them gather and reserves its buttons so that the stick does not take them (`TouchControls::set_blocks`). In the editor the same happens with the entity in hand (`update_editor_placing`, after the session).

**Tool perks:** when a harvest ends, `frame.rs` fells the target with `fell` and, when an `area` tool is carried, also the neighbours `iso::harvest::area_targets` picks (each with its yield doubled when due); the magnet of `pick_up_drops` is stretched by `magnet_factor`. With a full backpack what does not fit stays on the ground, without magnet, and `pick_up_drops` shakes the HUD's backpack (`ClayHud::shake_full`) with the `InventoryFull` sound, without a text notice. A workshop opens the shop with the focus of its tool families (`Shop::focus`, from `economy.json`) and the "Upgrade" tab. The goal comes from `goal_view` (`shop.rs`): the smith's cheapest tool not yet carried, as an icon and a thin bar inside the wallet (visible from the first coin).

The world is never touched from drawing: `frame.rs` changes state, `scene.rs` only reads and fills the draw queue. The locomotion and reflection adapters live in `ground.rs`. What the water shows is queued by the engine's `push_reflection`, with the style `REFLECTIONS`; the crowns of the trees lean with its `WindConfig` (`WIND`, in `config.rs`, which also pushes the pollen and the snow), by the strength of each biome.

The **route** decides what is started (`gui::Route`, which `app::run` asks and passes to `Game::new` along with the scripted scene, if any). Two flags of `Game` replace "is there an editing session?": `streams` (the world is streamed around the player) and `persists` (this run loads and writes the save); a flat world, whether the editor or a scene asks for it, neither streams nor saves. `lit` and `shown` are what the view left from the last frame: whether what is on screen is generated with its light baked, and which chunks it drew. `state.rs` loads the atlas page by page (`atlas.png`, `atlas-1.png`…; each brings its normals below the colour), pastes them into a single texture when the GPU admits it (so the atlas is drawn in one batch) and stacks the colour of all of them in a single image to measure the masks. On the editor's route, `state.rs` neither loads the save nor generates anything: it injects a flat `MAKER_CHUNK` with `terrain::flat_chunk` and creates the editing session (`maker`), and `frame.rs` then takes its own path — an editor stroke instead of streaming, without unloading or saving, with the light of the chunks it changed (an undo can change several) baked again only when it touched terrain or entities. The rest of the frame (input, ticks, camera, scene) is the same. "Creative" on the start screen gets there with `gui::open_maker`.

The **look camera** is the engine's ([`CameraLook`](../../../engine/crates/iso-engine-core/src/camera/mod.md), with its defaults), and moves the real camera: the offset goes to the projection's origin and the zoom to the frame's tile metrics. `PointerLook` reads it: drag with the right or middle button and the wheel on desktop; two fingers (drag and pinch) on touch. On release it springs back with a bounce. After 4 s without touching anything the camera "breathes", a very slow drift that is never a shake; `frame.rs` says when the player is idle (no walking, jumping, gathering or looking, menu or opening shot closed). Screenshot scenes do not use it.

**Clock:** `frame.rs` advances the world's clock in the fixed step except while the guide freezes it (`Guide::freezes_time`, from the start to the step of the first horde).

**Loose items:** `forage` (`frame.rs`) leaves, in the fixed step, things to pick up on free tiles, away from water and roads, around whoever explores (`iso::drops::Forage`).

**Entering a new chunk.** `step_npcs` only waits for the entities to finish being placed (`ChunkManager::ensure_entities`) in scripted scenes, which so always come out the same. While playing nobody waits: the placement thread lands a few frames later, off screen, and the chunk's animals are born then. Waiting cost a frame of 10 to 20 ms per chunk, a visible hitch while walking.

**Hordes:** the direction the player asks for goes through `Hero::stride` before physics: venom shortens it and daze twists it. `frame.rs` calls `step_combat` after gathering and `update_level_menu` before the shop; `scene.rs` calls `collect_combat` after `collect_npcs` and hands combat's chips over to the dust. `Game::push_figure` (with `Figure`) draws any walking figure (animals and enemies): silhouette shadow, reflection and shading. `ChunkGround` implements `iso::combat::ArenaGround`, and `config.rs` has the art of each enemy (`raider_art`, `RAIDER_SCALE`) and of each helper (`helper_art`, `HELPER_SCALE`). A player who throws or casts changes sheet in `tossing` (`PLAYER_THROW_SHEET`, `PLAYER_THROW_WALK_SHEET`, `PLAYER_CAST_SHEET`), only on the ground and when not gathering; a defence is drawn with `structure_stance` and, while being put together, is not drawn (`is_going_up`); a tower that aims is drawn in two sprites, body and machine (`turret_layers`, `TURRET_DEPTH`). `scene.rs` only paints the mark of the merchants the guide lets be seen (`guide_allows`). While the place of a construction is being chosen, `scene.rs` tints red (`BLOCKER_TINT`) what already stands in its tiles. Everything else lives in [`combat`](../combat/mod.md).

Keys are read by actions of [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), never by `KeyCode`; the ones this document names are the default ones.

**Settings:** the mode choice (`mode_choice.rs`) has, without touch controls, a third button that opens the key settings (`ModeChoice::settings`, a `controls::ControlsMenu`). While it is open the buttons are neither read nor painted (`tune` runs it and closes it) and `Save` does not save the game. Scenes open it with `"settings": true` (`held_settings`).

## Public API

This catalog documents the functions, methods and constants this domain exports. It includes the signature and a link to the implementation; private helpers stay next to the code because they are not part of the stable contract.

### `mod.rs`

#### Re-exports

- [`Game`](state.rs) — The composed game: world, player, camera, artwork and the save in flight.
  - Signature: `pub(crate) use state::Game;`

### `config.rs`

#### Constants

- [`GAME_TITLE`](config.rs) — The game's display name: window title, the `.app` bundle name and the per-user support directory on macOS.
  - Declaration: `pub const GAME_TITLE: &str = "Yorch Adventure";`
- [`MAKER_CHUNK`](config.rs) — The one chunk the world editor loads flat and edits; the `/maker` route starts there.
  - Declaration: `pub const MAKER_CHUNK: iso::grid::ChunkCoord = iso::grid::ChunkCoord { cx: 0, cy: 0 };`
- [`PREVIEW_TILE_WIDTH`](config.rs) — The scene's zoom: how wide one tile is drawn, in screen pixels.
  - Declaration: `pub const PREVIEW_TILE_WIDTH: f64 = 280.0;`
- [`PREVIEW_TILE_HEIGHT`](config.rs) — How tall one tile is drawn, in screen pixels.
  - Declaration: `pub const PREVIEW_TILE_HEIGHT: f64 = PREVIEW_TILE_WIDTH / 2.0;`
- [`PREVIEW_ELEVATION_STEP`](config.rs) — One level of elevation, in screen pixels.
  - Declaration: `pub const PREVIEW_ELEVATION_STEP: f64 = PREVIEW_TILE_WIDTH * TEMPLATE_BLOCK_HEIGHT / TEMPLATE_TILE_WIDTH;`
- [`MOBILE_ZOOM`](config.rs) — Fraction of the reference tile a coarse-pointer platform draws: the scene pulled back a little to see more world on a small touch screen.
  - Declaration: `pub const MOBILE_ZOOM: f64 = 0.7;`
- [`DEFAULT_ZOOM`](config.rs) — The scene's default zoom, on any platform: it scales the reference tile metrics (`SceneMetrics`); one is the reference view, below one it pulls back and more world fits, above one it closes in. It multiplies with `MOBILE_ZOOM` (coarse pointer) and with the `zoom` of a scripted scene.
  - Declaration: `pub const DEFAULT_ZOOM: f64 = 0.9;`
- [`MAX_FRAME_MS`](config.rs) — Simulation milliseconds a frame may advance, one per tick: after a stall (GC, GPU, bake) the game slows down instead of jumping several ticks at once.
  - Declaration: `pub(crate) const MAX_FRAME_MS: f64 = iso::simulation::STEP_MS;`

- [`BAND_BLEED`](config.rs) — How far each band of a multi-cell sprite reaches past its cut, in screen pixels.
  - Declaration: `pub const BAND_BLEED: f64 = 0.5;`
- [`ENTITY_LAYER`](config.rs) — Entities draw above the terrain of the same depth, and the player either side of them.
  - Declaration: `pub const ENTITY_LAYER: i32 = 3;`
- [`PLAYER_BEHIND_LAYER`](config.rs) — The player on the half of its column furthest from the camera.
  - Declaration: `pub const PLAYER_BEHIND_LAYER: i32 = 2;`
- [`PLAYER_FRONT_LAYER`](config.rs) — The player on the half of its column nearest the camera.
  - Declaration: `pub const PLAYER_FRONT_LAYER: i32 = 4;`
- [`PLAYER_SCALE`](config.rs) — How big the player is drawn, as a fraction of the size its artwork was drawn at.
  - Declaration: `pub const PLAYER_SCALE: f64 = 0.75;`

- [`PLAYER_XRAY`](config.rs) — Whether an entity's sprite that hides the player thins out to show it; `false` draws every sprite solid.
  - Declaration: `pub const PLAYER_XRAY: bool = true;`
- [`PLAYER_SPRITE`](config.rs) — Source path of the player's still figure in the asset manifest, drawn if a sheet is missing.
  - Declaration: `pub const PLAYER_SPRITE: &str = "/assets/player/block.png";`
- [`PLAYER_WALK_SHEET`](config.rs) — The player's sheets of poses, in the manifest: walking, standing, jumping, climbing, swimming.
  - Declaration: `pub const PLAYER_WALK_SHEET: &str = "/assets/player-16/walk.png";`
- [`PLAYER_IDLE_SHEET`](config.rs) — Resting pose sheet.
  - Declaration: `pub const PLAYER_IDLE_SHEET: &str = "/assets/player-16/idle.png";`
- [`PLAYER_JUMP_SHEET`](config.rs) — Jump pose sheet.
  - Declaration: `pub const PLAYER_JUMP_SHEET: &str = "/assets/player-16/jump.png";`
- [`PLAYER_CLIMB_SHEET`](config.rs) — Climbing pose sheet.
  - Declaration: `pub const PLAYER_CLIMB_SHEET: &str = "/assets/player-16/climb.png";`
- [`PLAYER_SWIM_SHEET`](config.rs) — Swimming pose sheet.
  - Declaration: `pub const PLAYER_SWIM_SHEET: &str = "/assets/player-16/swim.png";`
- [`PLAYER_FLIP_SHEET`](config.rs) — Sheet of the second jump's flip.
  - Declaration: `pub const PLAYER_FLIP_SHEET: &str = "/assets/player-16/flip.png";`
- [`PLAYER_GATHER_SHEET`](config.rs) — The blow of a gathering player, both hands brought down on what is in reach.
  - Declaration: `pub const PLAYER_GATHER_SHEET: &str = "/assets/player-16/gather.png";`
- [`chop_sheet`](config.rs) — Sheet of the player chopping with a tool (`player-16/chop_<id>.png`, one per tool in `items.json`): the same overhead blow with the tool in the right hand (`artifacts/vox/player/player_chop.py`).
  - Signature: `pub fn chop_sheet(tool: &str) -> String {`
- [`PLAYER_JETPACK_SHEET`](config.rs) — The jetpack on the player's back: one column per facing, cut where the standing body hides it.
  - Declaration: `pub const PLAYER_JETPACK_SHEET: &str = "/assets/player-16/jetpack.png";`
- [`PLAYER_JETPACK_DEPTH`](config.rs) — Depth added to the jetpack over the body, so the pack draws right after it.
  - Declaration: `pub const PLAYER_JETPACK_DEPTH: f64 = 0.00001;`
- [`LAND_SOUND_MIN_IMPACT`](config.rs) — How hard a landing must hit, in blocks per tick of impact, before it makes a sound.
  - Declaration: `pub const LAND_SOUND_MIN_IMPACT: f64 = 0.1;`
- [`CHUNK_CULL_MARGIN`](config.rs) — Extra view the chunk cull keeps around the screen, as a fraction of it.
  - Declaration: `pub const CHUNK_CULL_MARGIN: f64 = 0.0;`
- [`CHUNK_RADII`](config.rs) — How far this client streams chunks, below the shared defaults (1 / 2 / 3).
  - Declaration: `pub const CHUNK_RADII: ChunkRadii = ChunkRadii { ... };`
- [`UNBOUNDED_CAMERA_LIMITS`](config.rs) — Finite bounds for the exponential follow of an unbounded world: wide enough that the clamp never engages.
  - Declaration: `pub(crate) const UNBOUNDED_CAMERA_LIMITS: iso::camera::CameraLimits = iso::camera::CameraLimits { ... };`
- [`WORLD_SEED`](config.rs) — The seed the world generates from; the domain default and the tests pin the same value.
  - Declaration: `pub const WORLD_SEED: u64 = iso::terrain::WORLD_SEED;`
- [`PHASE_TRANSITION_SECONDS`](config.rs) — Seconds a phase change takes end to end: the presentation grade crossfades and each chunk re- baked.
  - Declaration: `pub const PHASE_TRANSITION_SECONDS: f32 = 0.6;`
- [`CRAB_ART`](config.rs) — The beach crab: standing about and scuttling sideways.
  - Declaration: `pub const CRAB_ART: NpcArt = NpcArt;`
- [`RABBIT_ART`](config.rs) — The meadow rabbit: sitting about, little hops along and a bigger hop now and then.
  - Declaration: `pub const RABBIT_ART: NpcArt = NpcArt;`
- [`CHICKEN_ART`](config.rs) — The white village chicken: pecking the ground standing about, and a quick walk.
  - Declaration: `pub const CHICKEN_ART: NpcArt = NpcArt;`
- [`HEN_ART`](config.rs) — The brown village hen: the chicken's twin in another plumage.
  - Declaration: `pub const HEN_ART: NpcArt = NpcArt;`
- [`DEER_ART`](config.rs) — The stag: grazing with its head down standing about, and a trot.
  - Declaration: `pub const DEER_ART: NpcArt = NpcArt;`
- [`BUMP_LOUD_SPEED`](config.rs) — Columns per tick into a body at which a bump sounds at full volume.
  - Declaration: `pub const BUMP_LOUD_SPEED: f64 = 0.2;`
- [`BUMP_MIN_VOLUME`](config.rs) — Quietest a bump sounds.
  - Declaration: `pub const BUMP_MIN_VOLUME: f64 = 0.4;`

#### Types

- [`SceneMetrics`](config.rs) — One scene's tile metrics, in screen pixels: the tile, and one level of elevation.
  - Signature: `pub struct SceneMetrics { pub tile_width: f64, pub tile_height: f64, pub elevation_step: f64 }`

#### Functions and methods

- [`SceneMetrics::REFERENCE`](config.rs) — The reference metrics a fine-pointer platform draws at.
  - Declaration: `pub const REFERENCE: Self = Self { ... };`
- [`SceneMetrics::for_pointer`](config.rs) — The metrics for `coarse`: the reference on desktop, zoomed out a little on touch-first platforms.
  - Signature: `pub fn for_pointer(coarse: bool) -> Self {`
- [`SceneMetrics::scaled`](config.rs) — These metrics at a given zoom: below one the scene pulls back and more world fits, above it closes in. The `zoom` of a scripted scene uses it; a zoom that is not a positive number changes nothing.
  - Signature: `pub fn scaled(self, zoom: f64) -> Self {`
- [`npc_art`](config.rs) — The art of each animal.
  - Signature: `pub fn npc_art(kind: iso::npc::NpcKind) -> NpcArt {`

### `ground.rs`

#### Types

- [`CrowdedGround`](ground.rs) — The ground of the player: a `ChunkGround` plus the animals of `Npcs` as solid bodies (`Crowd::bodies_on`), so the player bumps into them instead of walking through. `frame.rs` steps the player over it.
  - Signature: `pub(crate) struct CrowdedGround<'a> { pub(crate) ground: ChunkGround<'a>, pub(crate) npcs: &'a iso::npc::Npcs }`
- [`ChunkGround`](ground.rs) — Wraps a `ChunkManager` so it satisfies `PlayerGround<TerrainMaterial>` for locomotion.
  - Signature: `pub(crate) struct ChunkGround<'a> { pub(crate) manager: &'a ChunkManager }`

#### Functions and methods

- [`WaterStamp`](ground.rs) — What the visible chunks had when a `WaterField` was built: the manager's edit counter and, per chunk, where its terrain and its entities live. While it does not change, the frame reuses the water field instead of building it again.
  - Declaration: `pub(crate) struct WaterStamp { revision: u64, chunks: Vec<(ChunkCoord, usize, usize, usize, usize)> }`
- [`WaterField`](ground.rs) — Index of the water tiles of the frame's visible chunks. It answers terrain and reflections without asking the world again for each cell; when empty, the scene skips the reflection pass altogether.
  - Declaration: `pub(crate) struct WaterField { cells: HashMap<(i32, i32), WaterCell> }`

### `frame.rs`

#### Types

- [`FrameView`](frame.rs) — What the view half of the frame needs after the update: render position, projection, culled chunks, `frame_ms`, the instant the simulation ended, the two costs the perf log breaks down — `stream_ms` (chunk generation: terrain, entities, roads, archive and unloading) and `bake_ms` (shadow baking and upload to the atlas) — and the screenshots a scripted run asks of this frame (`shots`).
  - Signature: `pub(crate) struct FrameView { ... }`

#### Functions and methods

- [`struck_target`](frame.rs) — What the player strikes: the harvest target while in the `Gathering` state, for the facing of the blow, the swing and the shake.
  - Signature: `pub(crate) fn struck_target(&self) -> Option<iso::harvest::HarvestTarget> {`
- [`step_harvest`](frame.rs) — The harvest's part of the fixed step: it picks what is within reach in the chunks around the player (`iso::harvest::pick_harvest_target`), advances the work while `E` is held, passes new strikes to `Impacts` and, when done, takes the entity out of the world, drops its yield on the ground (`iso::drops`), picks up the heaps within reach of the feet (`pick_up_drops`) and marks the game as unsaved. It only runs when the world is streamed (not in `/maker`).
  - The ship is not included: it has its own menu (`combat/ship.rs`).
  - Signature: `fn step_harvest(&mut self, held: bool, ticks: u32) {`
- [`toggle_jetpack`](frame.rs) — Straps the jetpack on, or takes it off, on every route. Returns whether it is worn now.
  - Signature: `pub(crate) fn toggle_jetpack(&mut self) -> bool {`
- [`update`](frame.rs) — Input, fixed ticks, the world's clock (which only advances in the fixed step), effective shadow phase (override or the clock's `phase_at`), chunk streaming, sound tied to movement and saving of a frame. `None` when the player asked to quit (after writing the save when needed).
  - Signature: `pub(crate) fn update(&mut self, frame_ms: f64) -> Option<FrameView> {`

### `intro.rs`

The opening shot: on entering the world (route `/`, without a scene or a landing) the world appears with a fade from the loading screen's planet image while the camera starts very far away and closes in to the default zoom, without panning (zoom ×0.6 to ×1, interpolated in scale with ease-out, 2 s; the fade lasts 1.2 s). While it runs there is no HUD, touch controls or input; a touch past the first screen speeds it up ×3. `Game.intro` keeps it, and `frame.rs` advances it and multiplies the camera's zoom. A scripted scene freezes it with `"intro": <ms>`.

- [`Intro`](intro.rs) — The state of the shot: `advance` runs it, `zoom_factor` and `veil` say how to draw it, `is_done` marks the end and `held` freezes it for screenshots.
  - Signature: `pub(crate) struct Intro {`

**First tap.** Browsers, Safari on iOS above all, keep the page silent until a touch. `Game::new` calls the engine's `ask_for_tap` once everything is loaded, and only a tap after that starts the routes that wait for one (`tap_arrived`). In the plain route the touch on a mode button wakes the sound.

### `soundscape.rs`

The world's backgrounds and the loose bird calls, mixed once per frame from where the player is. `Game::update_soundscape` runs in the view half right after `collect_fires`, so it hears the geysers on screen (`effect_spots`); fire makes no sound; each background eases towards its level with the `ease_bed` of the engine's mixer.

- `geyser_level_at` — The steam of the geysers, which grows with their eruption: it uses `geyser_burst` with the wind's clock, the same one the jet is drawn with.
- `birds_level` — The singing of the trees around (`BIRDS_PER_TREE` per tree, attenuated and combined) times how much they sing in the phase (`bird_level`). It is both the probability and the volume of a call.
- `Game::maybe_call_a_bird` — Birds are not a background: each frame adds to `since_bird_call_ms` and, past the gap of `BIRD_CALLS_PACE` (two minutes), it looks for the trees and rolls its `is_due` with `bird_random` (an `iso::random::RandomStream` of the world's seed). When due, one of the `BIRD_CALLS` phrases plays at `birds_level`.
- `Game::trees_in_hearing` — The trees within the `far` of `HearingConfig`: entities harvested with an axe, from the chunks around.
- `Game::update_soundscape` — Wind (the biome under the player, and gusts) and geyser, each eased by the mixer, and the roll of the birds.

The footsteps of the NPCs sound in `step_npcs` (`frame.rs`): it keeps each one's `Npc::footfalls` before the step and plays what `footfall_sounds` returns, with `play_with_volume` by distance. Before that step it gives the crowd the player's tile as taken, the player's body as the one to make way for (`iso::npc::npc_presser`) and, if they run, their tile as the threat.

The camera's height is the engine's `CameraFocus`: `frame.rs` advances it with the player's render position and `PlayerMotionType::lifts_camera`, and hands the level to `frame_projection`.

### `scene.rs`

#### Functions and methods

- [`preview_projection`](scene.rs) — This view's projection with its origin at `(origin_x, origin_y)`: the tile metrics are the scene's.
  - Signature: `pub(crate) fn preview_projection(origin_x: f64, origin_y: f64, metrics: SceneMetrics) -> ProjectionConfig {`
- [`player_sheets`](scene.rs) — How many poses each of the player's sheets holds, out of the atlas.
  - Signature: `pub(crate) fn player_sheets(atlas: &SpriteAtlas) -> crate::player::player_view::PlayerSheets {`
- [`player_key`](scene.rs) — The depth key of the player and their shadow: the rounded tile, but the elevation of the feet, so that the order against whoever covers them changes gradually on going up or down stairs.
  - Signature: `pub(crate) fn player_key(column: WorldCoord, feet_elevation: f64, layer: i32, tile_height: f64) -> DrawKey {`
- [`nudge_figure_key`](scene.rs) — Settles two figures (the player, the NPCs) that share a tile, and so depth and layer: the one nearest the camera (lower `x + y`) is drawn later. A key raised over ground decoration only moves forward, so as not to go back behind the rock.
  - Signature: `pub(crate) fn nudge_figure_key( key: DrawKey, position: GridPoint, column: WorldCoord, lifted: bool, ) -> DrawKey {`

- [`player_layer`](scene.rs) — Which layer the player draws in over the column it stands on.
  - Signature: `pub(crate) fn player_layer(position: GridPoint, column: WorldCoord) -> i32 {`
- [`player_feet`](scene.rs) — Projects the point where the player's feet meet the top of its current column.
  - Signature: `pub(crate) fn player_feet(position: GridPoint, elevation: f64, projection: ProjectionConfig) -> ScreenPoint {`

- [`hides`](scene.rs) — Whether an entity's sprite covers the player: one of its tiles is drawn later and the part of the art resting on it falls over the player's box (with the atlas's `CoverMask` when there is one; without it, the rectangle).
  - Signature: `pub(crate) fn hides(&self, player: &Occludee, tile_height: f64) -> bool {`

- [`scale_player_layout`](scene.rs) — Scales the player artwork about its feet, so its contact point never slides across the ground.
  - Signature: `pub(crate) fn scale_player_layout(layout: SpriteLayout, feet: ScreenPoint, scale: BodyScale) -> SpriteLayout {`
- [`frame_projection`](scene.rs) — The origin of the projection for this frame, from the camera, its current level and the scene's tile metrics.
  - Signature: `pub(crate) fn frame_projection(camera: Camera, level: f64, width: f32, height: f32, metrics: SceneMetrics) -> ProjectionConfig {`
- [`draw_clouds`](scene.rs) — Draws the cloud shadows over the finished scene, under the HUD.
  - Signature: `pub(crate) fn draw_clouds(&mut self, frame_ms: f64, projection: &ProjectionConfig) {`
- [`collect_scene`](scene.rs) — This frame's sprites: terrain and baked shadows, entities and their reflections, the player and the dust. The shadow of who moves is the engine's: `push_silhouette_shadow` when it has a drawing, `round_shadow` for loose pieces.
  - Signature: `pub(crate) fn collect_scene(&mut self, view: &FrameView) -> SceneStats {`

#### Types

- [`StandingSprite`](scene.rs) — An entity's sprite as the scene places it: the rectangle of its art, its cover mask and the tiles of its footprint, each drawn as a band with a key of its own.
  - Declaration: `pub(crate) struct StandingSprite<'a> {`

- [`PlayerSprite`](scene.rs) — The player's artwork: its frame in the atlas and where that drawing belongs over the ground.
  - Signature: `pub(crate) struct PlayerSprite { pub(crate) frame: SpriteFrame, pub(crate) ink: InkBox, pub(crate) texture: usize }`
- [`SceneStats`](scene.rs) — What the scene pass measured: chunks drawn and sprites queued.
  - Signature: `pub(crate) struct SceneStats { pub(crate) chunks_drawn: usize, pub(crate) sprites: usize }`

### `state.rs`

#### Types

- [`Game`](state.rs) — The composed game: manager, save file, player, camera, stepper, the world's clock (`clock`), phase override (`phase_override`), art, shadows, dust, draw queue, services (audio, UI, perf), the touch controls (`touch`), the tile metrics (`tile_metrics`), the light maps of the fires (`fire_map`), the jetpack (`jetpack`, when worn), the item catalog (`items`), what the player carries (`carried`, saved in `systems.inventory`), the harvest in progress (`harvester`, `harvest_status`, `gain_note`, `impacts`), the heaps on the ground (`drops`, saved in `systems.drops`, and their view `drop_views`) and the editing session (`maker`, only on the editor's route). Whoever opens without the guide (a save older than it, editor or scene) starts with the compass and the clock; a scene with `noGadgets` does not.
  - Audio: `MacroquadAudio` loads the twenty-four WAVs of `content/sounds/` on start (fourteen one-shots, nine loops of the player's and two backgrounds); `last_motion` is the memory of one pass per frame for the loops.
  - Signature: `pub(crate) struct Game { ... }`

#### Functions and methods

- [`Game::new`](state.rs) — Start-up: loads catalog, manifest and sounds, restores the save when there is one (what the player carries with `iso::inventory::saved_load`, or `starting_load` for a new one), generates the spawn area and frames the player. On the editor's route it does not touch the save and, instead of generating, injects a flat `MAKER_CHUNK` and opens the editing session. A scripted scene (`scene`) also decides seed, zoom and, in its `extras`, the centre and whether the world is flat or procedural. `landed` is the seed of the world the space minigame's ship landed on: it wins over a fresh or saved seed and, when the save belongs to another world, it is not restored. Asset failures degrade to warnings, never to a panic.
  - Signature: `pub(crate) async fn new(route: Route, scene: Option<&iso::testbed::Scene>) -> Self {`

## Implementation details

### `ground.rs`

#### Internal functions

- [`water_cell_of`](ground.rs) — The pure rule: a column with water → `iso::water::WaterCell` with its own level and elevation; any other material or no column → `None`. `WaterField` applies it once when building the frame's index.
  - Signature: `fn water_cell_of(column: Option<TerrainColumn>) -> Option<WaterCell> {`

### `frame.rs`

#### Internal functions

- [`frame_ticks`](frame.rs) — Ticks to simulate this frame, saturating rather than wrapping at the top of `u32`.
  - Signature: `fn frame_ticks(consumed: u64) -> u32 {`
- [`camera_after_follow`](frame.rs) — The camera's translation one frame later, following `target` with the follow half-life: it filters out the speed corners of the 50 ms ticks so that they do not reach the screen; the zoom never changes.
  - Signature: `fn camera_after_follow(camera: Camera, target: GridPoint, elapsed_ms: f64) -> Camera {`
- [`loop_for_motion`](frame.rs) — The loop the motion state wants over `footing`: walking or running with that ground's footsteps, or flying with the jetpack; `None` in any other (standing still included).
  - Signature: `fn loop_for_motion(motion: PlayerMotionType, footing: Footing) -> Option<SoundLoop> {`
- `footing_under` — What the player treads: the surface of the column under their feet (`Footing::of`), earth when unknown or water.
- [`shot_for_entering`](frame.rs) — The one-shot sound the state wants when entered: `Skid` on skidding, `Climb` on climbing; `None` in the rest.
  - Signature: `fn shot_for_entering(motion: PlayerMotionType) -> Option<SoundEvent> {`
- [`update_motion_audio`](frame.rs) — One pass per frame of the sound tied to movement: it fires the sound on entering a skid/climb (from `last_motion`) and asks each frame for the loop of `PlayerMotionType` and the ground under the feet; the service ignores the loop already playing, so going from grass to sand changes the footsteps without cutting anything else.
  - Signature: `fn update_motion_audio(game: &mut Game) {`
- [`should_save_on_quit`](frame.rs) — Whether the save should fire now: only with unsaved changes, and only on quit.
  - Signature: `fn should_save_on_quit(unsaved_changes: bool, quitting: bool) -> bool {`
- [`EditedFrame`](frame.rs) — What a frame spent editing hands to its view: the same measurements an ordinary frame takes.
  - Declaration: `struct EditedFrame { rp: PlayerRenderPosition, projection: ProjectionConfig, width: f32, height: f32, frame_ms: f64, stream_start: f64 }`
- [`editing_view`](frame.rs) — The view of a frame spent editing: the one chunk in hand, its light baked again when a stroke changed it.
  - Signature: `fn editing_view(&mut self, frame: EditedFrame) -> FrameView {`
- [`settled`](frame.rs) — Whether what is on screen is ready to be looked at: every shown chunk generated, with its shadows baked for the current phase and fully faded in. Without baked shadows there is nothing to wait for, so it answers yes. `Game::lit` comes from here, which the `settle` step of a scripted run waits for.
  - Signature: `fn settled(&self, culled: &[iso::grid::ChunkCoord]) -> bool {`

### `scene.rs`

#### Internal functions

- [`screen_point`](scene.rs) — Projects a `GridPoint` to a macroquad `Vec2`.
  - Signature: `fn screen_point(point: GridPoint, projection: ProjectionConfig) -> Vec2 {`
- [`draw_grid`](scene.rs) — The debug grid drawn when the terrain is hidden (T).
  - Signature: `fn draw_grid(projection: ProjectionConfig, centre: WorldCoord) {`
- [`collect_world`](scene.rs) — Terrain and baked shadows of the visible chunks, then entities and their reflections.
  - Signature: `fn collect_world(&mut self, view: &FrameView) -> usize {`
- [`collect_player`](scene.rs) — The player's sprite: depth key, pose, art or still figure, the jetpack over the body when worn (its own sheet and its own ink, a hair in front in depth; it is not drawn when swimming), its reflection and the shadow falling on it. The body and the jetpack are marked as sharp in the depth pass. Returns how far they moved.
  - Signature: `fn collect_player(&mut self, view: &FrameView, water: &WaterField) -> f64 {`
- [`collect_dust`](scene.rs) — The dust kicked up by the player's movement.
  - Signature: `fn collect_dust(&mut self, view: &FrameView, moved: f64) {`

### `state.rs`

#### Internal functions

- [`client_path`](state.rs) — Where the manifest is asked for, by platform (two definitions with `#[cfg]`): `./` in WASM; in native, the path as it is when it exists next to the CWD (development), and from the bundle's `Contents/Resources` when running inside an `.app` (`crate::app`).
  - Signature: `fn client_path(path: &str) -> String {`

- [`fitting_manifest`](state.rs) — The manifest to load: the full one, or the one over the half-size art on a phone (touch pointer or a scene with `lite`) and where the GPU cannot join the full one's pages. When the light art lacks a sprite, it warns and loads the full one.
  - Signature: `fn fitting_manifest(manifest: AssetManifest, phone: bool, limit: u32) -> AssetManifest {`

**Build list:** `Game::building` keeps `data/building.json` already validated; `state.rs` loads it after combat and tells the items what each thing gives back when destroyed.

**Stock:** on opening a market, `shop.rs` copies into the session what that building sells (`EconomyCatalog::shelf`); a workshop opens with empty stock and its tool families.

**Wallet:** `draw_economy` paints it when there are coins and hides it with any menu open or a horde notice in view (`shows_wallet`, `Game::hud_cleared`), because on a phone their panels reach that place; the shop already shows the count. Without a clock in the backpack (`lacks_clock`) the wallet is painted in the left corner, where the clock button would go.

**Guide and ship.** `Game::guide` ([`src/guide`](../guide/mod.md)) tells the new player what to do and `update_coach` teaches them the controls, touch or keyboard, with what they have just done in this frame; `update_shop` looks for what is built next to them, the ship included (`update_owned`), and `menu_open` counts its upgrades dialog. `feet` and `entities_around` are the player's feet and the entities of the chunks around.

**Icon of what can be harvested:** `scene.rs` puts the piece of `shop::hand_piece` over what is gathered by hand: the minimap's little ship (`ship_mark`) over the wreck and the hand on the rest.

**Menu after the guide, and Google:** on completing the guide (`update_guide`), the game goes back to the main menu (`ModeChoice::paused`, without an image to fade): "Continue" goes on where it was left, and there are the other buttons and, with online saving, the account (`Mode::Account`: "Sign out" with an account; as a guest it opens the dialog) and, only as a guest, the disk (`Mode::Save`) that opens the same Google dialog (`ModeChoice::signin`, `ui::signin_draw`). "Continue with Google" writes the save (`Game::write_save`) and goes to Google (`save::cloud_login`); "Not now" goes back to the buttons. The scenes: `"signIn": true` (`held_sign_in`) and `"paused": "anonymous" | "linked"` (`held_paused`).

The goal `goal_view` shows is that of `guide_goal`: the cheapest axe while the player carries none.

On the web there are no threads, so `Game` gives its `ChunkManager` a `PlacementBudget` of 3 ms per tick: the entities of a new chunk appear some frames after its terrain.
