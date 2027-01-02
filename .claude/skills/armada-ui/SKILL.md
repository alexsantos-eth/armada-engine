---
name: "armada-ui"
description: "Use it for any interface change in Armada Engine (HUD, slot bar, toasts, bubbles, buttons, touch controls, menus, dialogs, icons): the clay/comic UI kit is designed or extended in HTML/CSS (lib/web/ui), exported to sprites with scripts/export-ui.cjs, and Macroquad draws them the same in native and on the web (src/ui)."
---

# Armada's interface: design in the kit, export and draw

The whole interface of the game comes from **one place**: the clay and comic UI kit in
`lib/web/ui/`. The look is designed in HTML/CSS, **exported to sprites**, and the Rust client
draws them with Macroquad (`lib/src/ui/`). It is the same method in native, on the web and in scripted
runs: the game **never** mounts HTML over the canvas.

```
web/ui/armada-ui.css      --ac-* tokens, .ac-* components, animations       (design)
web/ui/armada-ui.js       window.ArmadaUI: builds and animates components   (catalog and export)
web/ui/index.html         live catalog, served at /ui/                      (see and try)
web/ui/export.html        one [data-piece] per piece the game draws         (what is exported)
content/ui/items/<id>.png item icons (scripts/build-ui-icons.py): the only copy
        │  node scripts/export-ui.cjs  (Playwright + Chromium, scale 2)
        ▼
content/ui/<piece>.png + ui.json   (committed; never by hand)
        │  ClaySkin::load
        ▼
src/ui/   skin (manifest) · slice (nine-slice) · layout (where) · motion (the CSS curves)
                hud (animation state) · draw (Macroquad) · frame (the frame's data)
```

The complete guide to the kit, its style rules and the table of components are in
`lib/docs/UI-KIT.md`; read it before starting.

## When to use this skill

Any change that shows in the interface: a new HUD piece, changing a colour, a
size or an animation, a menu or dialog, the joystick or any touch control, a new
item or tool icon, or where something sits on screen. When the change also touches
the domain or the client, follow `armada-engine-dev` as well; this skill rules on how the UI is made.

## Rules

- **A single source of the look: the kit's CSS.** Nothing is redrawn by hand in Rust with shapes,
  colours or fonts of its own. Rust draws exported pieces (`draw_piece`, `nine_slice`), icons and
  text with the kit's font; the few strokes it paints by hand (progress bar, text
  outlines) use the colours of `ClaySkin::palette`, which come from the tokens.
- **No icon is flat: all of them are objects rendered from the front.** A new icon (button, toast, state, brand) is modelled in
  `artifacts/vox/clay/vox_icons.py` (`UI_ICONS`), rendered (`--render <id>`), inked (`build-ui-icons.py`) and enters
  `export.html` as `<img class="ac-object">`. Never an SVG, a CSS gradient or a letter acting as an icon.
- **No HTML over the canvas**, on any platform. `web/index.html` does not load the kit.
- **Colours, radii, times and measures are tokens** `--ac-*` in `:root`. A new value is added
  as a token; never loose in a component. Flat colours, no gradients; ink outline with
  `#ac-wobble`; solid offset shadow; irregular shapes (`--ac-blob*`).
- **Animations are designed in CSS and ported with the same curves and durations** to
  `src/ui/motion.rs` (`POP_MS`, `BUMP_MS`, `FLY_MS`, `CHOP_MS`…), pure and tested.
- **Font**: Fredoka (source in `lib/assets/fonts/Fredoka-Bold.ttf`, copied to `content/fonts/` by `build-atlas.sh`; `DISPLAY_FONT`) for everything the game
  writes on the HUD.
- **Touch**: with the touch controls visible there is no action button; the floating joystick
  (`src/touch/`) is drawn with the `stick_*` pieces (`draw_clay_stick`). Touch positions
  live in `TOUCH` (`src/touch/config.rs`, the engine's `TouchConfig`) and the HUD's in `src/ui/layout.rs`; change both together.
- `content/ui/` is regenerated with the script, **never by hand**. The export scripts overwrite,
  they do not delete (`rm -rf`/recursive `fs.rmSync` are blocked in some environments).

## Flow

### 1. Design or extend the kit

1. When a new colour, size or time is needed, add it as a token in `:root` of
   `armada-ui.css`.
2. Write the component as `.ac-<name>` with `__part` elements and `.is-<state>` states,
   resting on `.ac-hand` (or the same `::before` pattern with `#ac-wobble`).
3. When it needs behaviour for the catalog, add it to `ArmadaUI` in `armada-ui.js`.
4. Add its sample to the catalog `web/ui/index.html` and its row to the table of components of
   `lib/docs/UI-KIT.md`.
5. **Look at it**: serve `lib/web/` (or `bash scripts/build-web.sh <dist>` and `PYTHONPATH=engine/tools python3 -m iso_web serve <dist>` from the root)
   and open `/ui/`; capture with Playwright (Chromium comes preinstalled) when there is no browser.

A new item or tool icon is rendered bare with `artifacts/vox/clay/vox_icons.py
--render <id>` (`lib/assets/item/<id>/bare.png`: the item's own mesh model, or the
tool's) and `python3 scripts/build-ui-icons.py` (Pillow, numpy) trims it and draws the same
ink outline as all the others, into `content/ui/items/<id>.png`; the outline lives only in that script.

### 2. Declare the pieces the game draws

In `web/ui/export.html`, one `<div data-piece="<name>" data-slice="<px>">` per piece, with the
component inside at its design size:

- `data-slice` is the nine-slice border in CSS px (0 = the piece stretches whole, for round
  or fixed-size shapes). Use nine-slice for panels that change size.
- The `--pad` (12 px) leaves room for the wobble and the shadow; the manifest keeps it as `pad`.
- Names in `snake_case`; state variants are separate pieces (`slot_selected`,
  `stick_knob_run`).

### 3. Export

```bash
cd lib
python3 scripts/build-ui-icons.py      # only when the icons or the outline changed
node scripts/export-ui.cjs             # Node + Playwright with Chromium
```

In a container without a local Playwright: `NODE_PATH=/opt/node-tools/node_modules node scripts/export-ui.cjs`.
The render is not stable bit by bit: when a piece you did not touch comes out changed only by noise,
restore it with `git checkout content/ui/<piece>.png` so as not to dirty the change. Commit
`content/ui/` (new or changed PNGs and `ui.json`).

### 4. Draw it in the client

1. Add the piece to `REQUIRED_PIECES` (`src/ui/skin.rs`): the test
   `the_committed_manifest_has_every_piece_the_hud_draws` fails until the export brings it.
2. **Where**: pure geometry in `layout.rs` (or `TOUCH` in `src/touch/config.rs`), tested.
3. **How it moves**: curves in `motion.rs`, state in `hud.rs`, both pure and tested.
4. **What it shows**: the data arrives in `UiFrame`/`UiGain` (`frame.rs`), which
   `harvest::hud_frame` builds from the game; a new datum is added there, tested.
5. **Painting**: `draw.rs`, only calls to Macroquad (`draw_piece`, `draw_icon`, `draw_label`,
   `posed` for scale and turn like a CSS `transform`). It is the GPU exception: it is checked
   by looking, not with a test.
6. Without the kit (`ClaySkin::load` returns `None`) the client falls back to a simple drawing; keep it
   working for what you add.

### 5. Check

- `cargo fmt`, `clippy -D warnings` (native and wasm32), `cargo test --workspace` and the wasm build
  (see `armada-engine-dev`).
- **Native**: skill `armada-visual-check` with a scene that frames the UI (`scenes/pr-harvest.json`
  shows the bar, the toast, the action button and the flying numbers).
- **Web and touch**: `bash scripts/build-web.sh <dist>`, serve `<dist>` and open it in Chromium
  (`--use-angle=swiftshader --enable-unsafe-swiftshader`, `/?fresh`, ~20 s of loading). For phones,
  a landscape viewport with `hasTouch`/`isMobile` and touches through CDP (`Input.dispatchTouchEvent`).
  Look at the screenshots; a green test does not prove that it looks right.

### 6. Document

In the same change: `lib/docs/UI-KIT.md` (component, piece, new rule), the `mod.md` of
`src/ui/` (and of `src/touch/` when you touched controls) with verified anchors, and this skill when
the flow changes. Bump the version (`armada-engine-dev`, Versioning).

## Checklist

- [ ] The look is in the kit's CSS (tokens, `.ac-*`) and shows in the catalog `/ui/`.
- [ ] The piece is in `export.html`, exported to `content/ui/` and in `REQUIRED_PIECES`.
- [ ] Layout, curves and state are pure and tested; `draw.rs` only paints.
- [ ] A long text breaks into lines before it shrinks: `ui/text.rs` (`draw_text_in`, `draw_text_pair`,
      `TextBlock`), with a box tall enough for two lines.
- [ ] Every new text is in `en.json` and `es.json` (`iso::i18n`), at a size that holds the longest language.
- [ ] No HTML over the canvas; no colours or shapes invented in Rust.
- [ ] Seen in native (scene) and on the web (desktop and, when it applies, an emulated phone).
- [ ] `UI-KIT.md`, `mod.md` and version updated.
