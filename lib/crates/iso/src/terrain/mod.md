# Terrain

The terrain (columns, materials, noise, generation, connection masks, stairs and appearance) lives in the isometric engine: `iso_engine_core::terrain` ([mod.md](../../../../../engine/crates/iso-engine-core/src/terrain/mod.md)). This module re-exports it whole, so the game still uses it as `iso::terrain`.

## Public API

- [`WORLD_SEED`](mod.rs) — The seed of the world the game starts: today it is the engine's default seed (`DEFAULT_SEED`).
