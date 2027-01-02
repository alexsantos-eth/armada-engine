# Trying the game without touching the keyboard (`scene.json`)

The game can run from a file instead of from a person: you describe a world and a
list of steps, run a command, and out come PNG screenshots and a JSON report. It is meant for
an agent to be able to place entities, change the terrain, move the player and look at the result
with nobody in front.

```bash
scripts/run-scene.sh scenes/scene.json
```

The process opens its window, builds the scene, takes what it is asked for and **exits on its own**. It prints
each screenshot it writes in the terminal, and a summary line at the end.

## A complete example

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

## The header

| Field | What it does |
| --- | --- |
| `world` | `"procedural"` (the game's world, the default) or `"blank"` (a flat chunk of grass, like `/maker`). |
| `seed` | The seed of the procedural world; without it, the game's. |
| `centre` | The cell the world opens around. In `blank` the chunk that contains it is flattened. |
| `window` | Window size in pixels, `[width, height]`. 960 × 600 by default. |
| `zoom` | Below 1 it pulls the camera back and more world fits; above 1 it brings it closer. |
| `phase` | Fixes the light to `dawn`, `morning`, `day`, `afternoon`, `sunset`, `dusk` or `night` for the whole run. |
| `player` | The cell the player appears on, with the camera already framed. |
| `noGadgets` | `true` leaves the player without compass or clock (without the guide they carry them); to photograph how they are built. |
| `carry` | Items the player starts with, `[{ "item": "wood", "amount": 14 }]`; to frame a shop with something to sell. |
| `hidePlayer` | `true` leaves the player (the monkey), their shadow and their reflection out of the screenshots; they still walk and the camera follows them. |
| `hideWisp` | `true` takes the floating flame and its light out of the screenshots. |
| `tools` | Ids of tools the player receives besides the starting ones, `["bone_axe"]`. |
| `wallet` | The coins the player starts with. |
| `downloading` | Holds the loading screen (backpack, message and bar) over the world, at that progress (0 to 1). |
| `modes` | `true` holds the choice of mode ("Survival", "Creative" and, without `touch`, "Settings") over the blurred world, as when loading ends. |
| `paused` | `"anonymous"` or `"linked"` holds the menu the game goes back to when the guide ends (with "Continue", the account and, for a guest, the disk), with the online save in that state. |
| `signIn` | `true` holds open the dialog that offers signing in with Google, over the blurred world. |
| `settings` | `true` holds open the key settings of the start screen, with a slot waiting for a key. |
| `intro` | Freezes the opening shot (the world coming out of the loading screen's planet image while the camera closes in from a very distant zoom) at those milliseconds, without HUD or controls; it lasts 2000 ms. |
| `lite` | `true` draws with the half-size art a phone loads (atlas and sheets of `content/images/lite/`). |
| `touch` | `true` turns the touch controls on, as on a phone (the floating stick instead of the action button). |
| `space` | Makes the run **start in space**, as the `/space` minigame, and not in the world (see "Space scenes"). |
| `maker` | Opens the menus of the `/maker` editor over the run, in the state it says: `menu` (`closed`, `tools`, `picker`, `settings`, `world`), `tool` (`raise`, `lower`, `surface`, `tint`, `top`, `place`, `erase`), `blueprint`, `search`, `category`, `page`, `typing` (with `touch`, it brings up the on-screen keyboard) and `overlay`. Without `tool`, the editor has no tool, as when opened. |
| `edits` | What is built before the first step (see below). |
| `steps` | The steps of the run. Without steps: wait for the light and take `scene.png`. |
| `out` | Output folder, relative to the scene file itself. `shots` by default. |
| `maxFrames` | Limit of frames; 600 by default (thirty seconds at the fixed step). |

## The edits

They are the seven tools of the `/maker` editor, with the same rules: what the editor
would reject, a scene rejects too.

```json
{ "raise":   { "at": [x, y], "times": 2 } }
{ "lower":   { "at": [x, y] } }
{ "surface": { "at": [x, y], "material": "grass|sand|ground|path|stairs|water" } }
{ "tint":    { "at": [x, y], "zone": 1 } }
{ "top":     { "at": [x, y], "variant": 2 } }
{ "place":   { "at": [x, y], "blueprint": "runestone_tall", "turned": false } }
{ "erase":   { "at": [x, y] } }
```

`blueprint` is the `id` as it appears in `data/entities.json`. `turned: true` takes the
sibling of the other axis (`mead_hall_x` → `mead_hall_y`); a blueprint without an axis in its name does not turn, and
the scene says so.

## The steps

```json
"settle"                                       // waits until the light is up to date
"jump"                                         // one frame of the jump key
"jetpack"                                      // puts the jetpack on or takes it off
{ "gather": { "frames": 40 } }                 // holds the harvest key, standing still
                                               // (a "shot" right after goes on holding it,
                                               //  to capture the blow halfway)
{ "wait": { "frames": 20 } }                   // 20 frames without touching anything
{ "walk": { "dir": [1, 0], "frames": 40, "run": true } }
{ "teleport": [x, y] }                         // moves the player, with the camera already in place
{ "phase": "night" }                           // changes the phase of the light
{ "edit": { "raise": { "at": [4, 4] } } }      // an edit halfway through the run
{ "trade": "open" }                            // the shop of the merchant within reach: "open", "sell",
                                               // "buy", "up", "down", "confirm" or "close"
{ "raid": { "start": { "wave": 5 } } }          // starts horde 5 now (the first `raid` step turns the hordes on)
{ "raid": { "build": { "kind": "dart_tower", "at": [8, 14], "level": 2 } } }  // places a defence for free
{ "raid": { "shelf": 0 } }                     // opens a shelf of the build list: 0 the defences, then the groups of building.json
{ "raid": "more" }                             // goes to the shelf's next page
{ "raid": { "row": 0 } }                       // touches row 0 of the page: starts placing it
{ "raid": "turn" }                             // changes the style of what is being placed
{ "raid": { "hold": true } }                   // holds the build button (fences and floors go on while walking); false releases it
{ "raid": { "put": { "entry": "hut", "look": 1, "at": [8, 14] } } }  // puts an entry of building.json for free
{ "raid": "place" }                            // confirms it: the player steps aside and it rises on their tile (it costs material)
{ "raid": "cancel" }                           // stops placing it
                                               // (with `maker` and `tool: "place"`, these four steps work for the entity in hand)
{ "raid": { "upgrade": { "upgrade": "orbit", "ranks": 3 } } }  // gives ranks of an upgrade
{ "raid": { "boon": { "kind": "bomb", "at": [10, 13] } } }  // leaves a power-up: "fruit", "magnet" or "bomb"
{ "raid": { "blast": { "at": [11, 12], "tenths": 15 } } }  // an explosion for show, tenths of a column wide: it breaks what is near but hurts nobody
{ "raid": { "wound": { "damage": 5, "critical": false } } }  // every raider looks as if a blow took this off it, and keeps its health
{ "raid": { "show": { "blow": "storm", "at": [14, 17] } } }  // what a blow looks like: stone, dart, scorch, storm, bolt, breath, pulse, nova, hard or burst
{ "raid": { "ail": { "kind": "daze", "ticks": 200 } } }  // leaves the player an ailment, only that one: "burn", "venom" or "daze"
{ "raid": { "give": { "item": "wood", "amount": 20 } } }  // puts material in the backpack
{ "raid": { "learn": 60 } }                    // gives experience: it may open the upgrade menu, which stops the horde
{ "raid": { "pick": 0 } }                      // chooses card 0 of that menu
{ "pack": "open" }                             // the backpack's panel: "open", "items", "tools", "build", "close"
{ "minimap": "open" }                          // shows or hides the minimap: "open", "close"
{ "clock": "open" }                            // shows or hides the day clock: "open", "close"
{ "fly": { "yaw": 0.5, "pitch": 0, "boost": true, "frames": 30 } }  // in space: turns, pitches and boosts
"land"                                         // in space: presses the action (land or jump)
{ "shot": "name.png" }                         // writes the frame
```

`dir` goes along the world's axes, not the screen's: `[1, 0]` is `+x` (up and to the right) and
`[0, 1]` is `+y` (up and to the left). It is normalised, so `[3, 4]` is fine.

**`settle` is the important piece.** The shadow bake spends only 2 ms per frame and
also comes in with a fade, so a screenshot taken too early comes out without shadows. Instead of
guessing a wait, `settle` repeats the frame until every chunk on screen is
generated with its light baked and fully faded in. Right after a `phase`, a `teleport` or an
`edit` it waits for at least one more frame, so the change is already in the picture. When `maxFrames` runs out first, the run stops and
the report says so.

A `shot` ends its frame, so whatever comes next (a `teleport`, another phase) does not
contaminate the image that has just come out.

## Space scenes

With the `space` field the run **flies** instead of walking: it opens the minigame (`SpaceSession`), places the ship and runs the usual steps (`wait`, `settle`, `shot`…) with the same fixed step per frame, so two runs give the same image. `touch: true` turns the touch controls on (the action button comes out larger and without a key), and `window` and `seed` work the same (the seed is the galaxy's).

```json
{
  "window": [1280, 800],
  "space": { "system": 0, "t": 12.0, "approach": true, "planet": 0 },
  "steps": [
    { "wait": { "frames": 8 } },
    { "shot": "planet.png" },
    { "fly": { "yaw": 0.4, "boost": true, "frames": 30 } },
    "land",
    "settle",
    { "shot": "world.png" }
  ]
}
```

| Field of `space` | What it does |
| --- | --- |
| `system` | The solar system, counting from 0 (the home one by default). The HUD calls it "System N+1". |
| `t` | Seconds since the flight began: where the planets are on their orbits (0 by default). |
| `ship` | Where the ship is, `[x, y, z]` in world units. Without it, at the system's spawn. |
| `facing` | The heading, `[yaw, pitch]` in radians. It wins over the one the placement chooses. |
| `approach` | `true` puts the ship inside the approach radius of the planet `planet` (index, 0 by default), passing by it with the "Land" prompt already up. |
| `gate` | `true` puts the ship within reach of the jump gate ("Jump"). |
| `belt` | The index of a meteor belt: the ship appears in the middle, flying along it. |

The first one set of `approach`, `gate`, `belt` and `ship` wins. A planet or belt that does not exist does not break the scene: the ship stays at the spawn and the report notes it.

The steps of the flight are `fly` (holds yaw and pitch from −1 to 1, and `boost`, for `frames` frames) and `land`, which presses the action for one frame: over an approached planet it **lands**, and the run **goes on in the world** of that planet with the rest of the steps (`settle` and `shot` now look at the world; `phase`, `edits`, `player`, `carry` and `zoom` of the header apply then). Next to the gate, `land` jumps to the next system and stays in space. When nothing was within reach the report says "land did nothing". The walking steps (`walk`, `jump`…) do nothing in space.

The report of a run that ends in space carries `"phase": "space"` and a `space` object with the system, the ship's position, the hull, the verb of the action button (in the game's language) and the time:

```json
"space": { "system": 0, "ship": [334.6, 0.0, 636.9], "hull": 5, "prompt": "Aterrizar", "time": 14.55 }
```

## The report

Next to the screenshots there is a `report.json`:

```json
{
  "frames": 54,
  "stepsTaken": 5,
  "steps": 5,
  "shots": ["before.png", "after.png"],
  "phase": "sunset",
  "player": { "x": 17.3, "y": 16.5, "elevation": 0.0, "cell": [17, 16] },
  "entities": [{ "blueprint": "runestone_tall", "cell": [14, 16], "elevation": 0 }],
  "notes": [],
  "sounds": ["Jump", "Land", "HarvestHit", "HarvestFell", "ItemDrop", "ItemCollect"],
  "ambience": { "Geyser": 0.41, "Wind": 0.22 }
}
```

`sounds` are the one-shot sounds the run played, in order and by the name of their event
(`SoundEvent`); the loops of walking, running and the jetpack do not appear. `ambience` are the backgrounds
playing at the end (wind, geyser) with their volume, already dimmed by distance; a
silent one does not appear. This is how to check that an action or a place makes a sound without listening.

`entities` lists what stands in the chunks drawn by the last frame, sorted by
cell, so that two runs of the same scene answer the same. `notes` gathers what came out
other than asked; an edit that did not go in says why:

```
an edit on [-118, -72] changed nothing: the cell is Ground at elevation 1
```

With that the scene is fixed without opening the game: grass was needed there.

## Saved scenes

`lib/scenes/` holds the scenes that serve to check something more than once:

- `scene.json` — the example of the format, on a flat chunk.
- `village-greens.json` — a complete village with its vegetation: a clear central area, yards behind the houses and the belt of trees. Centred on `(267, 204)` with the game's seed, `zoom` 0.45 so that several chunks fit. It is the scene for looking at changes to `iso::settlements` and `iso::entities::greenery`.
- `pr-space-cruise.json`, `pr-space-planet.json`, `pr-space-belt.json`, `pr-space-gate.json`, `pr-space-touch.json` and `pr-space-land.json` — the space minigame: cruise, planet with "Land", meteor belt with boost, gate with "Jump", the touch HUD and the arrival in the world after landing. They run with `xvfb-run -s "-screen 0 1200x800x24" scripts/run-scene.sh scenes/pr-space-planet.json`.
- `pr-spawn.json` and `pr-village.json` — general scenes of the pull request screenshots (see below).

```sh
cd lib
scripts/run-scene.sh scenes/village-greens.json   # leaves scenes/shots/village-greens.png
```

The screenshots and the `report.json` fall in `scenes/shots/`, which is not committed.

## Determinism

While there is a script, the frame always counts as one fixed step of the simulation, not as what
the window measured. The player, the swell, the dust and the clouds advance the same in every run
however fast or slowly the machine draws, so two runs of the same scene give the same
image.

## Running it without a screen

The run needs a window with GL, but it needs nobody looking at it: on Linux a
virtual X server is enough.

```bash
xvfb-run -s "-screen 0 1200x800x24" ./target/debug/iso-core --scene scenes/scene.json
```

This is how it is checked from a container without a screen. On macOS it runs with
`scripts/run-scene.sh`, and the window has to be open and not minimised.

## Known limits

- In a space scene the world's header (`world`, `centre`, `edits`…) is not used until `land` opens the world; `zoom` and `phase` do not affect the flight either.
- It is native only: the web build has no arguments to name a scene with.
- A scripted run neither reads nor writes the saved game, and does not paint the overlay either.
- In `blank` a single chunk is flattened (32 × 32 cells); a cell outside it does not exist and the
  edit says so.
- With a very low `zoom` more world may come on screen than the chunk radius loads;
  `settle` would wait until `maxFrames` runs out, and the report notes it.

## Screenshots on each pull request

`.github/workflows/pr-screenshots.yml` runs scenes on each PR against `iso-rust` that touches
`lib/`: it builds the native binary in release, runs the scenes with Xvfb and leaves the screenshots in a
comment on the PR (updated on each push) and in an artifact of the run.

Which scenes run (only those of the code the PR changes):

- every `lib/scenes/*.json` the PR adds or changes (the `pr-*` ones too). It is the way to show
  the feature: a scene that frames it (with `edits`, `place`, `teleport` or a `seed`) goes
  into the comment on its own;
- the scenes `.github/pr-screenshots-map.txt` associates with each changed file (`lib/src/ui/clock*`
  → `pr-day-dial`, `lib/src/npc/*` → the NPC ones…). When you add a feature with a scene, add its rule;
- when a file of `lib/` matches no rule, the `default` line (`pr-spawn`);
- docs, tests, scripts, packaging and locales are in `ignore`: a PR with only those neither builds nor
  comments anything.

The images are uploaded to the orphan branch `pr-screenshots` (`pr-<n>/<sha>/…`), which only keeps
PNGs and is never merged; on closing the PR its folder is deleted, but old comments can still be
seen because they link the commit that published them. A scene that fails or runs out of time
(300 s) appears in the comment's table without stopping the rest. The steps are the
engine's, in `engine/actions/` and `engine/tools/iso_ci`, and their guide is
[Publishing a game](../../engine/docs/DEPLOYMENT.md).
