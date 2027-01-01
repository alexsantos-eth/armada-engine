# Debris

This domain knows which pieces each entity is put together from and how they fly off when it is gathered. Every entity is born from the pieces of the voxel kit (`artifacts/vox/clay/vox_prefabs.py`); the pipeline stores how in one JSON per model and renders each piece with Blender, and the game uses it so that, when what is gathered falls, its pieces burst out instead of just vanishing.

The mechanism is the engine's, [`debris`](../../../../../engine/crates/iso-engine-core/src/debris/mod.md): the blast, the fall over the terrain and the build run backwards. What is here is Armada's: its catalog and its settings.

- **The pieces** (`parts.rs`): `content/json/entity-parts.json` (from `vox_parts_pack.py`) holds, per entity sprite, the pieces in the order it was assembled: the name in the kit, the voxel where it is planted (`at`, over its lowest point) and the sprite it is drawn with (`debris/p_<hash>`, rendered with Blender and the same clay finish by `artifacts/vox/clay/vox_debris.py`, with the piece's origin at the foot of the anchor tile). A piece wider than the tile is rendered shifted (`shift`, in voxels) and the view puts it back (`MODEL.shift_to_grid`). Only entities with a harvest rule are there.
- **The settings** (`parts.rs`): `DEBRIS` is how things burst, fall and go together, and `MODEL` the voxels of the pipeline (128 per tile, 85 per block). Both are the engine's default values; to change one, change it there. `parse_parts` rejects a file measured in other units.
- **How a loose item looks** (`looks` in the same file): each item, and each horde boon, with the sprite of the piece that stands for it on the ground when it comes from no entity (`PartsCatalog::look`).

The view (`src/harvest/debris_view.rs`) puts each piece's sprite on screen and keeps the clocks; none of this is saved or touches the simulation.

## Public API

- [`DEBRIS`](parts.rs) — How the entities of the game come apart and go together: the engine's own values.
  - Declaration: `pub const DEBRIS: DebrisConfig = DebrisConfig::DEFAULT;`
- [`MODEL`](parts.rs) — The voxels of the asset pipeline: 128 per tile and 85 per block.
  - Declaration: `pub const MODEL: ModelUnits = ModelUnits::DEFAULT;`
- [`parse_parts`](parts.rs) — Reads `content/json/entity-parts.json`.
  - Signature: `pub fn parse_parts(json: &str) -> Result<PartsCatalog, PartsError> {`
- [`parts_key`](parts.rs) — The key a sprite is found by: its path without the `/assets/` in front or the extension behind.
  - Signature: `pub fn parts_key(sprite: &str) -> &str {`
- [`PartsCatalog`](parts.rs) — The parts of every entity that can be blown apart, found by their sprite.
  - [`of_sprite`](parts.rs): the parts of the entity drawn with `sprite` (`/assets/tree/block_2.png`), if it has any.
  - [`look`](parts.rs): the piece an item, or a boon of the raids, lies on the ground as.
  - [`len`](parts.rs), [`is_empty`](parts.rs): how many entities it knows.

From the engine: `blast`, `Body`, `DebrisConfig`, `EntityParts`, `Floor`, `Fragment`, `ModelUnits`, `Part`, `PartsError`, `Pose` and `volume_offset`.
