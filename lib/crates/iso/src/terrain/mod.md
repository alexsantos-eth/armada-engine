# Terrain

What the land of Armada is made of. The mechanism (columns, noise, generation, connection masks, stairs and appearance)
lives in the engine, `iso_engine_core::terrain` ([mod.md](../../../../../engine/crates/iso-engine-core/src/terrain/mod.md)), which knows
materials only by what they do; grass, sand and ice are of this game. Everything else of the engine's module is re-exported,
so the game uses it all as `iso::terrain`.

## Public API

### `material.rs`

- [`TerrainMaterial`](material.rs) — The materials: water, sand, ground, grass, path, stairs and ice. Saves and catalogs write
  them in lowercase. Nothing stands on stairs or ice, and ice has a fifth of the grip of the rest.
- [`LAND`](material.rs) — What the generator lays in each part of the landscape.
- [`ROADS`](material.rs) — What roads are laid with; `world::placement_task` gives it to the engine.
- [`TerrainColumn`, `TerrainBlock`](material.rs) — Those of the engine, made of these materials.

### `generator.rs`

- [`TerrainGenerator`](generator.rs) — The engine's, with the materials of the game.
- [`terrain_generator`](generator.rs) — A generator for a valid configuration, laying `LAND`.
  - Signature: `pub fn terrain_generator(config: TerrainConfig) -> Result<TerrainGenerator, InvalidTerrainConfig> {`
- [`WORLD_SEED`](generator.rs) — The seed of the world the game starts: today it is the engine's default seed (`DEFAULT_SEED`).
