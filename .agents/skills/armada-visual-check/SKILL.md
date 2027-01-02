---
name: "armada-visual-check"
description: "Use it to see Armada Engine running without anyone touching the keyboard: write a scene.json, run it with --scene (on Linux without a screen, with xvfb-run) and get PNG screenshots and a report.json. It is the way to really check terrain, entities, shadows, day phases, animation or the camera after a change."
---

# Visual check of Armada Engine

The native client runs **from a file** instead of from a person: a scene describes the
world, what is built in it, where the player is and a list of steps; the process runs
them, writes the PNG screenshots it is asked for, leaves a `report.json` next to them and exits by itself.

Use it whenever a change is judged by looking: terrain, entity placement, shadows,
reflections, day phases, player animation, camera, dust or anything a domain
test does not prove. A green test does not say that it looks right; this skill does, and it can run without
the user being there.

The complete reference of the format is in `lib/docs/TESTBED.md`. This skill is how to use it.

## The minimum

```sh
cd lib
scripts/run-scene.sh scenes/scene.json          # macOS: opens its window and exits by itself
```

Without a screen (Linux container, CI), which is the normal case from a Claude thread:

```sh
cd lib
cargo build --locked --bin iso-core
xvfb-run -s "-screen 0 1200x800x24" ./target/debug/iso-core --scene scenes/scene.json
```

It prints each screenshot it writes and a summary line. The screenshots and the `report.json` land in
the scene's `out` folder, relative to the scene file itself.

**Prepare the container once per session** (otherwise not even the tests link):

```sh
sudo apt-get update -qq
sudo apt-get install -y libasound2-dev xvfb libgl1 libegl1 libglx-mesa0 mesa-utils
```

The noise of `Audio thread died` / `Can't open PCM device` only means the container has no
ALSA: it affects neither the image nor the report. Filter it with `2>/dev/null` or `| grep -v Audio`.

## A scene

```json
{
  "world": "blank",
  "window": [960, 600],
  "zoom": 0.8,
  "phase": "day",
  "centre": [16, 16],
  "player": [16, 16],
  "edits": [
    { "surface": { "at": [17, 16], "material": "sand" } },
    { "raise":   { "at": [18, 16], "times": 2 } },
    { "place":   { "at": [14, 16], "blueprint": "runestone_tall" } }
  ],
  "steps": [
    "settle",
    { "shot": "before.png" },
    { "walk": { "dir": [1, 0], "frames": 20 } },
    "jump",
    { "wait": { "frames": 15 } },
    { "phase": "sunset" },
    "settle",
    { "shot": "after.png" }
  ],
  "out": "shots",
  "maxFrames": 600
}
```

Header: `world` (`"blank"` = a flat chunk of grass, like `/maker`; `"procedural"` = the game's
world), `seed`, `centre`, `window`, `zoom` (below 1 more world fits), `phase`,
`player`, `edits`, `steps`, `out` and `maxFrames`.

Edits, the editor's seven tools with their same rules: `raise`, `lower`, `surface`
(`grass|sand|ground|path|stairs|water`), `tint`, `top`, `place` (`blueprint` is the `id` of
`data/entities.json`, with `"turned": true` for the sibling on the other axis) and `erase`.

Steps: `"settle"`, `"jump"`, `"jetpack"`, `{"gather": {"frames": n}}` (holds `E`, standing still),
`{"wait": {...}}`, `{"walk": {"dir": [x, y], "frames":
n, "run": bool}}`, `{"teleport": [x, y]}`, `{"phase": "..."}`, `{"edit": {...}}` and
`{"shot": "name.png"}`. `dir` is in world axes: `[1, 0]` is `+x` (up and to the right).

## The four rules that matter

1. **Put `"settle"` before each `shot`.** Shadow baking spends 3 ms per frame and
   comes in with a fade; a screenshot taken earlier comes out half baked. `settle` repeats the frame
   until everything on screen is generated and has its light ready. If you change phase,
   `settle` again before capturing.
2. **Read the `report.json`, not only the image.** It carries frames, screenshots written, where the
   player ended up, the entities on screen with cell and elevation, and `notes`. State what the
   report says; do not describe from memory what you think is seen.
3. **An edit that does not go in says so in `notes`**, with the state of the cell:
   `an edit on [-118, -72] changed nothing: the cell is Ground at elevation 1`. It is almost always
   the surface the blueprint requires, the elevation, or something already standing there. Fix the cell
   of the scene, not the engine.
4. **To compare before and after**, run the same scene with the old code and with the new one:
   a frame is always worth one fixed step while there is a script, so two runs of the same
   scene give the same image and the difference is the change.

## How to choose the scene

- **A block, an asset, a shadow, a flight of stairs** → `"world": "blank"`: a flat chunk and only
  what you put there, with nothing procedural around. It is the fastest and the easiest to read.
- **Generation, biomes, roads, villages, density** → `"world": "procedural"` with a fixed `seed` and
  `centre`. Lower the `zoom` to 0.5 to see several chunks.
- **Player animation or physics** → steps `walk`, `jump`, `jetpack` and `wait`, with a screenshot
  at each moment you want to compare.
- **Light** → the same scene with `{"phase": "dawn"}`, `"morning"`, `"day"`, `"afternoon"`, `"sunset"`, `"dusk"` and `"night"`, each one
  with its `settle` and its screenshot.

Leave single-use scenes out of the repo (`/tmp`, or the session's temporary folder); when a
scene serves to check something that will be reviewed again, keep it in `lib/scenes/` and
give it a name that says what it checks.

## Looking at the screenshot

Open the PNGs and describe them yourself: it is the only step nothing automates. What to look for is almost
always the same: that the sprite is on the tile the report says, that the shadow falls
where the phase sends it, that nothing is drawn in front of what should cover it, that there are no
seams between chunks, and that the colour is the phase's.

When you deliver a visual check to the user, attach the screenshot; a statement about how
something looks, without the image, is worth nothing.

## Limits

- Native only: the WASM build has no arguments to name a scene with.
- A scripted run neither reads nor writes the saved game and does not paint the overlay, so it is
  no use for checking the editor's panel.
- In `"blank"` a single chunk (32 × 32 tiles) is flattened around the `centre`; a tile
  outside it does not exist and the edit says so in `notes`.
- With a very low `zoom` more world than the chunk radius loads can enter the screen: `settle`
  would wait until `maxFrames` runs out and the report notes it.
- On macOS the window has to be open and not minimised for the screenshot to have
  content.
- This skill commits nothing. The commit and the push are only made by `armada-commit` when the
  user invokes it.

## Interface

Scenes run the native client and show the HUD just as it is played (`scenes/pr-harvest.json`
frames the bar, the toast, the action button and the flying numbers). What only exists on the
web or on touch (the floating joystick, the two-row bar) is looked at in Chromium with the web
build; the procedure is in the skill `armada-ui`, step 5.

## Keeping it up to date

When the schema of `scene.json`, the steps, the report or the way to run it change, update in
the same change `lib/docs/TESTBED.md`, the `mod.md` of `iso::testbed` and `src/testbed`, and this
skill. The format, the step machine, the report and the files belong to the engine (`engine/`, its `testbed`
modules): a field or a step any game could want goes there first. What only this game has is split as
usual: the fields, the steps and the edits in `crates/iso/src/testbed/` and how a frame is carried out
in `src/testbed/`.
