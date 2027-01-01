# Armada UI kit

The HTML/CSS/JS library that defines the look of the game's whole interface: the HUD and any
menu, dialog or panel that comes later. The game loads no HTML: the kit is **exported to sprites** and
Macroquad draws them the same in native and on the web (see "The game's HUD"), so there is a single
method on every platform. A "clay and comic" style, to match the
voxel clay sprites: flat colours, a thick ink outline that wobbles like crayon, a solid offset
shadow and a fine plasticine grain. Figures and notices are comic-like: bubbles that come in
with a shake and outlined numbers that fly in an arc to their slot.

| File | What it is |
| --- | --- |
| [`web/ui/armada-ui.css`](../web/ui/armada-ui.css) | Tokens (`--ac-*`), components (`.ac-*`), animations. |
| [`web/ui/armada-ui.js`](../web/ui/armada-ui.js) | `window.ArmadaUI`: builds components and fires the animations (catalog and export). Plain script, no build. |
| [`content/ui/items/<id>.png`](../content/ui/items/) | Icons of the items: the sprite the game uses for the heap on the ground, trimmed and centred in 128 px. |
| [`web/ui/index.html`](../web/ui/index.html) | Living catalog: the interactive sample of the HUD and each component with its classes. Published at `/ui/`. |
| [`scripts/build-ui-icons.py`](../scripts/build-ui-icons.py) | Trims the bare icons of `lib/assets/item/<id>/bare.png` and draws their ink outline, the same for items and tools (it needs Pillow and numpy). |

`build-web.sh` copies `web/ui/` as it is to `dist/ui/` to serve the catalog (its icons come from `content/ui/items/`, the only copy, which the catalog reads as `../content/ui/items/`); there is no build
step. The game's page (`web/index.html`) does not load the kit. The CSS is the only source of the
look: nothing is redrawn by hand in Rust, everything comes from the exported pieces.

The workflow for any interface change (design or extend the kit, export and
draw it in the client, with how to check it) is in the skill `armada-ui`
(`.claude/skills/armada-ui/SKILL.md`).

## Style rules

- **Flat colours, no gradients.** Every colour comes from an `--ac-*` token; a new colour is
  added as a token in `:root`, never loose in a component. The texture is `--ac-noise`
  (fine noise multiplied over the fill), not a gradient.
- **Ink outline.** `--ac-line` (4 px) in `--ac-ink`, warped with the SVG filter
  `#ac-wobble` that `ArmadaUI.install()` injects once per page. The filter goes on a
  `::before` pseudo-element so that the text stays sharp.
- **Solid offset shadow** (`--ac-shadow-x`/`--ac-shadow-y`, no blur). When pressed, the
  element moves down towards its shadow and the shadow shrinks.
- **Irregular shapes**: the `--ac-blob*` radii are never perfect circles or rectangles.
- **Typography**: Fredoka (`--ac-display`) for figures, buttons, titles and bubbles; Nunito Black
  (`--ac-body`) for running text. Numbers over a changing background carry an outline
  (`.ac-outlined`, `--ac-number-stroke`).
- **Icons**: those of the items are the PNGs of `content/ui/items/` (`ArmadaUI.icon(id)`), with an
  ink `drop-shadow` (`--ac-icon-shadow`). Those of the tools (axe, pickaxe, net, hand) are
  SVG symbols of the kit (`ArmadaUI.toolIcon(kind)`).
- **Movement with a purpose**: a pop with a shake for what is gained, a bounce for what changes,
  a squash for what is pressed. With `prefers-reduced-motion` the animations are removed and the
  flying number is skipped (the counter updates at once).

## Components

Every outlined surface is `.ac-hand` plus a fill: `.ac-paper`, `.ac-cream`,
`.ac-umber`, `.ac-gold`, `.ac-red` or `.ac-leaf` (or `--ac-fill` by hand).

| Component | Classes | JS |
| --- | --- | --- |
| Chip | `.ac-chip` (+ highlighted `b`) | — |
| Card | `.ac-card` | — |
| Inventory bar | `.ac-hotbar` | `new ArmadaUI.Hotbar(el, { keys, buttons })`, `.render(slots)`, `.slotFor(item)`, `.select(i)`, `.bump(slotEl)` |
| Touch inventory backpack | `.ac-backpack`, `.is-open` | — |
| Minimap | `.ac-minimap` (only the ring; the game paints the terrain through the hole), the player's mark is an `.ac-object`; terrain colours `--ac-map-*` | `minimap_frame`, `minimap_pin` |
| Slot | `.ac-slot`, `__icon`, `__count`, `__key`; states `.is-selected` / `[aria-pressed=true]`, `.is-empty`, `.is-bump` | created by `Hotbar` |
| Shop row | `.ac-row`; states `.is-selected`, `.is-disabled` | — |
| Toast | `.ac-row.is-toast`; `.is-warning` turns it red | `toast`, `toast_warning` |
| Coin | `.ac-coin`; size `--ac-coin` | — |
| Market mark | `.ac-mark` (carries an `.ac-coin`); size `--ac-mark` | — |
| Hull dot | `.ac-hull-pip`, `.is-empty`; size `--ac-hull-pip` | — |
| Comic bubble | `.ac-bubble`, `__body`, `__tail`, `__amount`, `__icon`; `.is-warning`, `.is-in`, `.is-out` | `ArmadaUI.bubble(layer, { x, y, amount, item, name, text, warning, ms })` |
| Action button | `.ac-action`, `__icon`, `__label`, `__key`; `.is-pressed`, `.is-working` | `ArmadaUI.actionButton({ verb, tool, key })`, `ArmadaUI.setAction(btn, { verb, tool })`, `ArmadaUI.holdButton(btn, onChange, { refocus })` |
| Harvest progress | `.ac-progress`, `__fill`; `--ac-progress-share` from 0 to 1; `__fill--life` (health, red) and `__fill--xp` (experience, blue) | — |
| Icon (object) | `.ac-object` over an `<img>` of `content/ui/items/<id>.png`; side `--ac-object`; `.is-pressed` darkens it. Building `place`, `place_off`, `cancel`, `swap`; saving (disk) `save`; what is built `raise`, `raze`; closing `close`; pages `page_less`, `page_more`; notice with a number `alert`; ailments next to the health `ail_burn`, `ail_venom`, `ail_daze`; clock `sun`, `moon`; map `pin` | — |
| Tile outline | `.ac-cell`, `--taken` | — |
| Flying number | `.ac-fly`, `__icon` | `ArmadaUI.fly({ from: {x, y}, to: element, amount, item, onLand })` |
| Hit | `.ac-hit` | `ArmadaUI.hit(el)` |
| Keys and mouse of the desktop guide | `.ac-key` (pieces `key`, `key_accent_pressed`) and the icons `items/mouse.png`, `mouse_right.png`, `mouse_wheel.png` | — |
| Ring of the guide's glove | `.ac-touch`; size `--ac-touch` (piece `touch_ring`; the glove is the sheet `items/glove.png`) | — |
| Touch joystick | `.ac-stick`, `__knob` (`.is-running`); sizes `--ac-stick`, `--ac-stick-knob` | — |
| Gear | `.ac-gear`, `__icon`; size `--ac-gear` | — |
| Search field | `.ac-field` (`.is-focus` while it takes keys) | — |
| Switch | `.ac-switch`, `__knob`; `.is-on`; sizes `--ac-switch-width`, `--ac-switch-height` | — |
| On-screen key | `.ac-key` (`.is-accent` in gold) | — |

**No icon is flat.** Every icon, also that of a button, a notice or a small mark, is an object modelled with the kit's
shapes in `artifacts/vox/clay/vox_icons.py` (`UI_ICONS`), rendered **from the front** and outlined by `build-ui-icons.py`. No
SVG glyphs, CSS gradients or letters (`X`, `<`, `>`) acting as an icon. Those seen very small carry a wider
outline (`SMALL` in `build-ui-icons.py`).

`bubble` keeps a single bubble per layer (the layer is its positioned container) and hides it
on its own after `ms` (1600 by default); `x`, `y` are the tip of the tail in the layer's pixels.
`fly` works in window coordinates: it leaves `from`, rises in a shaking parabola and enters
the centre of `to`, and then calls `onLand`. `holdButton` follows a pointer (mouse, finger or
pen) with capture, so releasing outside the button releases too.

## The game's HUD (exporting to sprites)

The game opens no HTML on any platform, so the kit is frozen into images and Macroquad draws them with the same measures,
the same slicing and the same animations.

The harvest bar uses two sliced pieces, `progress` for the dark background and
`progress_fill` for the green paper. The client stretches the fill inside the border by the
progress and draws only the background when the progress is zero.

The piece `compass` (a prefab of `vox_icons.py`, a front view like the backpack) is the button under the backpack that
shows or hides the minimap; while it is visible it is drawn sunk. The minimap is not a menu: it blocks nothing.
Its ring is `minimap_frame`, the player `minimap_pin`, and the terrain's colours come from the manifest's `--ac-map-*`
tokens (`Palette::map`).

The day clock repeats that pattern: `clock_button` (a prefab of `vox_icons.py`, a blue alarm clock from the front; with the dial visible it becomes
`clock_button_open`, ringing, and is drawn sunk) sits in the top left corner, the size of the compass (the wallet stays to its right), and shows or hides the dial, which is not a menu. Its ring is
`clock_frame` (`.ac-clock-dial`), the game paints the sky with the `--ac-phase-*` tokens (a wedge per phase, the current one in
full colour), and the sun or the moon (`clock_sun`, `clock_moon`) travel round the ring by the game's hour, with noon at the top.

The pieces `backpack_closed` and `backpack_open` show the state of the touch inventory. A touch
toggles the slot bar and plays the matching sound. The bar keeps its state when
the finger is lifted.

| Piece | What it is |
| --- | --- |
| [`scripts/export-ui.cjs`](../scripts/export-ui.cjs) | Node + Playwright: opens `web/ui/export.html`, photographs each `[data-piece]` into a transparent PNG at 2× and writes `content/ui/ui.json` (size, margin around the shape, slicing border and the tokens' colours). |
| [`web/ui/export.html`](../web/ui/export.html) | One `[data-piece]` per piece, painted with the real CSS. `data-slice` marks the border for the nine-slice (0 = stretch whole). |
| [`content/ui/`](../content/ui/) | The committed output: a PNG per piece, `ui.json`, `items/<id>.png`. It is regenerated with the script, not by hand. |
| `assets/fonts/Fredoka-Bold.ttf` | The kit's display font for Macroquad (downloaded from Google Fonts). It is the source; `build-atlas.sh` copies it to `content/fonts/`, which the game loads it from. |
| [`src/ui/`](../src/ui/mod.md) | The Rust client: `skin.rs` (loads the manifest, textures and font), `slice.rs` (pure nine-slice), `layout.rs` (where each piece goes on desktop and with touch controls), `motion.rs` (the curves of `ac-pop`/`ac-out`/`ac-bump`/`ac-chop` and the flight, pure), `hud.rs` (state of the animations: bubble, flights, bounces, counts in the air) and `draw.rs` (paints it with Macroquad). |

Each frame `harvest::hud_frame` puts together a `UiFrame` (slots with id, name and quantity; notice with
verb and tool, progress and whether it is blocked) and a `UiGain` for
each slot that receives units from a harvest. The number leaves the player's chest
(`Game::player_chest`, `hud_frame::screen_share`) and flies to the target slot or the touch
backpack. Each slot discounts only its own units in flight. When they land, its
quantity updates and it bounces. The verb and the tool come from the harvest rule
(axe → "Chop", pickaxe → "Mine", net → "Catch", by hand → "Pick up"). `ClayHud` animates and
`draw_clay_hud` paints. The action button works with mouse or touch (`action_pressed` in the
loop) and adds to `E` through `MacroquadInput::action_held`. With the touch controls on screen
the bar goes to the top (a thin row when it fits, as on a phone in landscape; otherwise rows of six) and there is
no action button: harvesting is done by holding the floating joystick still, which is also painted
with the kit (`draw_clay_stick`: pieces `stick_base`, `stick_knob`, `stick_knob_run`, with
the tool of what is within reach over the knob). See [`src/touch/`](../src/touch/mod.md).

The key settings (`src/ui/controls_draw.rs`) are composed of pieces that already exist: panel `hotbar`, rows `shop_row`, keys `key` and `key_accent`, and `page_less`/`page_more` when there are pages.

The HUD of the space minigame (`src/ui/space.rs`, `space_draw.rs`) reuses pieces of the same kit: the `toast` label for the name of the system and for the hull, the round button `action` (with the `badge` of the `E` key on desktop, larger and without a key on touch) and the joystick `stick_*`. It only adds the hull dot, `.ac-hull-pip` (`hull_pip` and `hull_pip_empty`).

It is the same in native, on the web and in scripted runs, so the automatic screenshots of the
PRs show the HUD as it is played. `ClaySkin::load` returns `None` (with a warning) when
`content/ui/ui.json`, a piece or the font is missing; the client then paints the plain hotbar of
`harvest::hotbar`.

**Regenerate after changing the CSS or the icons:**

```bash
python3 scripts/build-ui-icons.py     # when the icons of lib/assets/item/ or the outline changed
node scripts/export-ui.cjs            # needs Playwright with Chromium
```

and commit `content/ui/`. When you add a piece, declare it in the three places: `export.html`,
`REQUIRED_PIECES` (`src/ui/skin.rs`) and wherever `draw.rs` draws it.

## Adding something to the kit

1. When a new colour, size or time is needed, add it as a token in `:root`.
2. Write the component as `.ac-<name>` with elements `__part` and states `.is-<state>`,
   resting on `.ac-hand` or on the same `::before` pattern with `#ac-wobble`.
3. When it needs behaviour, add a function or class to `ArmadaUI` in `armada-ui.js`.
4. Add its sample to `web/ui/index.html` and its row to this document's table of components.
5. When the game draws it, add it as a piece to `export.html`, export again and draw it from
   `src/ui/`.

## Clay relief and sinking when pressed

A recipe taken from clay.css (outer shadow + a dark inner one + a light one), brought down to the kit's
scale and laid over the ink outline: tokens `--ac-clay` (large), `--ac-clay-small` and
`--ac-clay-sunk` (inner ones inverted: the piece looks sunk). A pressed piece (`.is-pressed`,
or `:active` on buttons) slides `--ac-press-x/y`, scales by `--ac-press-scale` and shrinks its shadow.
Exported pieces: `action_pressed`, `shop_row_pressed`, `gear_pressed`, `key_pressed`,
`key_accent_pressed`; `src/ui/menu_draw.rs` draws them with the same shift while the
mouse or a finger is over the button.
