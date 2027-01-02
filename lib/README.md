# The engine in Rust and Macroquad

This directory is the Rust/Macroquad client: the `iso-core` package draws, and `crates/iso`
holds the domain without graphics dependencies. The workspace pins Rust 1.99.1 and Macroquad 0.4.16.

This README only explains how to run it and how to prepare a deployment. How the game works
and the limits of the workspace are in the [architecture](docs/ARCHITECTURE.md).
The code and documentation practices, the workspace rules and the quality gates
are in [the practices](docs/PRACTICES.md).
Where each crate lives, how `mod.rs` is used and the policy of colocated
tests are in [the file structure](docs/FILE_STRUCTURE.md).

## Run natively

From `lib/`:

```sh
scripts/run-native.sh
```

The script runs `cargo run --locked` by default, and accepts any Cargo subcommand:

```sh
scripts/run-native.sh run --release --locked
scripts/run-native.sh test --workspace --locked
scripts/run-native.sh clippy --workspace --all-targets --locked -- -D warnings
```

On macOS, the Command Line Tools 27 SDK fails to link with the installed clang, so the
build scripts pick the 26.5 SDK when `SDKROOT` is not set; on other systems they
touch nothing. `run-native.sh` equals `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo run --locked`; `build-web.sh` needs the same guard because build scripts compile for the host even when the final artifact is WASM.
It is a tweak for the local environment, not a dependency of the project.

Keys are mapped in "Settings" (start screen, `src/controls`); by default, arrows or WASD move the player; a click places the marker on the world plane. `T`
switches between terrain and grid. On any route, `J` (or the HUD switch, when the overlay is visible,
which follows the phase buttons) puts the jetpack on and off: while wearing it, holding the jump
key in the air flies. Holding `E` next to a tree, a rock or a plant gathers it:
the slot bar at the bottom shows the inventory and, above it, what is within reach, which tool is missing
or the progress (resources and rules live in `data/items.json`). On touch devices there is a single analogue floating
joystick: the first touch places it under the thumb (without a finger it rests at the bottom right); at half
deflection the player walks at half speed, and all the way it turns on running, the equivalent of `Shift`.
Holding it still gathers; while moving, tapping the screen jumps and another tap while
still moving does the double jump. Sliding it past the edge with the finger down follows the
finger's direction; when released the player stops. To
jump on the move with one hand a tap is enough: the touch places the joystick without jumping.
It shows on devices with a coarse pointer or after the first touch (`/` included, because it is
game input); the web build detects the coarse pointer with the engine's `is_touch_first`.
On those same platforms the scene is drawn a little farther away (the tile at 70% of the
reference, `MOBILE_ZOOM` in `src/game/config.rs`), to see more of the world on a small touch
screen; the native build keeps the reference tile. The scene's default zoom, on any platform, is set by `DEFAULT_ZOOM` in `src/game/config.rs`: below one the scene moves away and more world fits, above one it moves closer.
The HUD replaces the help line with the one for the controls when they are visible.

## Edit a world

The route `/maker` opens the editor over **a single flat chunk**, without streaming or saving. Natively:

```sh
scripts/run-native.sh run --locked -- --maker
```

(without arguments the native build runs the presentation without an overlay, like the web root; the `H` key shows or hides the overlay while running, and the data appears as plain text).

The panel on the right has the seven tools; the keys `1` to `7` pick them too:
raise and lower the terrain, paint the surface (grass, sand, ground, path, stairs, water),
tint, grass variant, place an entity from the catalog and erase. They apply with a click, and
dragging paints tile by tile. An entity is placed the way things are built in survival: it goes
as a ghost on the player's tile, `E` or Enter place it (held down, it leaves a line while walking) and
`Esc` lets it go. `R` turns the chosen entity —in this content, its
sibling along the other axis, such as `mead_hall_x` and `mead_hall_y`—, `[` and `]` go through the catalog, `,` and `.` through the
grass variants, `-` and `=` through the tint zones, and `Ctrl+Z` undoes. The player keeps
walking over what you build, with WASD.

What is built **is not saved yet**: it lives in memory while the window is open.

## Try the game without a keyboard

The game also runs **from a file**: a scene describes the world, what is built in
it, where the player is and a list of steps; the process runs them, writes the PNG screenshots
it is asked for, leaves a `report.json` next to them and quits on its own.

```sh
scripts/run-scene.sh scenes/scene.json
```

It serves to check a change without anyone in front of the game: placing entities, changing
the terrain, moving the player, changing the phase of the day and taking screenshots. The `settle` step waits until
the shadows are baked before a screenshot, so one never comes out half baked. On
Linux it runs without a display with `xvfb-run`. The full guide is in [docs/TESTBED.md](docs/TESTBED.md).

## CI

Every PR into `iso-rust` has to pass `.github/workflows/ci.yml`: `cargo fmt --check`, clippy
with `-D warnings` (native and wasm32), `cargo test` and the WASM build of the deployment. What each job runs and
how to make it a required check of the branch: [docs/CI.md](docs/CI.md).

## Sounds

The player sounds with WAVs generated in `content/sounds/` from the Strudel patterns
(<https://strudel.cc>) in `lib/music/` (the single source of truth). Macroquad plays them with
its `audio` feature (WAV/OGG through quad-snd), and a missing file makes that event silent,
without breaking the game.

To generate them again after editing a `.strudel`:

```sh
cd ../tools/sound-export
npm ci
npm run render
```

One sound per event: the one-shots play when jumping (louder in the air),
landing (louder the harder the impact), skidding, climbing and opening or closing the touch
inventory. The loops for walking,
running and flying with the jetpack follow the movement state. On the web, audio starts with the
user's first gesture. On touch screens, the bridge turns audio on when the finger is lifted
(`touchend`) and plays the pending sounds, including the opening one if the first touch was
on the backpack.

## Package for macOS

`scripts/build-macos.sh [--clean-save] [directory]` (`dist/` by default, ignored by git) builds the client in
release and assembles `dist/<Title>.app`: the renamed binary in `Contents/MacOS`, `content/` in
`Contents/Resources`, the icon `packaging/game.icns` (committed; `scripts/build-icon.sh` regenerates it
from `packaging/icon-player.png`), the `Info.plist` and an ad-hoc signature.
The full Xcode is not needed: it relies on the Command Line Tools (`codesign`, `plutil`; `sips` and
`iconutil` only in `scripts/build-icon.sh`).

The game's title has a single source: `GAME_TITLE` in `src/game/config.rs` (today "Yorch
Adventure"). The script reads it from there, so changing the name means editing that constant and packaging
again: the window title, the name of the `.app`, the `Info.plist` and the per-user save
directory update on their own. The bundle identifier
(`com.armada-io.yorch-adventure`) is independent of the title on purpose —it must stay
stable— and is changed with the `BUNDLE_ID` environment variable; the default icon is replaced with
`ICON_ICNS`. The bundle's version comes from `Cargo.toml`.

When launched from the `.app` (Finder) the process starts with `/` as its working directory: the client
finds the assets in `Contents/Resources` (the path as is when it exists next to the CWD, for development;
see `src/app/bundle.rs`) and saves in
`~/Library/Application Support/<GAME_TITLE>/saves/iso_save.json`. Outside the bundle the save stays
in `saves/iso_save.json` next to the CWD, as always. To try it: `open "dist/Yorch Adventure.app"`.
With `--clean-save` the script deletes that `iso_save.json` from Application Support before building (only that
file), handy to try a clean start.

## Run on the web

Build to WebAssembly and serve the result:

```sh
scripts/build-web.sh
PYTHONPATH=../engine/tools python3 -m iso_web serve dist --port 8765
```

The site has three routes served from the root of the domain:

- `http://127.0.0.1:8765/` — the presentation: the game's world **without any GUI on screen** (no border, no HUD).
- `http://127.0.0.1:8765/maker` — the world editor: a flat chunk and a panel of tools to build it (see [Edit a world](#edit-a-world)).
- `http://127.0.0.1:8765/ui/` — the catalog of the UI kit (clay and comic) the HUD is painted with: an interactive sample and every component. The game loads no HTML: the kit is exported to sprites (`node scripts/export-ui.cjs` → `content/ui/`) and Macroquad draws them natively and on the web. Guide in [`docs/UI-KIT.md`](docs/UI-KIT.md); item and tool icons are cut and outlined with `python3 scripts/build-ui-icons.py`.

`build-web.sh` puts the site together with the engine's `iso_web`, as `site.json` says (guide in [Publishing a game](../engine/docs/DEPLOYMENT.md)), and publishes all three: the page `web/index.html` in `dist/index.html` and identical copies in `dist/maker/index.html` and `dist/space/index.html` (a trailing slash works the same). The page uses `<base href="/">`, so the three routes load the same `.wasm` and the same `content/` from the root; that is why the site has to be served from the root of the domain —as Cloudflare does— and not from a subdirectory. The WASM client reads the route through the `iso_route_path` import (the same FFI pattern as local storage); the native build has no route and takes it from its arguments (`--maker`, `--space`; without them, the game, like the root). The server has to serve `dist/` from the root, because the page loads `iso-core.wasm`, `adapter.js` and
`content/` from the root of the site; do not open the HTML with `file://`. On localhost the page adds
a parameter to the WASM's URL so that a reload always brings the latest build.

**Loading screen and opening shot.** While the `.wasm` and the artwork download, the game shows its loading screen (a message and a bar at the bottom). When the whole download ends, the client calls the `iso_loading_done` import and shows "Tap to start": only a later touch counts (`web/index.html` records it and `iso_audio_unlocked` asks for it together with the page's audio). With that touch the opening shot comes in (`game/intro.rs`): the loaded world fades in from the loading image of the planet while the camera starts far away and slowly moves closer to the default zoom, without HUD or controls (2 s; a touch speeds it up). It adds no downloads. The native build shows it too, without the touch step.

**Installable PWA.** The page declares `manifest.json` (name "Yorch Adventure", `standalone` mode, colours `#122034`) with the icons in `web/icons/` (192, 512, maskable 512 and `apple-touch-icon` 180), generated from `packaging/icon-player.png` with Pillow. `sw.js`, which is the engine's, keeps the game's files in a single cache (`iso-files`) under the key `<path>?h=<hash>`: `iso_web` writes `asset-hashes.json` with the hash of each file and, after a deployment, a returning player only downloads the files whose hash changed (the others come from the cache without touching the network, and the obsolete ones are deleted). The page, `sw.js`, `manifest.json` and `asset-hashes.json` itself are never cached. On your computer it works the same, and a new build changes the hash of its `.wasm`.

`scripts/build-web.sh [directory]` (`dist/` by default, ignored by git) installs the toolchain
pinned by `rust-toolchain.toml` with its `wasm32-unknown-unknown` target, runs
`cargo build --release --locked --target wasm32-unknown-unknown --bin iso-core`, and puts in the
output directory the page `web/index.html` (also as `maker/index.html` and `space/index.html`), its
`adapter.js` (the FFI imports and the start of the `.wasm`), `content/` and the `.wasm`. It only builds the client's binary: `remeasure_atlas`
is a native tool. The page has a `viewport` that turns pinch zoom off and `touch-action: none` on the canvas: on iOS Safari that keeps WebKit from recognising gestures per touch —a pause of the main thread per touch that read as lost frames—.

The page loads Macroquad's official JavaScript bridge from the local copy `web/mq_js_bundle.js` and registers in
its `env` import reading the route (`iso_route_path`); `localStorage`, the coarse pointer and the sound's first tap
come from the engine's `iso-engine.js`. The client does not use
`web-sys`, because the `wasm-bindgen` glue code is not compatible with Macroquad's raw
loader. The local copy carries patches of our own: the
`touchstart`/`touchmove`/`touchend`/`touchcancel` listeners are `{passive: true}` and do not call
`preventDefault()` (the page cannot scroll or zoom), so that iOS Safari does not postpone
`requestAnimationFrame` during touches — without the patch, every touch lost a frame
of ~47 ms with the CPU at 0. If the bridge is ever replaced with a newer one,
the patch has to be applied again. The canvas is created without antialias except in `/space`: the scene arrives already
drawn in a texture, so multisampling only made the final composition more expensive on phones. The page references those two scripts with a manual `?v=` (see
`web/index.html`): without that suffix, Safari's heuristic cache served the old bridge for
days without asking for it again, and the bridge's fixes did not reach the phone. When you touch the bridge or
the adapter, raise the number. Even with passive listeners, iOS Safari postpones
`requestAnimationFrame` while a touch is in flight: on the phone "dropped" goes up ~1 per touch
with the CPU at zero. The page cannot avoid that, but it can keep it from looking
like a hitch, and that is the job of the pieces `adapter.js` adds to the loop:

- **The frame clock.** The adapter wraps `requestAnimationFrame` to keep the
  instant the browser passes to the callback and publishes it in the `iso_frame_timestamp` import,
  which the client reads in `loops::clock`. Before, the `delta` came from the wall clock Macroquad
  samples on entering the frame's body (`Date.now()`, with a resolution of 1 ms): that
  instant moves with the dispatch of events, so a touch turned an even cadence
  into an uneven one even when the frames were presented equally spaced. The timestamp of the
  rendering update does not move with events and has microsecond resolution. On top of that,
  the clock learns the real cadence (the median of 11 measurements), rounds the noise to it and spreads
  the postponed frame over the following ones instead of handing it whole to the simulation.
- **Pacing (`?fps=`).** By default the adapter delivers at most 60 frames per
  second, skipping the `requestAnimationFrame` calls that arrive early, and only
  does so when the display is clearly faster than that target (otherwise it delivers everything that
  arrives). So, with WebKit's "Prefer Page Rendering Updates near 60fps" flag **off** on
  a ProMotion iPhone, the game stays at a steady 60 instead of falling to the divisor of 30 that
  Safari picks when it cannot reach 120. `?fps=120` raises the target and `?fps=0` removes it.
- **A new world (`?fresh`).** On the web build, adding `?fresh` to the URL deletes
  `saves/iso_save.json` from `localStorage` before the client starts and leaves in
  `saves/iso_fresh_seed` a random seed (`crypto.getRandomValues`) that the client reads
  once and deletes: the game starts without a save and with a different world each time. The save keeps its
  seed (`systems.world`), so reloading without the parameter opens the same world again; each
  reload with `?fresh` rolls another. The editor's route (`/maker`) is not touched. Natively, the
  `--fresh` argument does the same: it deletes `saves/iso_save.json` next to the CWD (or in the
  `Application Support` folder of an `.app`) and rolls the seed from the clock. A save from before the
  stored seed opens with the default seed.
- **Saving by default (`FLUSH`, `?flush`).** The game loads and saves on its own. For a throwaway
  world, with a seed from the clock (`save::clock_seed`), that neither loads nor saves, whatever
  the route (`save::flush_requested` and the `keeps_save` of the start-up in `game::state`): natively,
  `FLUSH=1` (also `true`, `on` or `yes`); on the web, `?flush` in the URL (`web/adapter.js` leaves
  `saves/iso_flush` at `1` or `0` before starting). On the web, with `web/cloud-config.js` filled in, the
  save also syncs with Supabase (`web/cloud-save.js`). The editor and the scripted runs do not change.

## Prepare a deployment

The `wrangler.jsonc` at the root is the only site that is published (a Cloudflare Worker that serves `lib/dist`
as static assets), and `.github/workflows/deploy-cloudflare.yml` deploys it after running
`bash scripts/build-web.sh dist`. It needs a plain `python3` and no Node to build —cargo's first run installs the toolchain from
`rust-toolchain.toml`, and `lib/` has no `package.json` or
lockfile, so no JS dependency is installed—; `wrangler` only uploads the result.
The toolchain, `~/.cargo/registry` and `lib/target` stay cached. The client is self-contained: it neither reads nor writes anything outside
`lib/`; the source sprites live in `assets/` and the contract fixture in `crates/iso/tests/`.

The deployment does **not** regenerate the atlas: that needs Pillow and NumPy, so
`content/` is committed and `build-web.sh` only copies it. If you changed a sprite in `assets/`, regenerate the atlas and commit it before deploying:

```sh
scripts/build-atlas.sh
```

The script only needs the submodule `engine/` and a Python with Pillow and NumPy (the `.venv/` in `lib/` already has it; `PYTHON=/path/to/python` picks another interpreter).
Every source is a PNG.

The script runs the engine's packer (`scripts/pack-assets.py`, over `../engine/tools/iso_assets`), which rescales the PNGs to 320 px
per world tile and packs `content/images/atlas.png`, `atlas-1.png`… (pages 4096 px wide) with
their `content/json/assets.manifest.json`. The player's pose sheets do not fit in the atlas without losing
detail, so they are cut cell by cell and each sheet gets its own texture,
`content/images/player-16_<sheet>.png`, with its grid described in the manifest (schema 2); the sheets are the
sixteen-direction ones in `assets/player-16/`.
The cloud shadow pattern is not packed —the packer trims the transparent border of
each sprite, and a trimmed pattern stops tiling—, so `content/images/cloud-shadow.png` is committed as baked and `build-atlas.sh` only copies it. The voxel assets are rebuilt with their generator
(`../artifacts/vox/clay/vox_models.py`, `../artifacts/vox/clay/grass_clay.py`, `../artifacts/vox/clay/terrain_clay.py`) and packed again; the fixed sprites
(water, white shadow, cloud pattern) are changed by replacing the PNG in `assets/` and packing again.
`build.rs` checks at compile time that the atlas and
the manifest exist, and the client warns on the console when
`assets/shadow/white.png` is missing: the white square that shadows are drawn from without
switching textures.

Phones load a copy of everything at half size (`content/images/lite/`, `content/json/assets.lite.json`), which
`build-atlas.sh` generates with it; what happens when the artwork grows is in `docs/ASSET-PIPELINE.md`.

`cargo run --bin remeasure_atlas -- content/json/assets.manifest.json content/images/atlas.png .`
rewrites the geometry of an already packed atlas without rasterising anything.
