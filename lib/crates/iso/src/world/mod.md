# World

Armada's world in memory: its chunks, what stands on them and how they are saved. The engine does the streaming
(`iso_engine_core::world`, guide in [its `mod.md`](../../../../../engine/crates/iso-engine-core/src/world/mod.md)); this
module says what the world is made of.

It does not access the file system, the network or a database: `src/save` writes and reads the saves.

## Files

- [`chunk_manager.rs`](chunk_manager.rs) — `ChunkManager`, the one the client, the maker and the testbed use. It wraps the
  engine's with Armada's content and names.
- [`content.rs`](content.rs) — `ArmadaWorld`, the engine's `WorldContent`: the landscape, the catalog and `Growth` (biomes,
  wfc and settlements, each one optional). It also says how an entity is saved and restored.
- [`placement_task.rs`](placement_task.rs) — `PlacementTask`, the placing of one chunk in short steps.

The archive, the save format, its parser and the seed kept in a save are the engine's: `ChunkArchive`, `SavedChunk` and
`WorldSave`, here made of the materials of `iso::terrain`, and `parse_world_save`, `seed_systems`, `saved_seed` and `fresh_seed`.

## Placing a chunk

Each `step` of `PlacementTask` is a bounded unit of work. In order:

1. The lakes of the snowy biomes freeze, outside the settlements; the bare earth of the blocks turns into grass, so that
   their houses rise all the same; streets and roads between settlements are paved
   (`WorldSettlements::paving_over`), with no road over bare earth.
2. The passes of `entities::PlacementPass`: biome trees, lots, wfc and greenery.
3. Roads join the entities with `roadAccess`, what lost its footing is evicted and the decor is scattered.

Running the steps one by one or all at once gives the same chunk.

## Streaming

- `tick` discovers, shows and hides one chunk per frame, nearest first. The terrain is there at once; the entities arrive
  some frames later, from a thread.
- The web has no threads: `set_placement_budget` runs the steps on the frame's thread, for a few milliseconds of each
  `tick`. Then `ensure_entities` does not wait.
- `set_biomes`, `set_wfc` and `set_settlements` are called once on start, before the first `tick`; chunks already placed
  keep what they have.
- `next_unload_candidate` and `unload_chunk` bound a long session: what comes out goes to the archive.
- `revision` counts the edits from outside the stream, so that a view knows when to look again.

## Saves

The format is the engine's (`SAVE_FORMAT`, `SAVE_SCHEMA_VERSION`). An entity keeps its metadata and its `colorVariant`
in `state`. `load_from_save` returns the blueprints the catalog no longer defines; their entities are left out.

The seed of the world travels in `systems.world` (`{ "version": 1, "seed": <u64> }`), so that a world started with
`?fresh` reopens the same. A save without that part has no seed, and the client uses the default one.
