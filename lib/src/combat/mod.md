# Combat (client)

The hordes and the defences on screen. The rules live in [`iso::combat`](../../crates/iso/src/combat/mod.md); this folder advances them in the fixed step, draws what there is, gives sound to what happens, pays the coins, takes the materials from the engine's inventory (`Inventory::covers`, `Inventory::pay`) and opens the menus (upgrade on levelling up, build list in the backpack and levels of what is built).

**On screen.** The HUD stays clear: only a thin experience bar against the top edge (during a horde or a few seconds after picking up sparks) and thin life bars over whoever is hurt (player, brute, king and defences). Notices use the toasts.

- **Enemies.** Three sheets per enemy (`lib/assets/raider-*/{walk,strike,fall}`), made with the player's body (`artifacts/vox/enemies/enemy_model.py`), 16 directions. They stretch out of the ground, shrink with each blow, fall on their back through the air and burst into lumps of their colour; whoever has an ailment shows a single bead next to their life (`ail_burn`, `ail_venom`, `ail_daze`), without flames on top, and is tinted a little when burning or poisoned; stuck in resin they are tinted amber; at night they carry a faint light at their feet so that their dark clay can be read. They go through `Game::push_figure`, like the animals: shadow, reflection and shading.
- **What the player feels** (`feeling.rs`). Their ailments reach the camera through the presentation shader ([`ailment_lens.rs`](../rendering/ailment_lens.rs)): they come in and out little by little, without a shake. They carry the same bead next to their life.
- **What flies.** Red-hot stones with a trail and darts are small lumps of clay (`lumps.rs`); the catapult's rock is a piece of the world (`entity-parts.json`); the circling fireballs are a little ball with its tail of flames (`collect_fireball`). Experience sparks are glinting beads that leap and leave an echo as they fly, in a different tone by what they are worth.
- **Effects** (`fx.rs`), drawn with the shapes of `iso_engine::particles`. Three things and nothing more: motes (lumps that burn or clouds of dust), flashes (a light that goes out, with a short cross-shaped glint) and rings. Fire, smoke and clay are chunks with cut corners ([`chunk.rs`](../effects/chunk.rs)): a flame cools from yellow to red and ends as charcoal, which shrinks away instead of fading. What blows up is a [`Blast`](blast.rs), below. Each event is a recipe: `muzzle`, `trail`, `hit`, `scorch`, `explode`, `burst`, `dust`, `nova`, `pulse`, `glint`, `bolt` (a broken bolt between two points), `lightning`, `breath` (the brazier's cone), `hard` (a blow of the keen eye) and `boon`. Strong flashes light the ground (`lamps`, up to `LAMPS_MAX`) and tint the faces that look at them, those of the storm blue (`Flash::cold`); on the ground, next to other lamps, the strongest wins: they never add up. The breath of the flame tower lights twice: at the mouth and where the flame goes (`BREATH_LIGHT`). No white screen flash and no camera shake. **Drawing order** (`key_of`): what flies low over flat ground never ends up under the blocks in front at its own height; each mote and each stretch of the ring carries its own key, brought forward by its size, and only what is really taller covers it.
- **Explosions** (`blast.rs`). Everything about a [`Blast`](blast.rs) is settled as it starts (from the fight's `Scatter`) and each part is where its age says, so it costs nothing to advance. Measured frame by frame on a reference clip, in this order: spikes of light and a white core (0–270 ms); a ring of brown rocks that hops out and blackens; a cloud of big chunks of fire that swells in 190 ms, holds its yellow until about 450 ms, goes orange and red from the top down and is charcoal at about 800 ms; stones that fly off in an arc and leave beads hanging behind them, which cool where they were left, and go on burning as a little fire where they land; and a burn of dark streaks on the ground, with the heat still glowing in its middle, which is gone at `LIFE_MS`. It looks `LOOKS` times as wide as the columns it hurts, up to `WIDEST`. At most `BLASTS_MAX` at once: one more takes the place of the oldest. At night the cold parts go with the lights too, darkened by `heat_tones` and `darkened`: if they went with the scene, the fire behind them would be drawn on top. The streaks, the rays and the glow are cut so that each piece sorts where it is. `Fx::explode` adds the lamp, the wave over the ground and the sparks.
- **The player's body** (`toss.rs`). One sheet for throwing (`throw`, standing; `throw_walk`, from the waist up while walking) and another for the spell (`cast`): the palm forward when sending the flame, when raising a defence and with the wave of an upgrade. The arm winds up before each stone; while gathering they do not throw. When walking, the torso turns at most `TWIST` directions relative to the legs.
- **The flame** really travels: `wisp_hunt` tells `effects::Wisp` where it is fighting, and it swells on hitting.
- **Defences** (`stance.rs`). They are put together from their own pieces (`harvest::Assembly`), bounce when done, recoil and lean when firing, tremble when hit and, on falling, burst into their pieces with an explosion.
- **Towers that aim** (`turret.rs`). The dart tower, the catapult, the brazier and the amber spire are drawn in two sprites: the still body and its machine, which turns towards the enemy it is going to fire at (`Structure::aim`) the short way round and in 16 directions, drawn or just released. The machine takes the recoil; the body only a little (`BODY_KICK`). The whole sprite (`lib/assets/defence/`) is left for the icon, the pieces and the shadow. The art comes from `artifacts/vox/clay/vox_turrets.py`.
- **Mines** (`stance.rs`). Spent, a mine is drawn squashed against the ground, and it bounces when loaded again; when it bursts it uses the catapult's explosion.
- **Helpers** (`helper_view.rs`). They are animated with the player's own `PlayerAnimation` and `BodyMotion`, with their own sheets (`lib/assets/helper-*/{walk,idle,jump,climb,swim,strike}`, from `artifacts/vox/enemies/helper_model.py`): they walk, rest, jump, climb, swim and do their job. The sheets other than walking and the job bring 8 directions (`row_of`). They are smaller than the player (`HELPER_SIZE`), appear and leave with a cloud of dust, and also go through `push_figure`. The slinger's stone does not move the player's arm.
- **Loot and boons.** What an enemy drops flies off it and stays as one more drop (`leave_loot`); the fruit, the magnet and the bomb float over their light and blink before leaving (`collect_boons`). The "Trail of sparks" is a wake: while the player walks during the horde, `shed_sparks` leaves sparks along the whole stretch covered since the previous frame and across the width and height of their body (`Fx::wake`); they barely move, twinkle, cool from gold to red and go out in one or two seconds. They go per column covered, more with each rank; `rest_wake` cuts it on stopping.
- **What is already built** (`owned.rs`, `levels.rs`). On stopping for `SETTLES_MS` next to something the player raised, or the ship, two buttons come out above it (the ship, only the upgrades one) (when a defence with levels and a wall are both at hand, the defence wins even if the wall is closer, so that its upgrades are not covered) (`collect_owned`, always inside the screen and without covering the corners): **see upgrades** (`raise`, key `R`), only when it has more than one level and with a bead when there is already enough for the next one, and **destroy** (`raze`, key `X`). Seeing upgrades opens a dialog with one column per level: its picture, what it gives and its materials; the button below goes up to the next. Destroying takes it apart into its pieces like something harvested (the same debris and sound, without fire, smoke or sparks), which carry the materials (`game::frame::fell`, three quarters of what was spent); what no piece stands for jumps to the ground (`leave_loot`). What was already in the world has no buttons: it is felled, mined or gathered as always, and nothing built is harvested by holding the action button.
- **Upgrades menu** (`menu.rs`). On levelling up the game stops and offers three cards; one is picked with a touch, with `1`–`3` or with arrows and `Enter`. It takes no touches for the first `GUARD_MS`, so as not to pick by accident.
- **Building** (`build.rs`). Third tab of the backpack (or `B`). First come the shelves: the defences and the groups of [`iso::building`](../../crates/iso/src/building/mod.md); on opening one (`Shelf`), its rows in pages of `BUILD_ROWS`, with "Back" and arrows at the foot. A row shows its cost and how many styles it has; the description only comes out when it fits next to the materials (otherwise it is hidden); when a building is missing nearby, it says so and cannot be picked. Touching it closes the backpack and starts placing it. A row always builds another one, whatever stands next to it; upgrading is done from the buttons of each construction. Its pieces fly and come together (`assemble_structure`). With the mason's mallet in the belt prices drop to three quarters.
- **The ship** (`ship.rs`). It only has the upgrades button, crashed or repaired: **it cannot be destroyed** (neither button, nor `X` key, nor harvesting it; its debris stays in the kit for later). **Upgrading it** from the wreck changes `crashed_ship` for `ship_1` in the same place and registers it as a defence (`raise_wreck`); when a horde knocks it down the crashed ship is left again (`leave_wreck`), which can be repaired once more.
- **What is built** (`plan.rs`). `Plan` is a defence, an entry of the list with its style or a loose entity of the editor's (`Free`). From it come the cost, the entity, where it is anchored by its size, whether it fits and whether what it asks for is nearby; `put_plan` raises it, with its pieces flying, or changes the ground.
- **Fences and gates** (`fencing.rs`). At each step `dress_fences` changes the entity of the fence whose neighbours changed and opens the gate when the player is within `OPENS` columns; it shuts farther away (`SHUTS`) so that it does not flicker.
- **Choosing the place** (`placing.rs`). The construction goes as a ghost **on the player's tile**, with them in the middle, and follows them (`follow_placing`, `collect_ghost`); it does not change tile until they move `PLACING.holds` away from the edge of theirs, so it does not tremble at the edges or depend on where they look. What it is, where it goes and how the player gets off it is the engine's `building::Placing` (`held`), with the values of `iso::building::PLACING`; its ghost has the colours of the engine's `GhostStyle`. The outline comes out light when it fits and red when not. What already stands in its tiles (`Placing::blockers`, from `iso::building::in_the_way`) is tinted red (`BLOCKER_TINT`) while it does not fit, to show what has to be removed. On confirming (`confirm_placing`), the player walks by themselves to the nearest free tile, better towards the camera so that what goes up does not hide them (`PlacingConfig::way_out`), and the construction is raised and charged as soon as its place is free (`follow_placing`, `raise_placing`); if they move the stick they go wherever they want, and if in `PLACING.leave_ms` they could not get out they are told and keep choosing. Kit buttons in the bottom right corner: build (`place`, also `E` or Enter), leave it (`cancel`, Escape) and, when there are several styles, change style (`swap`, `R`). **After building the mode goes on** with the same piece while there is enough material: the button counts how many are left (`plans_left`), and at zero it leaves by itself. With fences, walls and floors (`Plan::runs_on`), holding the button lays them while walking, without confirming each one: the floor under their feet, and the rest on each tile left behind. Meanwhile nothing is gathered and the action button hides.
- **In the editor** `/maker`, placing an entity uses this same mode with `Plan::Free`: free, without a workshop and with any entity of the catalog (see [maker](../maker/mod.md)). Hordes stay off; only the dust (`fx`) and the player's gesture are drawn.
- **Telling what can be built** (`news.rs`). Every `LOOKS_EVERY_MS`, `update_news` looks at what the player can afford to build (`buildable`: defences and entries whose cost they carry and whose workshop is nearby). What was not possible and now is counts as **new**: the backpack shakes (`SHAKE_MS`, and rests for `SHAKE_REST_MS`) and carries a bead with how many new things there are, like its tab, until the list is opened. When it is no longer affordable it is forgotten, and it tells again when it becomes possible once more. Inside the list each row's bead says how many can be made, and each shelf's how many of its things (`BuildRow::count`).
- **Stopped** when a menu is open, in the editor, in the opening shot and in scenes that do not ask for hordes (`Front::live`; see the `raid` step in [TESTBED](../../docs/TESTBED.md)).

Keys are read by actions of [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), never by `KeyCode`; the ones this document names are the default ones.

## API catalog

### `front.rs`

- [`Front`](front.rs) — The only field `Game::combat`: catalog, battle, animations, effects (`fx`), the player's gesture (`toss`), menu, bars and pending chips.
- [`Feeling`](feeling.rs) — How the player's ailments feel through the camera, eased from one frame to the next.
- [`Chip`](front.rs) — A burst of clay chips due where something was hit.

### `session.rs` (`impl Game`)

- [`step_combat`](session.rs) — The fight's share of the fixed step; it waits while a menu is open or the game has not begun.
- [`update_level_menu`](session.rs) — The upgrade menu's share of a frame: opens with a new level and takes the pick.
- [`build_rows`](session.rs), [`press_builds`](session.rs), [`put_structure`](session.rs) — The build list, what a touch on it does and placing a defence without paying (scenes).
- [`draw_place_buttons`](session.rs) — Paints the outline and the buttons of what is being placed, while they show.
- [`draw_combat`](session.rs), [`draw_combat_bars`](session.rs) — Paints the menus and the bars; the bars step aside with a menu open or with any toast in view.

### `scene.rs` (`impl Game`)

- [`collect_combat`](scene.rs) — Queues the fight: the raiders, what flies, the sparks and the bars over whoever is hurt.
- [`turret_layers`](scene.rs) — The two sprites of a tower that aims, its body and its machine, placed over `foot`.
- [`structure_stance`](scene.rs), [`is_going_up`](scene.rs) — How a defence stands this frame, and whether it is still being put together (then it is not drawn whole).
- [`fight_lamps`](scene.rs), [`wisp_hunt`](scene.rs) — The lights of combat (flashes, stones in the air and fireballs; darts do not glow, only their shot) and where the flame fights. They go apart from the world's fires, with their own limit (`FIGHT_LAMPS`), so as not to put any out.

### `gait.rs`, `helper_view.rs`

- [`Gait`](gait.rs) — How a figure of the fight turns and walks on screen.
- [`HelperViews`](helper_view.rs), [`HelperPose`](helper_view.rs), [`work_pose`](helper_view.rs), [`row_of`](helper_view.rs) — Sheet, direction and pose of each helper.

### `raider_view.rs`

- [`RaiderViews`](raider_view.rs), [`RaiderPose`](raider_view.rs) — Sheet, direction, pose and squash of each enemy.
- [`RaiderSheet`](raider_view.rs) — The sheet a raider is drawn from.
- [`strike_pose`](raider_view.rs), [`fall_pose`](raider_view.rs), [`body_scale`](raider_view.rs) — The column of the strike and of the fall, and the deformation by state.

### `fx.rs`, `toss.rs`, `stance.rs`, `turret.rs`

- [`Fx`](fx.rs) — Everything the fight throws into the air: light, fire, clay, smoke and dust. View state, never saved.
- [`Glow`](fx.rs), [`FIRE`](fx.rs), [`TEAL`](fx.rs), [`GOLD`](fx.rs), [`RESIN`](fx.rs), [`over`](fx.rs), [`key_of`](fx.rs), [`push_ember`](fx.rs) — The colour pairs, a point over the ground and a loose ember.
- [`Toss`](toss.rs), [`Gesture`](toss.rs), [`TossPose`](toss.rs) — The player's gesture: `throw`, `cast`, `wind`, `advance` and `pose`.
- [`Stance`](stance.rs), [`stance_of`](stance.rs), [`posed`](stance.rs) — The offset and deformation of a defence, and the sprite already placed.
- [`Turrets`](turret.rs), [`TurretArt`](turret.rs), [`aims`](turret.rs) — Where each aiming tower faces, its two sprites and which defences do it.

### `lumps.rs`, `bars.rs`

- [`Lump`](lumps.rs), [`lump`](lumps.rs), [`dart_lumps`](lumps.rs), [`collect_shot`](lumps.rs), [`collect_spark`](lumps.rs), [`spark_step`](lumps.rs) — The lumps of the projectiles and the sparks.
- [`Bar`](bars.rs), [`xp_rect`](bars.rs) — Where the bars go, and the bead of what ails the figure (`bead`).

### `menu.rs`, `build.rs`

- [`LevelMenu`](menu.rs), [`MenuKey`](menu.rs), [`MenuLayout`](menu.rs), [`Card`](menu.rs), [`card_of`](menu.rs), [`icon_of`](menu.rs) — State, layout and cards of the upgrades menu.

### `owned.rs`, `levels.rs`, `ship.rs`

- [`Owned`](owned.rs), [`OwnedHands`](owned.rs), [`OwnedLayout`](owned.rs), [`OwnedPress`](owned.rs) — What is built within reach, what the player does with it, where its buttons go and what a touch asks for. With the guide running, towers do not show destroy (`razes`).
- [`update_owned`](owned.rs), [`collect_owned`](owned.rs), [`owned_press`](owned.rs), [`press_owned`](owned.rs) — The dialog's frame, where the buttons come out, what was touched and what it does.
- [`LevelCard`](levels.rs), [`LevelState`](levels.rs), [`LevelsLayout`](levels.rs), [`level_cards`](levels.rs) — The dialog's columns: what each level shows, whether it is already owned, and its rectangles.
- [`raise_wreck`](ship.rs), [`leave_wreck`](ship.rs) — What is particular to the ship.

### `build.rs`, `plan.rs`, `placing.rs`, `news.rs`

- [`BuildRow`](build.rs), [`RowTake`](build.rs), [`Price`](build.rs) (with what the player carries, `tally`: "have/need"), [`build_row`](build.rs), [`entry_row`](build.rs), [`shelf_rows`](build.rs) (leaves out what the guide does not teach yet) — The build rows and what each one does (`RowTake::Craft` makes a gadget on the spot, takes the list back to the categories and closes the backpack; `icon` is its item picture).
- [`Shelf`](build.rs), [`BuildPress`](build.rs), [`BuildFoot`](build.rs) — The open shelf and its page, a touch on the list and what its foot shows.
- [`Plan`](plan.rs) — What is going to be built; in `Game`, `plan_cost`, `plan_blueprint`, `plan_anchor`, `plan_allowed`, `plan_fits` and `put_plan`.
- [`swings_open`](fencing.rs), [`dress_fences`](fencing.rs) — When a gate opens, and the going over of fences and gates.
- [`Placing`](placing.rs), [`PlaceLayout`](placing.rs), [`PlacePress`](placing.rs) — The construction waiting for a place (`held` is the engine's) with what stands in its way, and its buttons.
- [`BuildNews`](news.rs), [`SHAKE_MS`](news.rs) — What can be built, what has not been seen yet and how long the backpack has been shaking.
