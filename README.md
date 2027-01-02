# 🗺️ Yorch Adventure

> An isometric clay-voxel world, generated procedurally, where you land on a planet, gather resources, trade in the villages and upgrade your tools.

---

<p align="center">
  <img src="./lib/reference/yorch-adventure-banner.jpg" alt="Yorch Adventure — Yorch explores a tropical coast, a forest and an isometric village" width="900" />
</p>

---

## 🎮 About the game

**Yorch Adventure** (codename *Armada*) is an isometric exploration and survival game written in Rust on [Macroquad]. It runs natively (macOS) and on the web (WASM). The terrain is generated from a seed and streamed in chunks as you move, with dynamic shadows that turn with the day/sunset/night cycle, point lights, water reflections, particles and positional sound.

The hero walks, runs, jumps (double jump with a flip), swims, climbs and can put on a jetpack to fly. They gather wood, stone and plants with the tools they carry, sell at the village market stall, buy materials and upgrade their tools at the smithy with the coins they earn. The full loop (tools, shop, ships and new planets) is in the [game design](lib/docs/GDD.md).

<p align="center">
  <img src="https://raw.githubusercontent.com/alexsantos-eth/armada-engine/readme-assets/reference.png" alt="Recent screenshot of the game: the monkey hero at the spawn point, surrounded by isometric terrain" width="800" />
  <br>
  <em>Fresh screenshot of the spawn point (scene <code>pr-spawn</code>), taken again automatically on every change to <code>lib/</code> in <code>iso-rust</code>.</em>
</p>

### 🔖 Version

| Component | Version |
|-----------|---------|
| **Game (iso-core)** | **0.198.28** |
| Graphics-free domain (`iso`) | 0.39.13 |
| Isometric engine (`iso-engine`) | 0.30.1 |
| Graphics / window | Macroquad 0.4.16 |
| Language | Rust 1.99.1 (edition 2024) |

---

## ✨ Features

- 🌍 **Procedural world** from a seed: biomes (temperate forest, taiga, autumn forest, savanna and tundra, with beaches, sand and snow), WFC placement, roads, stairs and zoned villages, signposts at their exits and the player's crashed ship.
- 🌅 **Day/sunset/night cycle** with baked and volume shadows, relief from normal maps, campfire and lamppost lights, windows lit at night, light shafts, bloom and depth of field. A day clock shows the phase.
- 🏃 **Full movement:** walk, run, jump, double jump with a flip, swim, climb and jetpack.
- 🪓 **Gathering** trees, rocks and plants with tools, with drops, a pick-up magnet and an inventory in a slot bar.
- ⚔️ **Hordes and defences:** clay enemies that rise from the ground every so often (more at night, with a king every five hordes), automatic attack, upgrades on level up and towers built with what you gather.
- 🛒 **Economy:** coins, a market stall (materials) and a smithy with a daily shelf of tools; items have a rarity.
- 🗺️ Round **minimap** with a compass and a single backpack menu.
- 🐰 **Wildlife:** crabs on the sand, rabbits on the grass, deer in the forest and chickens in the villages.
- 🚀 Third-person 3D **space minigame** (route `/space`) to travel between planets.
- 🧰 World **editor** at the route `/maker` ("Creative" mode on the loading screen, or `--maker` natively).
- 🌐 **Spanish and English** (`--lang=` natively, `?lang=` on the web).
- 💾 **Saved** games.
- 📱 **Touch controls** with a single floating joystick, made to play with one hand.
- 🎵 **Sound** generated from [Strudel](https://strudel.cc) patterns, with volume by distance.
- 🎨 **Clay art**: pieces of a prefab kit assembled in code and rendered as meshes in Blender.

---

## 🕹️ Controls

Keys can be changed in "Settings", on the start screen; these are the defaults.

| Action | Keyboard | Touch |
|--------|----------|-------|
| Move | `WASD` or arrows | Floating joystick (wherever you rest your thumb) |
| Run | `Shift` | Push the joystick all the way |
| Jump | `Space` | Tap the screen while moving |
| Double jump / flip | `Space` in the air | Another tap while still moving |
| Jetpack | `J` (on/off); while wearing it, hold `Space` in the air | HUD switch |
| Gather | Hold `E` next to the object | Hold the joystick still |
| Save the game | `F5` or `Ctrl+S` | — |
| Backpack | `I` (`Esc` closes it) | HUD button |
| Minimap | `M` | Compass button |
| Day clock | `C` | Clock button |
| Toggle terrain / grid | `T` | — |
| Show performance | `P` | — |
| Show/hide the panel | `H` | — |

In the `/maker` editor, `1`–`7` pick a tool, `R` turns the entity, `H` shows the data and the bar's button undoes.

---

## 🛠️ How to run it

### Requirements

- [Rust](https://rustup.rs/): `lib/rust-toolchain.toml` pins the version.
- On Linux, `libasound2-dev` (ALSA), even for the tests.

### Native

```bash
git clone https://github.com/alexsantos-eth/armada-engine.git
cd armada-engine/lib

scripts/run-native.sh                           # cargo run --locked
scripts/run-native.sh run --release --locked    # release
scripts/run-native.sh run --locked -- --maker   # world editor
```

The window opens at **960×600 px**. The world comes from the default seed; there is nothing to configure.

### Web (WASM)

`lib/scripts/build-web.sh` compiles the client to WASM and puts the site together with the engine's [`iso_web`](engine/docs/DEPLOYMENT.md), as `lib/site.json` says. `.github/workflows/deploy-cloudflare.yml` deploys it to Cloudflare (the `armada` Worker with static assets, `wrangler.jsonc`): production when a PR merges into `iso-rust`, and one preview URL per PR.

### Testing without a keyboard

A JSON scene describes the world, what is built, the player and a list of steps; the game runs it, saves PNG screenshots and a `report.json`, and quits:

```bash
cd lib
xvfb-run -s "-screen 0 1200x800x24" scripts/run-scene.sh scenes/pr-village.json   # on Linux without a display
```

Full guide in [`lib/docs/TESTBED.md`](lib/docs/TESTBED.md).

### The engine

The isometric engine lives in its own repo, [`iso-engine`](https://github.com/alexsantos-eth/iso-engine), linked as a submodule in `engine/`. Without it the game does not compile:

```bash
git submodule update --init   # the first time, and when a PR moves the engine's version
```

### Quality

```bash
cd lib
scripts/run-native.sh test --workspace --locked
scripts/run-native.sh clippy --workspace --all-targets --locked -- -D warnings
```

Every PR into `iso-rust` goes through `CI` (fmt, native and wasm32 clippy, tests, WASM build) and `Format` (title and commits `<feat|fix|docs|refactor|perf|chore>(scope): description`). Details in [`lib/docs/CI.md`](lib/docs/CI.md).

---

## 🧱 Project structure

```
armada-engine/
├── README.md                 # this showcase
├── wrangler.jsonc            # web deployment (Cloudflare)
├── engine/                   # submodule iso-engine: the isometric engine, in its own repo
├── lib/                      # the game (Rust + Macroquad)
│   ├── Cargo.toml            # workspace; package iso-core
│   ├── src/                  # client: app, game, player, terrain, rendering, lighting, ui, gui, npc, shop, space, maker, touch…
│   ├── crates/iso/           # graphics-free domain (world, biomes, economy, npc, ai, i18n…)
│   ├── assets/               # source of every asset: sprites, normals, parts.json, prefabs, icons
│   ├── data/                 # hand-written catalogs: entities, biomes, items, economy, settlements, wfc
│   ├── content/              # packed, regenerable output: atlas, ui, sounds, fonts
│   ├── scenes/               # JSON scenes for the testbed and the PR screenshots
│   ├── web/                  # web shell, and the clay UI kit (HTML/CSS) in web/ui
│   ├── music/                # sound patterns (.strudel)
│   ├── scripts/              # run-native, run-scene, build-web, build-atlas, export-ui…
│   ├── packaging/            # macOS app icon
│   ├── docs/                 # architecture, GDD, asset pipeline, testbed, CI…
│   └── reference/            # README images
├── artifacts/vox/            # generators in code (clay, player, crab, rabbit, chicken, deer, enemies, space) and Blender scripts
├── tools/sound-export/       # renders the Strudel patterns to WAV
├── .github/                  # CI, PR screenshots and README refresh
└── .claude/ and .agents/     # instructions and skills of the repo
```

`lib/content/` is never edited by hand: the project's scripts regenerate it.

### 📚 Documentation

| Topic | Document |
|-------|----------|
| Engine architecture | [`ARCHITECTURE.md`](lib/docs/ARCHITECTURE.md) |
| Game design | [`GDD.md`](lib/docs/GDD.md) |
| Asset pipeline | [`ASSET-PIPELINE.md`](lib/docs/ASSET-PIPELINE.md) |
| UI kit | [`UI-KIT.md`](lib/docs/UI-KIT.md) |
| Scene testbed | [`TESTBED.md`](lib/docs/TESTBED.md) |
| Villages and placement | [`SETTLEMENT-ZONES.md`](lib/docs/SETTLEMENT-ZONES.md), [`WFC-PLACEMENT.md`](lib/docs/WFC-PLACEMENT.md) |
| Space and planets | [`ESPACIO.md`](lib/docs/ESPACIO.md), [`PLANETAS.md`](lib/docs/PLANETAS.md) |
| Practices, file structure and CI | [`PRACTICES.md`](lib/docs/PRACTICES.md), [`FILE_STRUCTURE.md`](lib/docs/FILE_STRUCTURE.md), [`CI.md`](lib/docs/CI.md) |

---

## 📄 License

Private game engine project. The art assets (sprites, model generators, clay renders) are part of the official *Yorch Adventure* kit.

---

<p align="center">
  <b>Yorch Adventure</b> — walk, jump, gather, fly. A clay world is waiting for you.
</p>

[Macroquad]: https://macroquad.rs
