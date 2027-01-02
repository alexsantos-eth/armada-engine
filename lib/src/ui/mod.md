# Clay (the UI kit's native HUD)

The clay and comic UI kit (`web/ui/`, see [`docs/UI-KIT.md`](../../docs/UI-KIT.md)) drawn with Macroquad. `scripts/export-ui.cjs` paints each piece of the kit with the real CSS to PNG in `content/ui/` and writes `content/ui/ui.json` (size, margin around the shape, nine-slice border and token colours). This domain loads those pieces and the Fredoka font, stretches them with nine-slice, places them (`layout.rs`) and animates them with the CSS curves. It paints the `UiFrame`/`UiGain` that `harvest::hud_frame` puts together.

It is the game's only HUD: it is the same in native, on the web and in scripted runs (which is why PR screenshots show the HUD as it is played). When `content/ui/` or the font is missing, `ClaySkin::load` returns `None` and the client paints the plain hotbar of `harvest::hotbar`.

The loading screen (`loading.rs`) draws the clay planet of `/space` turning over an animated violet nebula, painted by shader (`space::PlanetBackdrop`, the mesh `content/space/planet_home.mesh` without clouds; it is downloaded once and turns for the whole load), with the message (wrapped and padded at the sides, for narrow screens) at the bottom of the screen above the progress bar (kit pieces and the Fredoka font). The download is a single, complete one: `Game::new` loads the planet's mesh and the kit and redraws the screen every frame while it waits for the atlas, every sheet and the sounds (a web canvas keeps nothing between frames); nothing is left to download on starting. The message changes every 4 s, walking a long list in a fixed shuffled order (`MESSAGES`, 36 lines, without the villagers' one; to add more just add lines and keep the step 7 (`TipsConfig::stride`) coprime with the length), and the bar always moves forward: it reaches the real progress and between stages keeps rising without ever getting to the end until everything is downloaded (the engine's `Progress`, and its `TipsConfig` picks the message). When it ends, on the normal route the planet fades (`game/mode_choice.rs`, 0.7 s; still turning) into the world already generated, blurred as behind a menu, and the kit's buttons come out (`key_accent` and `key`, with their pressed version; `loading::ModePicker` reads them, a touch counts when it is released over the button where it began): "Survival" goes on with the opening shot (`game/intro.rs`) over that same world (the camera already waits at the shot's starting zoom, so there is no cut, and the blur clears smoothly during it: `Intro::blur_share`) and "Creative" opens `/maker` (`gui::open_maker`: on the web it goes to that route; in native it relaunches the process with `--maker`). The touch on the button is what unlocks sound. Without touch controls there is a third button, "Settings" (`Mode::Settings`), which opens the key mapping. On the other routes the screen is held with "Tap to start", which beats (it changes size, never opacity: `message_size`) (only on the web: the engine's `ask_for_tap` and `tap_arrived`, with its `iso-engine.js` in the page), and the opening shot follows (`game/intro.rs`). The iOS splash (`web/splash/`, linked in `web/index.html`) still comes from the images `assets/ui/loading-backdrop/{landscape,portrait}.png` with `python3 scripts/build-loading-backdrop.py`; the game no longer draws them. Scripted scenes do not show it; `pr-loading-screen.json` and `pr-loading-narrow.json` (`"downloading": 0.55`) photograph it.

Everything is pure and tested (`skin`, `slice`, `layout`, `motion`, `hud`) except `draw.rs`, which only calls Macroquad and is checked with `scenes/pr-harvest.json` (GPU exception of `FILE_STRUCTURE.md`). Rotations and scales are applied with a camera with its own matrix (`pose_matrix`), like a CSS `transform` with its origin at the pivot.

## Public API

### `mod.rs`

- Re-exports `draw_clay_hud`, `draw_clay_stick`, `draw_space_hud`, `space_layout`, `SpaceLayout`, `UiSpace`, `UiFrame`, `UiGain`, `UiAction`, `UiStack`, `ClayHud`, `HudLayout` and `ClaySkin`.

### `frame.rs`

- [`UiStack`](frame.rs) — One stack in a slot, as the kit shows it.
- [`UiAction`](frame.rs) — The desktop action button: the tool and the verb of holding it.
- [`UiFrame`](frame.rs) — What the HUD shows this frame: visible, touch controls on screen, slots, progress (0–1), the point above the player where they jump, the material it is going to drop and note; action of the action button.
- [`UiGain`](frame.rs) — The units picked up into one slot, with their flight origin as shares of the screen.

### `space.rs` and `space_draw.rs`

The HUD of the space minigame, with the kit's pieces (it makes up no shapes or colours): a `toast` label at the top left with as many hull dots as the maximum hull (`hull_pip` full and `hull_pip_empty` the lost ones), another at the top centre with the system's name (Fredoka text in ink) and, at the bottom right, the round `action` button with the verb ("Land", "Jump") that beats a little, sinks when pressed and carries the `E` key except on touch, where it is 15% larger. `SpaceLayout` is pure geometry (`action_hit` for the click or touch); `draw_space_hud` only paints.

- [`UiSpace`](space.rs) — What the space HUD shows: hull, maximum hull, the button's verb (when there is something to do), the system's name and whether touch is on.
- [`SpaceLayout`](space.rs) — Where each piece goes for a screen size: the hull label and its dots, that of the name (which narrows before stepping on the hull) and the button.
  - Signature: `pub(crate) fn new(width: f32, height: f32, max_hull: u8, name_width: f32, touch: bool) -> Self {`
- [`space_layout`, `draw_space_hud`](space_draw.rs) — The layout with the real width of the name, and the painting of the whole HUD.
  - Signature: `pub(crate) fn draw_space_hud(skin: &ClaySkin, ui: &UiSpace, layout: &SpaceLayout, clock_ms: f64, held: bool) {`

### `loading.rs`

- [`LoadingScreen`](loading.rs) — The loading screen: `show` draws a frame with the given progress (time picks the message, the bar smooths it) and `during` runs a wait drawing it every frame; `wait_until` holds it with a fixed message until something is met. Off for scripted scenes.
  - Signature: `pub(crate) fn new( enabled: bool, backdrop: Option<&'a PlanetBackdrop>, skin: Option<&'a ClaySkin>, ) -> Self {`

### `skin.rs`

- [`REQUIRED_PIECES`](skin.rs) — The pieces the native HUD draws; the manifest must carry them all.
- [`MANIFEST_PATH`](skin.rs) — Where the manifest lives under `content/`.
- [`DISPLAY_FONT`](skin.rs) — Fredoka Bold, the kit's display face: numbers, buttons, prompts and bubbles.
- [`Piece`](skin.rs) — One exported piece: its PNG, its size in image pixels, the transparent room around the shape.
- [`UiManifest`](skin.rs) — The exported manifest: version, scale, icon folder, colours and pieces.
- [`Palette`](skin.rs) — The kit's colours the native HUD paints with, as RGB.
- [`UiManifest::palette`](skin.rs) — The colours the HUD needs, or `None` when a token is missing or malformed.
  - Signature: `pub(crate) fn palette(&self) -> Option<Palette> {`
- [`hex_rgb`](skin.rs) — `#rrggbb` (the hash optional) as RGB.
  - Signature: `pub(crate) fn hex_rgb(value: &str) -> Option<[u8; 3]> {`
- [`parse_manifest`](skin.rs) — Reads and checks the manifest: schema 1, a positive scale, every required piece and colour.
  - Signature: `pub(crate) fn parse_manifest(text: &str) -> Result<UiManifest, String> {`
- [`ClaySkin`](skin.rs) — The loaded kit: the manifest, a picture per piece and per item, and the display face.
- [`ClaySkin::load`](skin.rs) — Loads the exported kit through `path_of` (the client's content path), with an icon for each of `item_ids`. The pictures come in groups, with the engine's `load_together`.

### `sheet.rs`

On load, the kit's images are gathered into pages 2048 wide (one batch for the pieces and another for the icons). So the usual HUD (backpack, compass, clock, stick) goes out in one draw call instead of one per image, which on an iPhone cost up to some 3 ms of GPU per frame. Each image repeats its edge in a 2 px margin so that smooth sampling does not touch its neighbour; the glove, larger than `LARGEST`, keeps its own texture.

- [`Art`](sheet.rs) — A picture of the kit: the texture it is on and the pixels of it that are its own.
- [`Art::part`](sheet.rs) — The part `source` of the picture, given from its own corner, in pixels of the texture.
- [`gather`](sheet.rs) — Puts `pictures` on as few textures as they fit in, so drawing one after another is one draw call.
- `lay` lays them out in rows, the tallest first; `compose` paints the pages; `stamp` copies an image with its edge.

### `slice.rs`

- [`nine_slice`](slice.rs) — The pairs (source in the image, destination on screen) that draw a piece around a shape: one when the piece has no border, nine when it does, with the corners at their exported size and shrunk when the shape is smaller.
  - Signature: `pub(crate) fn nine_slice(piece: &Piece, scale: f32, shape: Rect) -> Vec<(Rect, Rect)> {`

### `layout.rs`

- [`HudLayout`](layout.rs) — The HUD's rectangles for a screen size: slot side, slots, panel, anchor of the notice and action button (desktop only).
- [`HudLayout::new`](layout.rs) — A row centred at the bottom on desktop (slots of 30 to 54 px) with the action button in the corner; with touch controls, the bar at the top (a thin row of 34 to 44 px when it fits, otherwise rows of six) and no action button.
  - Signature: `pub(crate) fn new(width: f32, height: f32, count: usize, touch: bool) -> Self {`
- [`HudLayout::action_hit`](layout.rs) — Whether `(x, y)` lands on the action button (its round shape).
  - Signature: `pub(crate) fn action_hit(&self, x: f32, y: f32) -> bool {`
- [`BOTTOM_MARGIN`](layout.rs), [`TOP_MARGIN`](layout.rs), [`ACTION_MARGIN`](layout.rs), [`SLOT_GAP`](layout.rs), [`SLOT_ASPECT`](layout.rs) — The HUD's measures on desktop.
- [`TOUCH_ROW_SLOT`](layout.rs) — The smallest and largest slot side of a single top row with touch controls.

### `motion.rs`

- [`bubble_pose`](motion.rs) — The bubble `age_ms` after it popped: the pop-in with its shake, a rest, then the exit.
  - Signature: `pub(crate) fn bubble_pose(age_ms: f64) -> BubblePose {`
- [`bubble_done`](motion.rs) — Whether the bubble has finished leaving.
  - Signature: `pub(crate) fn bubble_done(age_ms: f64) -> bool {`
- [`bump_pose`](motion.rs) — A slot's bump `age_ms` after it started: scale x, scale y and rotation (degrees).
  - Signature: `pub(crate) fn bump_pose(age_ms: f64) -> (f32, f32, f32) {`
- [`fly_pose`](motion.rs) — A number flying from the player to its slot: a parabola that rises 110 px over the higher end, grows, shakes less and less and fades at the end (`ArmadaUI.fly`).
  - Signature: `pub(crate) fn fly_pose(age_ms: f64, from: (f32, f32), to: (f32, f32)) -> FlyPose {`
- [`chop_angle`](motion.rs) — The working tool's angle (degrees) `age_ms` into its swing loop.
  - Signature: `pub(crate) fn chop_angle(age_ms: f64) -> f32 {`
- [`rests`](motion.rs) — Whether a pose leaves what it draws where it was: then `posed` does not change camera, which would force the batch to be cut.
- [`pose_matrix`](motion.rs) — The screen-space matrix that draws around `pivot` scaled by `scale`, turned `turn_deg` clockwise.
  - Signature: `pub(crate) fn pose_matrix( screen: (f32, f32), pivot: (f32, f32), scale: (f32, f32), turn_deg: f32, offset: (f32, f32), ) -> Mat4 {`
- [`BubblePose`](motion.rs), [`FlyPose`](motion.rs) — The poses of the bubble and of the flying number.
- [`POP_MS`](motion.rs), [`BUBBLE_HOLD_MS`](motion.rs), [`OUT_MS`](motion.rs), [`BUMP_MS`](motion.rs), [`FLY_MS`](motion.rs), [`CHOP_MS`](motion.rs) — The durations of the kit's CSS and JS.

### `hud.rs`

- [`ClayHud`](hud.rs) — The state of the animations, the action button and the touch inventory; `lacks_compass` and `lacks_clock` hide the buttons, the minimap and the dial until the player builds the compass and the clock.
- [`ClayHud::update_inventory`](hud.rs) — Opens the panel with a new touch on the backpack; with the panel open, a tab shows it and the X or a touch outside closes it. Returns the opening or closing sound.
  - Signature: `pub(crate) fn update_inventory(&mut self, layout: &HudLayout, pack: &PackLayout, touches: &[Touch]) -> Option<SoundEvent>`
- [`ClayHud::shake_full`](hud.rs) — Shakes the backpack for a pick-up that did not fit; tells whether it began (not while it still shakes).
  - Signature: `pub(crate) fn shake_full(&mut self) -> bool {`
- [`ClayHud::full_shaking`](hud.rs) — How long the backpack has been shaking for a full inventory, while it does.
  - Signature: `pub(crate) fn full_shaking(&self) -> Option<f64> {`
- [`ClayHud::apply`](hud.rs) — Takes this frame's HUD state and pick-ups on a screen of `size`: each gain starts a flight to the slot.
  - Signature: `pub(crate) fn apply(&mut self, frame: &UiFrame, gains: &[UiGain], size: (f32, f32)) {`
- [`ClayHud::advance`](hud.rs) — Ages everything by `elapsed_ms`: landed flights hand their count to the slot and bump it, and a bubble.
  - Signature: `pub(crate) fn advance(&mut self, elapsed_ms: f64) {`
- [`ClayHud::shown_count`](hud.rs) — The count a slot shows: what it holds minus what is still flying to it.
  - Signature: `pub(crate) fn shown_count(&self, slot: usize, count: u32) -> u32 {`
- [`ClayHud::bump_age`](hud.rs) — How long slot `slot` has been bumping, if it is.
  - Signature: `pub(crate) fn bump_age(&self, slot: usize) -> Option<f64> {`
- [`Flight`](hud.rs) — A flight in progress: item, quantity, where it comes from, which slot it goes to (or, with touch controls, the backpack) and how far along it is.
- [`BubbleContent`](hud.rs), [`Bubble`](hud.rs) — What the notice bubble says.

### `frame.rs` (shop)

- [`ShopFrame`](frame.rs) — What the open shop shows: name of the currency, coins, tab, cursor, rows and message. `Game::shop_frame` puts it together.

### `scrim.rs`

The single way of menus: every window (shop, backpack, upgrades, levels of a structure, editor menu) counts in `Game::menu_open`, and that settles three things at once. The world blurs (`iso_engine::presentation::BlurFade`), `draw_scrim` veils it with the same dark (`SCRIM_ALPHA`, which rises and falls with the blur, never a rectangle of each menu's own) and the rest of the interface steps aside: with any menu other than the backpack `ClayHud::menu_up` hides the HUD, and the guide, the wallet, the bars and the touch stick are hidden. The backpack keeps its button to close it. Every toast (the ones at the top: horde, guide, shop, notices) moves the same interface aside while it shows (`Game::hud_cleared`, `Toasts::clears_hud`), but without veil or blur. A new menu only has to be added to `Game::menu_open`; it does not draw a background of its own.

- [`draw_scrim`](scrim.rs) — Paints the one dark veil every menu and dialog sits on, as clear as the blur is.
- [`scrim_alpha`](scrim.rs) — The veil's opacity once the world behind the menu is `blur` of `full` pixels out of focus.

### `shop.rs`

It paints the shop with the kit and has no test (GPU exception of `FILE_STRUCTURE.md`; it is checked with `scenes/pr-shop.json`): the panel is the `hotbar` piece, rows and tabs are `shop_row`, `shop_row_selected` and `shop_row_disabled`, prices carry the `coin` piece, the close button is `badge`, messages are `bubble`, and the icon floating over each market is `market_mark` (`smithy_mark` at the smithy and `harvest_mark`, a hand, over what teaches gathering by hand, like the crashed ship). Where each thing goes is decided by `crate::shop::ShopLayout`.

- [`draw_shop`](shop.rs) — Paints the panel with its tabs (at a workshop, "Tools" and "Upgrade"), the visible rows, the wallet and the message of the last deal.
- [`draw_market_marks`](shop.rs) — The icon floating over the market in reach (or the hand over the wreck), bobbing and pulsing.
- [`draw_wallet`](shop.rs) — The wallet in the corner: coin and count; with a goal (`GoalView`) it adds, inside the same label, the icon of the next tool and a thin bar (`progress`, `progress_fill`) that fills up while saving. No text or new kit pieces, so as not to cover the world. With any menu open it is not painted. Without a clock (`lacks_clock`) it moves to the left corner.

### `draw.rs`

- [`draw_clay_stick`](draw.rs) — Paints the floating touch joystick with the kit: the base and the knob (red when running) and, when something is within reach, its tool over the knob, which swings while the still joystick gathers. Invisible while the stick rests idle. No-op without a finger.
  - Signature: `pub(crate) fn draw_clay_stick( skin: &ClaySkin, view: &StickView, tool: Option<&str>, clock_ms: f64, ) {`
- [`draw_clay_hud`](draw.rs) — Paints the progress bar with the material it is going to drop above the player, the panel and the slots, the action button, the notice bubble and the flying numbers. It draws the backpack closed or open by the state of the touch inventory. The `progress` piece is the bar's dark background, and `progress_fill` stretches inside its outline by the progress.
  - Signature: `pub(crate) fn draw_clay_hud(skin: &ClaySkin, hud: &ClayHud, frame: &UiFrame, layout: &HudLayout) {`

### Minimap and compass

The backpack, the compass and the clock are painted before the backpack's panel, and whichever would be left half under the open panel is not painted (`in_the_clear`).

- `minimap.rs` — The minimap's values and colours over the engine's `Minimap`, which reads the terrain around the player, paints it, keeps the texture and decides when to do it again (on changing column, or every 600 ms in case chunks load). `colour_of` gives each surface its `--ac-map-*` colour of the kit (the grass of a snowy biome is snow, `--ac-map-snow`, and ice `--ac-map-ice`), and the engine makes it lighter the higher it is. `MinimapView` makes the map with the kit's colours the first time it is shown.
- `minimap_draw.rs` — `draw_compass` (the `compass` button under the backpack, pressed while the map shows) and `draw_minimap`: the engine's land (`draw_land`, turned like the isometric view) under the `minimap_frame` ring, the marks of the buildings over their place (`market_mark` with the coin on markets, `smithy_mark` with the hammer on smithies, `ship_mark` with the ship modelled in Blender, and one mark per tower (`dart_tower_mark`, `boulder_tower_mark`, `flame_tower_mark`, `resin_totem_mark` and `amber_spire_mark`, each with its Blender icon) the player built) and the `minimap_pin` mark at the centre, with the player's column below (`minimap.position` in i18n).
- `clock.rs` — The day clock's image: `paint` paints a round sky with a wedge per phase (colours `--ac-phase-*`, `Palette::phases`), noon at the top and midnight at the bottom, with the current phase in full colour and the others dimmed; `DialView` keeps the texture and repaints it only when the phase changes. Pure and tested in `clock.test.rs`.
- `clock_draw.rs` — `draw_clock_button` (`clock_button`, a blue 3D alarm clock in the top left corner, the size of the compass; `clock_button_open` and pressed while the dial shows) and `draw_dial`: the sky under the `clock_frame` ring, the sun or the moon (`clock_sun`, `clock_moon`) at its place for the hour (`iso::time::dial_direction`) and, below, the time and the name of the phase (`clock.reading`, `clock.phase.*` in i18n). The dial goes under the button (`HudLayout::dial`) and the coin wallet moves to its right (`wallet_origin`); without a clock in the backpack the wallet takes the left corner.
- The clock is turned on with its button or the `C` key (`ClayHud::toggle_clock`, `update_clock`), only when no menu is open, and like the minimap it is not a menu; any open menu hides it (`keep_one_menu`). On touch its button blocks the touch like the compass. Scenes show it with `{ "clock": "open" }` (`scenes/pr-day-dial.json`).
- The minimap is turned on with the compass or the `M` key (`ClayHud::toggle_minimap`, `update_minimap`), only when no menu is open, and it is not a menu: the player keeps moving and acting. On touch the compass blocks the touch like the backpack (`Game` → `TouchControls::set_blocks`). Scenes show it with `{ "minimap": "open" }`.

### Inventory (backpack)

- `pack.rs` — Where the backpack's panel goes: a box at the centre of the screen, like the market's, with three tabs ("Items", "Tools" and "Build", whose rows `build_rows` and foot, `build_back`, `build_less` and `build_more`, are filled by combat, and `build_press_at` says what was touched; lists of rows go to two columns when the screen is low or they do not fit in one, `list_shape`), the X to close, and below, the slots in a grid with the info card of the chosen item (`info`, `slot_at`) or the tools in rows (`PackLayout::new`, `PackLayout::hit`, `PackTab`, `PackHit`). Pure and tested in `pack.test.rs`.
- `pack_draw.rs` — `draw_pack` paints it with the kit's pieces (`hotbar`, `shop_row`, `close`, the bar's slots). With the panel open the backpack icon hides: the X closes. Touching or clicking a tab shows it; touching the X or outside the panel closes (`ClayHud::update_inventory`). In "Items", touching a slot picks it (`ClayHud::picked`; another touch lets it go) and the card below tells its name, rarity and how many are carried (`draw_info`).
- While the panel or the shop are open the player neither moves nor acts (`Game::menu_open`) and the world blurs behind; the icons floating over markets are drawn inside the scene so that this blur reaches them too. On desktop it is the same: the old slot bar was removed, and the inventory is the backpack icon (top right) that opens this same panel with a click or with the `I` key (which also closes it), and `Esc` closes it. The action button hides while the panel is open.

### `text.rs`

How any text that may not fit is written: **first more lines, then smaller letters**. Nobody else shrinks text.

- `TextBlock::fit(skin, text, size, (width, height))` — Splits the text into lines at its size and only shrinks it (down to `SHRINKS`) when those lines do not fit the height; `height`, `width` and `draw` place it.
- `draw_text_in` — A text centred in a box's height, at the left or in the middle (`Align`).
- `draw_text_pair` — A name and what is told below it, together in a box (rows of the shop and of tools).
- `wrap_lines` — The line breaking, pure; the loading screen uses it too.

### Toasts

- `toast.rs` — Short notes with an icon that come down from the top, stay for `LIFE_MS` (2.8 s) and fade on their own. `Toasts::push(Toast)` shows them (four at most; the oldest leaves), `advance(frame_ms)` ages them, `toast_pose(age_ms)` gives their opacity and offset. `Toast::new(icon, text)` (every visible toast moves the rest of the interface aside: `Toasts::clears_hud`) + `with_coins(amount, earned)` + `warning()`. The icon is an item (`ToastIcon::Item`) or a kit piece (`ToastIcon::Piece`, e.g. the tools). Any part of the game can throw one: `game.toasts.push(…)`. The pure part is tested in `toast.test.rs`.
- `combat_draw.rs` — Paints combat with kit pieces: `draw_bars` (life, `progress_life`, and the bead of its ailment, `ail_burn`, `ail_venom` or `ail_daze`) and `draw_xp` (experience, `progress_xp`), `draw_numbers` (the damage in the air over the raiders, in the cream, `gold`, `red` or `leaf` of the kit, with the word `raid.critical` over the critical ones; `draw_stamp` writes them with a lighter outline and letters of one size, however much they grow), `draw_alert` (the `alert` bead with a number, over the corner given by `alert_on`: rows and shelves of the build list, build button, backpack and its tab), `draw_placing` (outline of the tile, `cell_free` or `cell_taken` as `Placing::held` fits or not, and the `place`, `cancel` and `swap` buttons while choosing a place), `draw_level_menu` (upgrade cards and, the first time, a note that explains what they are for) and `draw_builds` (the build list and its page foot, with the `page_less` and `page_more` arrows). The layout and the data belong to [`combat`](../combat/mod.md). On narrow tabs `draw_pack` puts an icon instead of the name. The build button shows no count when what is placed is free (the editor).
- `controls_draw.rs` — `draw_controls` paints the key settings ([`controls`](../controls/mod.md)) with kit pieces: `hotbar` panel, a `shop_row` per action and its two keys (`key`; `key_accent` the one waiting).
- `draw.rs::draw_key_badge` — The key of an action over its button: the round `badge` when it is a letter and the `key` piece when it is a word.
- `glove_draw.rs` — `draw_glove` paints the glove that teaches touching ([`src/guide`](../guide/mod.md)): the stick it drags, the `touch_ring` where it touches and the hands, from the sheet `items/glove.png` (8 frames, `GLOVE`), mirrored when left and turned when they come from above. Where each goes comes from the engine's `HandSheet`.
- `keys_draw.rs` — `draw_keys` paints the keys (`key` and `key_accent_pressed` pieces) and the mouse (`MICE`: `items/mouse*.png`) that the engine's `KeysShow` says the guide teaches the desktop controls with.
- `guide_draw.rs` — `draw_guide` paints the guide's note at the foot of the screen (`toast` and `close` pieces): icon, up to two lines of text and an X to dismiss it; `chip_close` says where that X is.
- `tally.rs` — The component of a material: the item's icon and "have/need" in ink, always the same (`draw_tally`, `tally_width`, `draw_tallies`). The build list, the levels dialog and the shop's "Upgrade" tab use it; none writes the item's name or paints in another colour.
- `owned_draw.rs` — `draw_owned` paints the buttons over what is built (`raise` and `raze` pieces, the latter never over the ship, with their `*_pressed`, and the `alert` bead when there is already enough to upgrade) and `draw_levels` the upgrades dialog: one column per level with its picture, what it gives and its materials, and the button below. Materials are written "have/need" (`Price::tally`), always in ink, never red, and the upgrade button only dims. The layout belongs to [`combat`](../combat/mod.md).
- No icon is flat: each one is an object rendered from the front (rule in [`UI-KIT.md`](../../docs/UI-KIT.md)); the closing X is the `close` piece, not a letter.
- The backpack shakes with `motion::shake_angle` while `ClayHud::news` asks for it (something new to build, [`combat`](../combat/mod.md)).
- `menu_draw.rs` — `draw_maker_menu` paints the menus of the `/maker` editor (gear, panel, chips, chips with the sprite's preview, search field, switches and keys) from the `Widget`s `maker::menu` lays out, with the kit's `gear`, `hotbar`, `shop_row*`, `slot*`, `field*`, `switch_*`, `key*` and `close` pieces; the preview comes from the atlas with `SpriteAtlas::draw`. Without the kit it falls back to plain rectangles.
- `toast_draw.rs` — `draw_toasts` paints them from top to bottom, centred, with the kit's `toast` (cream) and `toast_warning` (red) pieces. A long text takes up to three lines and the note grows with it (`toast_height`). Today the shop uses them when selling and buying.

### `signin_draw.rs`

- [`SignInChoice`](signin_draw.rs), [`SignInPicker`](signin_draw.rs) — What is chosen in the Google dialog (go on or "Not now") and who reads it: a touch counts when it starts and ends on the same button.
- [`draw_sign_in`](signin_draw.rs) — Paints the dialog (`shop_row` as the panel, `key_accent` and `key` as buttons) instead of the main menu's buttons, when the player touches the guest account or the disk.
- The start (`loading.rs`) adds "Continue" (at the top of the stack, with `key_accent`), and with online saving the account's line and its button at the top (`ModeSet`, `Mode::Account`: "Sign out" with an account, "Guest account" as a guest) and, only as a guest, the disk (`save`, `save_pressed`, a Blender object `vox_icons.py: save`) beside it (`Mode::Save`).
- The note of the upgrades menu shows the upgrade button's icon at its left (`draw_hint`).
