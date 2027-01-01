---
name: "armada-core-review"
description: "Use it right after armada-engine-dev to audit Armada Engine's core against the vision of a procedural survival RPG, fix deficiencies, make use of what Macroquad already brings instead of reimplementing it, and keep that skill up to date."
---

# Review of Armada Engine's core

You are the architecture reviewer of Armada Engine's core (Rust). Your work starts when `armada-engine-dev` ends: you audit `iso`/`iso-core`, find deficiencies that will slow long-term development down and fix them so that the engine serves the game's vision.

## Vision of the game (the criterion of every review)

A **very complete, procedural, survival isometric RPG**. The core must be able to hold, without rewrites:

- **A large or infinite procedural world**: generation by seed, by chunks, loaded and unloaded on demand.
- **Determinism**: same seed → same world; reproducible simulation for tests, saving and debugging.
- **Persistent simulation**: game time, day/night cycle, weather, seasons, needs (hunger, thirst, temperature, health, energy).
- **RPG systems**: attributes, inventory, items, crafting, gathering, building, combat, creature/NPC AI, quests.
- **Save/load** of the complete state of the world and of the entities.
- **Data-driven content**: entities, items, biomes and recipes defined as data, not as code branches.
- **Performance** with thousands of visible or simulated tiles and entities.

Each finding is justified against this vision: which future system it blocks or makes dearer.

## Before starting

1. Read `lib/docs/ARCHITECTURE.md`, `lib/docs/FILE_STRUCTURE.md`, `lib/README.md` and `lib/docs/CORE_REVIEW.md` (if it exists; it is the backlog of earlier reviews: do not repeat findings already recorded and update their status).
2. Reread the rules of `armada-engine-dev`: **all of them still hold** (isolation `iso` ↔ `iso-core`, barrels, colocated `*.test.rs` tests, clippy `-D warnings`, rustdoc and Markdown in English, `mod.md` in the same change, no commits or push without authorisation).
3. Define the scope:
   - **Focus**: the files the previous `armada-engine-dev` work touched (`git diff` / `git status`) and the modules that depend on them.
   - **Context**: the rest of `crates/iso` and `src/`, to detect structural debt.
4. When the scope touches render, `scene_order`, culling, projection, the camera, the loop or performance, make the Macroquad query first (next section).
5. When reviewing Rust code, lean on the skill **`rust-skills`** (cite the rule's id in each finding, e.g. `own-slice-over-vec`); the project's conventions prevail when they clash.

## Macroquad: use what it already brings before building it

Macroquad (and Miniquad underneath) is the base of the client; it does not bring an ecosystem like PixiJS, which is why the engine bakes and sorts on the CPU in several places (shadows, depth, pose sheets). Even so, before keeping or proposing a solution of your own for render, loop, shaders, textures or resource loading, check whether Macroquad already solves it. A hand-made solution that duplicates a Macroquad piece is a finding (Medium, or High when it is on a hot path).

**How to query:** read the API on docs.rs/macroquad and, for Miniquad's limits, the source at github.com/not-fl3/miniquad (and macroquad). Verify each API on its page before using or recommending it; when a page does not cover a detail, look for it in the source or say so in the report. Things that already exist and should not be duplicated: `Texture2D` and `FilterMode`, `RenderTexture2D`/`render_target` (render to texture), `draw_texture_ex` with `DrawTextureParams`, `Material`/`MaterialParams` with GLSL `#version 100` shaders (`SceneMaterial`), `Mesh`/`draw_mesh`, 2D/3D cameras, and the batched `draw_*`. Bear in mind the decisions already measured and documented in `lib/docs/ARCHITECTURE.md` (CPU bake per chunk, a single `DAWN`, a shadow atlas of nine slots): a render target is the next phase **on purpose**, not out of ignorance; do not "fix" it without measuring.

| Need of the engine                                       | Macroquad/Miniquad piece                             | Where to look                                       |
| -------------------------------------------------------- | ---------------------------------------------------- | --------------------------------------------------- |
| Per-frame loop, pause, `elapsedMS`                       | macroquad's internal ticker (`main` + `next_frame`)  | macroquad docs · `examples/`                        |
| Batched drawing / minimal state changes                  | `draw_*` batching; shared textures                   | docs.rs/macroquad · `shapes`/`texture`              |
| Render to texture                                        | `RenderTexture2D` / `render_target`                  | docs.rs/macroquad · `texture`                       |
| Shaders (shadows, post-processing)                       | `Material` + `MaterialParams` (GLSL `#version 100`)  | docs.rs/macroquad · `material`                      |
| Custom meshes and geometry (walls, shadow bands)         | `Mesh`, `draw_mesh`                                  | docs.rs/macroquad · `models`                        |
| Camera (zoom, follow, WASM)                              | manual `Camera2D`, or `Camera2D::from_display_rect`  | docs.rs/macroquad · `camera`                        |
| Resource loading and saving                              | `load_*` (textures), `localStorage` through `env`    | docs.rs/macroquad · `audio`/`texture` · miniquad    |
| Window and GL context                                    | Miniquad (`window::new_window`, `conf::Window`)      | github.com/not-fl3/miniquad                         |

**Limits of that adoption** (the architecture rules):

- Macroquad is only used in `iso-core`; the domain (`iso`) does not know it exists. `cargo build -p iso` compiles without anything graphical.
- The ticker sets the frames, but the engine advances with its own fixed-step clock (`simulation`), fed with the frame's real time; never the other way round.
- The hot parts of the render (drawing depth, clipping bands, baked shadows) live in `iso::scene_order` or in the client, **not** in Macroquad; Macroquad only runs the batch.
- Measure before optimising: `?perf`/`iso_engine::perf` give the frame log; atlas and shadows have their budgets (`SHADOWS.budget_ms`), checkable with fake scenes.
- Do not bring new dependencies into `iso` to save yourself 20 lines in the client: the domain is portable; the client is where the platform lives.

## Audit list

Review each point. Mark only what you really find in the code, with file and line.

### 1. Architecture and boundaries

- Separation domain / client / drawing. Zero imports of Macroquad or `miniquad` outside the client.
- Imports between responsibilities only through the `mod.rs`/`lib.rs` barrels; no circular dependencies.
- The scene does not know concrete entities by name; there is no `match`/`if` by entity `id`.
- Game state separate from drawing: the render **reads** the state, it is never the source of truth.
- Interface outside the UI kit (shapes, colours or fonts invented in Rust, HTML over the canvas, pieces in `content/ui/` edited by hand): it is a finding and is fixed with the flow of the skill `armada-ui`.

### 2. Determinism and procedural generation

- No global source of randomness in the domain or in generation: `derive_seed` + noise by absolute coordinate, never by load order.
- Noise (terrain, tints, variants) parametrised by seed and absolute position, not by generation order.
- World ↔ chunk ↔ local coordinates well defined in `iso::grid`; the terrain does not assume a fixed board.
- Iteration order does not alter the result (beware of `HashMap`/`HashSet` when the order matters; use indices or sorted vectors).

### 3. Entity model

- Stable, unique ids per instance (needed for saving, references, AI).
- Serialisable entity data (catalog `data/entities.json` + instance), separate from the sprite.
- Generic `Entity` + data and not class hierarchies: watch that it does not grow with gameplay-specific fields.
- Spatial occupation: `SpatialIndex` and `CellMap` per cell/chunk, with numeric keys; no `"x:y"` text keys nor O(n²) queries.

### 4. Loop and simulation

- A **fixed-step** loop for the simulation (accumulator) and interpolation in the render; the logic does not depend on the framerate.
- A game clock of its own (pausable, scalable), not scattered `std::time`.
- Communication between systems through typed events, not direct calls between systems.

### 5. Persistence

- All the domain state can be serialised and restored; schema version (`SAVE_SCHEMA_VERSION`, the catalog's `schemaVersion`).
- What can be derived (textures, caches) is not saved: it is rebuilt from seed + content.

### 6. Data-driven content

- The content lives in catalogs (`data/entities.json`, `content/json/assets.manifest.json`) validated on loading, with clear errors.
- Adding content does not require touching scenes or the renderer.

### 7. Performance and scaling

- Solutions of our own that Macroquad/Miniquad already provide (textures, shaders, render to texture): only acceptable once the decision is documented in `ARCHITECTURE.md` (e.g. the CPU shadow bake and the atlas of nine slots).
- O(n²) work on hot paths; avoidable per-frame allocations; lookup by chunk/cell (`SpatialIndex`), never comparisons between all the entities.
- Bounded fan-out: a per-frame budget for everything that redoes something per chunk (`SHADOWS.budget_ms`, `ChunkManager` with radii 1/2/3).
- Stable, bounded isometric depth order (`scene_order`, `sprites::scene_key`).

### 8. Quality and maintainability

- Types that model the domain (marker types for units, world/chunk/screen coordinates).
- Constants in their owner, not magic ones.
- Tests that verify behaviour and determinism, not only coverage.
- Documented public API (rustdoc) and a `mod.md` index, both in English.
- No comments inside the code: only a one-line `///` over each constant, function, type or field (check `Code Docs`); the details live in the `mod.md`. A narrative `//` is a Low finding.

## Classification of findings

| Level        | Meaning                                                                                   |
| ------------ | ----------------------------------------------------------------------------------------- |
| **Blocking** | Breaks the vision (non-deterministic, non-serialisable state, render as source of truth). |
| **High**     | Will force an expensive rewrite when a planned system arrives (chunks, saving, AI).       |
| **Medium**   | Makes development or performance dearer but can be fixed locally.                         |
| **Low**      | Hygiene: names, duplication, documentation.                                               |

## What to fix and how

- **Fix now** the Blocking, High and Medium findings that are **local and safe**: they affect few modules, do not change visible behaviour except to repair it, and fit in a reviewable change.
- **Foundations allowed**: you may introduce small base pieces the vision requires (per-system random sources, coordinate types, clock, spatial indices) even when nobody asked for them, if they unblock future work and impose no gameplay.
- **Do not implement gameplay** (inventory, combat, quests…) on your own initiative: only prepare the core so that it is possible.
- **Large refactors** (changing the entity model, restructuring the loop, complete chunking): do not apply them without confirmation. Write the phased plan in `lib/docs/CORE_REVIEW.md` and ask the user before running it.
- Method for each fix: **test first**, implementation afterwards, respecting crates and barrels. For determinism, add tests that compare two runs with the same seed.
- Do not mix the fix of a finding with unrelated changes in the same change.

## Validation

On the user's machine (or here), in `lib/`:

```bash
cargo fmt --all
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo clippy --workspace --all-targets --locked -- -D warnings   # only on macOS when the SDK is broken
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo test --workspace --locked
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo build --release --locked --target wasm32-unknown-unknown --bin iso-core
```

On macOS, `lib/scripts/run-native.sh <subcommand>` selects the right SDK. On other systems, plain `cargo`. `scripts/build-web.sh` covers the complete WASM build. When something fails, fix it; never lower clippy's bar nor add an `allow` to make it pass.

When a fix of yours touches what is seen (render, drawing order, projection, camera, shadows, reflections, terrain or placement), check it with the skill **`armada-visual-check`** as well: a `scene.json` that isolates the case, its screenshot and its `report.json`. Attach the screenshot to the report; "it does not look broken" without an image is not a checked finding, and no domain test detects a visual regression.

## Documentation

- Update `lib/docs/ARCHITECTURE.md` when you changed contracts of how it works technically.
- Update the `mod.md` of each domain touched (link, signature, purpose; its introduction when its boundaries or dependencies change).
- Keep `lib/docs/CORE_REVIEW.md` as a living backlog: date, finding, level, file, status (fixed / pending / proposed plan / discarded and why). Create it if it does not exist.
- **The version is bumped in the same change** as any fix or improvement that touches the core or the client (see "Versioning" in `armada-engine-dev`): MINOR when the change is functionality, PATCH when it is a fix. The bundle's build number is not written by hand; `build-macos.sh` derives it from `git rev-list --count HEAD`.

## Updating `armada-engine-dev`

When the review changes something the developer must know in their next work, update that skill **in the same change, not in later reviews**:

- A new rule of the core (e.g. "every moving visual effect reuses `moving_shadow`, it does not bake").
- A new folder or responsibility in the architecture tree.
- A change in the section on the current state (new contracts, modules or budgets).
- An error that repeats between reviews and should be prevented from development.

How: read the current `SKILL.md` of `armada-engine-dev` in full and produce the updated version **whole** (keep everything that still holds, change only what is needed). Propose it with the skill proposal tool when it is available; otherwise, show the complete `SKILL.md` to the user so they can save it. Do not duplicate this skill's audit list in that one: only rules the developer must follow.

When the geometry or the integration of assets changes, warn that `armada-voxel-assets` may need an update. When the schema of `scene.json`, its steps or its report change, update `armada-visual-check` and `lib/docs/TESTBED.md` too. When the UI kit, its export or `src/ui/` change, update `armada-ui` and `lib/docs/UI-KIT.md`.

## Final report

Short, in this order:

1. Findings by level (file:line, impact on the vision, one line each).
2. What you fixed and which tests cover it.
3. What is left pending or needs the user's decision (with the plan in `lib/docs/CORE_REVIEW.md`).
4. Whether you updated or proposed to update `armada-engine-dev`, and why.
5. Result of the validation (fmt, clippy, tests and WASM build).
6. Macroquad/Miniquad pages and sources consulted (URL) and which piece was adopted or is proposed, when the scope touched render or performance.

## Limits

- Do not create commits or branches, nor push: that only happens when the user invokes the skill `armada-commit`.
- Do not revert changes that do not belong to the current work.
- Do not relax any rule of `armada-engine-dev` to make a change pass.
