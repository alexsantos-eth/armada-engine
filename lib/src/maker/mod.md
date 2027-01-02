# Maker (client)

This client domain is the **surface of the world editor**: the menus painted over the scene, the tile highlighted under the pointer and the session that turns pointer, keys and presses into a rule of `iso::maker`. No editing decision lives here; they are all in the `maker` domain of the `iso` crate, tested without a window.

It only exists on the `/maker` route (web) or with the `--maker` argument (native): `gui::Route` decides it once per process and `game::state` creates the session only in that case (or when a scene brings the `maker` header, to look at the menus with nobody in front). The rest of the frame is the usual one — the player walks, the clock advances and shadows are baked —, with one difference: in the editor there is **neither streaming nor saving**, so the only chunk loaded is the one being edited (`MAKER_CHUNK`).

**The whole interface starts hidden.** On opening `/maker` only the gear shows, at the top right; there is no HUD, data panel or tool in hand. Pressing the gear (or `Esc`) opens the panel:

- **Tools**: the seven tools and undo, and below them the choices of the one in hand (surface, tint zone, grass variant). With **Place**, the entity's row and `Choose` open the **picker**.
- **Entity picker**: search field, categories, a paged grid of chips with the **sprite's preview**, and the entity in hand with its size. Search by name or by category (`houses`, `tree 2`). On touch, pressing the field brings up an **on-screen keyboard** (on desktop the real keyboard types); choosing an entity closes the panel to let the world be seen.
- **World**: a **seed** field (a number or any word, which is turned into a number in a stable way), `Random`, `Play` (closes the editor and starts the normal game in a world with that seed; empty, it uses a random one; it is saved like any game) and `Edit`, which opens **the seed's world in the editor**: the world is streamed as in the game (`MakerSession::over_world`, any loaded chunk can be edited, undo goes back to every chunk of the stroke), but no save is loaded or written, and the dressing per tile (tints, variants) does not survive a chunk being unloaded.
- **Raids**: the raid to call by hand (`iso::combat::Muster`): the wave (`-`/`+`), how many raiders come (by steps of 2, starting from what the wave would bring, more at night), which kinds come (the king included) and `Call raid` / `Stop`. Calling closes the panel and starts the raid at once around the player, **in any world the editor opens** (the flat chunk or a seeded one), with the fight running as in the game: the player's flame and stones, coins and sparks, falling included. It is a drill: the raid the clock would call never comes while the editor is open (`Front::drill` keeps the calm between calls), and `Stop` sends every raider away and freezes the fight again. The panel still makes the fight wait while it is open, like any menu. Raiders rise only where the loaded terrain has a way to the player, so on the single flat chunk they come from the chunk's side. Light (day or night) is set in Settings. The editor does not put defences up: the raid meets the player alone.
- **Settings**: gathers what used to be loose — daylight (Auto/Dawn/Day/Afternoon/Night), visible terrain (`T`), jetpack (`J`) and data as text (`H`) — and, on touch, "Paint with the finger" (with it on the finger paints; without it, it walks with the stick).

**Rule of the whole game: an open menu is modal.** While the editor's panel (or the shop, or the inventory) is open, nothing outside it receives input: no walking, jumping or gathering (the action button included), no backpack, no camera, no strokes on the world. `Game::menu_open()` is the only place that decides it; strokes resume on closing the panel (the press that closes it does not paint).

As soon as a tool is taken, the editor shows a **quick bar** next to the gear with the tool (or the entity, with its preview) and `Undo`: the least needed to work with the panel closed.

**Placing works like building in survival** (`placing.rs` over [`combat::placing`](../combat/mod.md), whose `held` has the plan and its cell). Choosing an entity closes the panel and leaves it as a ghost on the player's tile, who carries it when walking; the outline comes out light when it fits and red when not. The same buttons come out at the bottom right: place (`E` or Enter), turn (`R`, only when it has a sibling on the other axis) and leave it (Escape, which lets go of the tool). On confirming, the player steps aside and the entity is put together from its pieces; when they have no way out (over water, in the air) it is placed at once. Holding the button lays them in a line while walking. It is free, without a count or a workshop nearby, and each one is a step of `Undo`. The pointer does not place entities: with this tool in hand it highlights no tiles, and on touch the finger walks even with "Paint with the finger" on. The other tools still work with the pointer.

**Responsive** (`menu::panel_rect`): a wide landscape window docks the panel at the right (340–460 px, full height); a portrait one, or a phone, raises it as a sheet from the bottom and shrinks it to its content to let the world be seen. Below 560 px of height the picker becomes compact (the category moves to a chip next to the field and the detail goes). Touch targets are 48 px (40 when low). It pages instead of scrolling, to be handled with one thumb. The tests walk five window sizes (phone portrait and landscape, tablet, laptop) checking that everything fits, does not overlap and can be pressed.

The split is deliberate:

- `menu.rs` is **pure**: the state (`Menu`), the layout (`lay_out` returns `Widget`s with their rectangle, look and action) and the hit testing of presses (`widget_at`, `covers`, `blocked`). So the frame can ask what was pressed before painting, and paint afterwards with the same widgets. The drawing is in `ui::menu_draw` and only uses pieces of the UI kit (`lib/web/ui`).
- `placing.rs` keeps the ghost of `Game::combat` equal to the entity in hand (`follow_editor`), attends to its buttons and keeps the chunk as it was for undoing. It does not touch a choice from the build list (when editing a world with a seed).
- `session.rs` keeps the menu and the engine's `MakerEditor` (`iso::maker`), which has the brush, the history and the tile under the pointer. Each frame it says where the pointer is and whether the menu has it; a click or touch on a widget never reaches the world; a drag applies one stroke per tile, and only with a tool taken. The whole drag is one step of `Undo`. It returns a `MakerOutcome`: the chunks whose light has to be baked again and the settings the menu changed and the raid it was asked to call or stop (the game owns the light, the jetpack, the terrain and the data panel).
- While the search field is typing, no other key acts (nor moves the player).

The choices the panel offers (tint zones, grass variants) are read from `TerrainLook` at the centre of the edited chunk, so they are the palettes that chunk is really painted with.

The visual check is `scenes/pr-maker-*.json` (the scene's `maker` header, see `docs/TESTBED.md`) or by hand: `scripts/run-native.sh run --locked -- --maker`.

Keys are read by actions of [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), never by `KeyCode`; the ones this document names are the default ones.

## Public API

### `mod.rs`

- Re-exports `MakerSession`, `MakerFrame`, `Change` and `Settings`.

### `menu.rs`

- [`Menu`](menu.rs) — What the menu remembers: open, tab, view, search, whether it is typing, category and page.
- [`Tab`](menu.rs), [`View`](menu.rs) — The tabs (Tools, Settings, World, Raids) and what the panel shows under them (the tab or the picker).
- [`Action`](menu.rs) — What a press asks for: open, close, tool, choice, category, page, turn, undo, keys and settings.
- [`Widget`](menu.rs), [`Look`](menu.rs) — A piece of the menu (rectangle, look, text, action, whether it is active, preview sprite) and how it is painted.
- [`Settings`](menu.rs), [`Counts`](menu.rs), [`Content`](menu.rs) — The settings it shows, how many choices the world offers and everything the layout reads besides the menu.
- [`lay_out`](menu.rs) — Lays the menu out for a window: only the gear (and the quick bar) when closed; the panel with its tab or the picker when open.
- [`panel_rect`](menu.rs), [`gear_rect`](menu.rs) — Where the panel (docked at the right or as a sheet) and the gear (top right corner) go.
- [`widget_at`](menu.rs), [`covers`](menu.rs), [`blocked`](menu.rs) — The widget under a point, whether the pointer is over something of the menu, and the rectangles a touch cannot turn into walking.
- [`tool_label`](menu.rs), [`surface_label`](menu.rs) — The names (in the active language) of the tools and the surfaces.

### `session.rs`

- [`MakerSession`](session.rs) — The edited chunk, the editor (brush, history and tile under the pointer) and the menu.
  - `update(frame, frame_ms) -> MakerOutcome`: lays out the menu, reads keyboard and pointer and applies one stroke at most.
  - `draw(manager, projection, skin, atlas)`: paints the highlighted tile, the menu and the notice.
  - `typing()`, `touch_blocks(touch)`, `opened_by(scene, catalog)`: whether the field has the keyboard, which rectangles the menu reserves from the fingers, and starting from a scene.
  - `held_blueprint`, `turn`, `put_down`, `remember`, `refuse_place`: the entity in hand, turning it, letting it go, keeping a step to undo and telling that it does not fit.
- [`MakerFrame`](session.rs) — A frame's borrows: `ChunkManager`, `TerrainLook`, projection, the game's settings and whether there are touch controls.
- [`MakerOutcome`](session.rs), [`Change`](session.rs), [`RaidCall`](session.rs) — What the frame asks of the game: baking some chunks again, the settings that were changed and the raid to call or stop.

### `placing.rs` (`impl Game`)

- [`update_editor_placing`](placing.rs) — Has the ghost follow the editor's tool and answers its buttons, if they `showed` when the frame began.
- [`turn_plan`](placing.rs), [`plan_turns`](placing.rs) — Going to the next look of what is being placed, and whether it has one.
- [`editor_step`](placing.rs) — The chunk of what the editor is about to put up as it is now, to take it back.

## Implementation details

### `session.rs`

- `tool_for_key` (keys 1–7), `CHOICE_KEYS` (the keys that go through models, variants and tints, each with its `MakerCommand`) and `NOTE_MS`.
- `MakerFrame::world` — The `EditedWorld` of a frame, over its chunks and the dressing of its `TerrainLook`.
