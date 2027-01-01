# CORE_REVIEW.md — open debt of the engine core

Living backlog of the `armada-core-review` skill. It only lists what is still open: each row carries its detection date, level (Blocker / High / Medium / Low), file, impact on the vision of the game (an isometric procedural survival RPG: world from a seed, persistent simulation, complete saves, content as data) and the plan. A fixed finding leaves the table in the same change that fixes it; the history of each fix is in git and the current design is in [ARCHITECTURE.md](ARCHITECTURE.md) and in each domain's `mod.md`.

## Open

| Date | Finding | Level | File | Plan |
| ----- | -------- | ----- | ------- | ---- |
| 2026-11-10 | The world's clock (`WorldClock`) is not persisted: on reopening a save the world goes back to 08:00 and the shadow phase restarts. It blocks the persistent simulation (day/night, weather, seasons) | Medium | src/game/state.rs, src/game/frame.rs, src/save/ | Save the clock with the other state objects (`player`, `systems`) and version the format; it is settled with the persistence design |
| 2026-11-12 | What the editor builds is not saved: the edited chunk and its dressing per tile live only in memory (`SavedChunk.changes` exists but `save_chunk` writes it empty, and the dressing has no place in the format) | Medium | crates/iso/src/world/save.rs, crates/iso/src/maker/dressing.rs, src/game/frame.rs | Persist the edited chunk and its dressing and allow exporting it as content; it touches the save format, like the clock |
| 2026-11-12 | The editor's history copies the whole chunk and all the dressing before each stroke (40 steps × 1024 columns); with more than one editable chunk the cost grows with the edited world and not with the stroke | Medium | crates/iso/src/maker/history.rs | If the editor goes beyond one chunk, keep the delta of the stroke instead of the chunk; measure first with `src/perf` |
| 2026-11-16 | The queue of about 1,000 draws is sorted whole every frame (0.62 ms); `sort_unstable_by` will not do because reflection copies tie and depend on insertion order | Low | src/assets/sprites.rs | Merge by chunk ranges or a stable bucket sort |

## Rules the core meets

The review checks each point with file and line before closing it:

- **Boundaries.** `iso` imports nothing graphical (`cargo build -p iso` compiles without Macroquad); the `iso-core` client only reads the domain's state and is never its source of truth. The scene does not branch by entity type: everything comes from the catalog.
- **Determinism.** No global `rand` in the domain or in generation: streams are derived with `derive_seed` and noise is parameterised by seed and absolute coordinates, so a chunk comes out the same in any discovery order.
- **Simulation.** Fixed step with an accumulator (`iso::simulation`) and a clock of its own, independent of the frame rate.
- **Data.** Entities, biomes, items, economy, settlements and WFC are content validated on load, with errors that say what was found. Adding content does not touch the scene or the render.
- **Persistence.** Seed plus deltas are saved (discovered chunks, entities with state, player, inventory); what can be derived (textures, shadows, sprites) is rebuilt.
- **Render.** Macroquad already batches: the scene is sorted by a stable depth key (`iso::scene_order`) and off-screen columns are dropped before projecting them. wgpu is not adopted (measured: the scene fits in 1 to 3 batches).
- **Code and docs.** The code describes the current state with minimal comments: a single `///` line per item. The reasons, the figures, the contracts and the edge cases live in `docs/` and, in full detail, in each domain's `mod.md`.

## Review 2026-11-30 — legacy clean-up

Scope: all of `lib/` (the `iso` domain and the `iso-core` client) and its documents.

- **Fixed, Medium.** `iso::assets::ink` kept the vector art measurer (`asset_ink`, `data_tiles`, `visible_elements`, `attribute`, `points`) without any production caller, only tests, besides `SVG_*` constants and `svg_root` names in the atlas tools. The parser is removed, the constants become `TEMPLATE_*`, `raster_ink` is called `measure_ink` and the tools speak of `asset_root`. Covered by the tests of `ink.test.rs` and `layout.test.rs`, which now measure from pixels.
- **Fixed, Low.** 219 documentation comments ended mid-sentence. They were restored in full, and every reference to earlier implementations was taken out of them (the TypeScript and Pixi client, figures of previous versions, the SVG generator, `web/public` paths, dates and proper names in tests).
- **Fixed, Low.** The `--plain` flag is removed (it did nothing a native run without arguments did not already do), and so is the default root `public` of `remeasure_atlas` (today `.`, as the README documents).
- **Fixed, Low.** The `mod.md` files linked to specific lines of code (`#L123`) that went stale with every change; now they link to the file. The 99 catalog descriptions that ended mid-sentence were completed and the entries of functions that no longer exist were removed.
- **Fixed, Low.** The player's pose modules (`artifacts/vox/player/player_*.py`) and `iso_lib.py` kept the SVG drawing with shapely, which nobody ran any more. Only the poses remain; `iso_lib.py` and `player.py` are deleted and `CX`, `CY` move to `player_render.py`. The jetpack's sheet is now drawn with `player_model.py`. Checked: the 1,216 poses `poses_of` reads are identical before and after, and a cell of walk, idle and flip redraws pixel by pixel the same as the published sheet.
- **Docs rewritten in the present.** `WFC-PLACEMENT.md` and `SETTLEMENT-ZONES.md` were plans in phases with history; now they describe the current design. `ASSET-PIPELINE.md`, `ARCHITECTURE.md` and `README.md` lose the migration dates and the comparisons with the previous generator. This file stops being a chronicle of reviews.
- **No changes in `armada-engine-dev` or in the geometry of assets.** `iso-asset-generator` no longer exists; the template canvas and the manifest format do not change.
