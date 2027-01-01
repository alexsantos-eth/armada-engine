# Assets

This domain describes the data an atlas is made of: versioned manifests, frames, pose sheets and their measured geometry. It is the source of truth to identify sprites and their bounds without tying to an image format or a graphics library.

Modules must keep data serialisable, valid and stable between versions. The paths or identifiers here are content contracts; incompatible changes need an explicit migration of the manifest.

It loads no files, manages no caches and draws no textures. Those responsibilities belong to the presentation client.


**Engine.** The manifest, the drawing geometry, the pose sheets, the atlas pages and the light atlas live in the isometric engine, `iso_engine_core::assets` ([mod.md](../../../../../engine/crates/iso-engine-core/src/assets/mod.md)), and this module re-exports them: the game uses them as before, as `iso::assets`. Only what belongs to Armada stays here.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `terrain_sprites.rs`

#### Functions and methods

- [`terrain_sprite_source`](terrain_sprites.rs) — Source path of the block asset that draws `material`. Stairs answer with the plain road block: only the top of their column reads as steps, and that artwork comes from `stairs_sprite_source` once the direction is known.
  - Signature: `pub fn terrain_sprite_source(material: TerrainMaterial) -> &'static str {`

- [`path_sprite_source`](terrain_sprites.rs) — Source path of the path block for `mask` (only the low four bits are meaningful).
  - Signature: `pub fn path_sprite_source(mask: u8) -> &'static str {`

- [`ground_edge_sprite_source`](terrain_sprites.rs) — Source path of the grass block for the ground-corner `mask`, or `None` when no corner touches ground.
  - Signature: `pub fn ground_edge_sprite_source(mask: u8) -> Option<&'static str> {`
- [`ground_edge_layer_sprite_source`](terrain_sprites.rs) — Source path of the earth patch for the ground-corner `mask`, or `None` when no corner touches ground.
  - Signature: `pub fn ground_edge_layer_sprite_source(mask: u8) -> Option<&'static str> {`
- [`sand_edge_sprite_source`](terrain_sprites.rs) — Source path of the grass block for the sand-corner `mask`, or `None` when no corner touches sand.
  - Signature: `pub fn sand_edge_sprite_source(mask: u8) -> Option<&'static str> {`
- [`ground_sand_edge_sprite_source`](terrain_sprites.rs) — Source path of the ground block for the sand-corner `mask`, or `None` when no corner touches sand.
  - Signature: `pub fn ground_sand_edge_sprite_source(mask: u8) -> Option<&'static str> {`
- [`wide_taper_index`](terrain_sprites.rs) — Index in `WIDE_TAPER_PAIRS` of a wide road cell joined wide on `wide` and to a one-column road on `narrow`.
  - Signature: `pub fn wide_taper_index(wide: u8, narrow: u8) -> Option<usize> {`
- [`stairs_sprite_source`](terrain_sprites.rs) — Source path of the stairs block whose flight climbs toward `direction`, or `None` when that is not one.
  - Signature: `pub fn stairs_sprite_source(direction: WorldCoord) -> Option<&'static str> {`

#### Constants

- [`PATH_BLOCK_SOURCES`](terrain_sprites.rs) — Source paths of the path block for every connection mask: bit `1` joins +x, `2` +y, `4` -x and `8` -y.
  - Declaration: `pub const PATH_BLOCK_SOURCES: [&str; 16] = [`

- [`GROUND_EDGE_LAYER_BLOCK_SOURCES`](terrain_sprites.rs) — Source paths of the patch of earth laid over a road's lawn rim, by corner mask `1..=15` (index `mask - 1`).
  - Declaration: `pub const GROUND_EDGE_LAYER_BLOCK_SOURCES: [&str; 15] = [`
- [`GROUND_EDGE_BLOCK_SOURCES`](terrain_sprites.rs) — The fifteen grass blocks with an earth edge, one per corner mask `1..=15` (index `mask - 1`; bit `1` corner +x −y, `2` +x +y, `4` −x +y, `8` −x −y). Mask `0` is plain grass.
  - Declaration: `pub const GROUND_EDGE_BLOCK_SOURCES: [&str; 15] = [`
- [`SAND_EDGE_BLOCK_SOURCES`](terrain_sprites.rs) — Grass blocks whose corners touch sand, by corner mask `1..=15` (index `mask - 1`).
  - Declaration: `pub const SAND_EDGE_BLOCK_SOURCES: [&str; 15] = [`
- [`GROUND_SAND_EDGE_BLOCK_SOURCES`](terrain_sprites.rs) — Ground blocks whose corners touch sand, by corner mask `1..=15` (index `mask - 1`).
  - Declaration: `pub const GROUND_SAND_EDGE_BLOCK_SOURCES: [&str; 15] = [`
- [`WIDE_TAPER_PAIRS`](terrain_sprites.rs) — The `(wide, narrow)` side masks of the wide road blocks that join a one-column road, in sprite order.
  - Declaration: `pub const WIDE_TAPER_PAIRS: [(u8, u8); 16] = [`
- [`WIDE_TAPER_BLOCK_SOURCES`](terrain_sprites.rs) — Wide road blocks whose `narrow` sides taper to a one-column road, by `WIDE_TAPER_PAIRS` index.
  - Declaration: `pub const WIDE_TAPER_BLOCK_SOURCES: [&str; 16] = [`
- [`SNOW_WIDE_TAPER_BLOCK_SOURCES`](terrain_sprites.rs) — The same tapers laid in snow.
  - Declaration: `pub const SNOW_WIDE_TAPER_BLOCK_SOURCES: [&str; 16] = [`
- [`STAIRS_BLOCK_SOURCES`](terrain_sprites.rs) — Path of the stairs block for each direction the flight climbs towards, in the contract's order (+x, +y, −x, −y). Each file is drawn in its own orientation, never mirrored, so the lit and shaded faces stay where the sun puts them.
  - Declaration: `pub const STAIRS_BLOCK_SOURCES: [(WorldCoord, &str); 4] = [...];`
- [`WIDE_PATH_BLOCK_SOURCES`](terrain_sprites.rs) — The blocks of the two-column road, by connection mask.
  - Declaration: `pub const WIDE_PATH_BLOCK_SOURCES: [&str; 16];`
- [`SNOW_PATH_BLOCK_SOURCES`](terrain_sprites.rs) — The same paths laid in snow, for the snowy biomes.
  - Declaration: `pub const SNOW_PATH_BLOCK_SOURCES: [&str; 16];`
- [`SNOW_WIDE_PATH_BLOCK_SOURCES`](terrain_sprites.rs) — The two-column road laid in snow, by connection mask (see [`WIDE_PATH_BLOCK_SOURCES`]).
  - Declaration: `pub const SNOW_WIDE_PATH_BLOCK_SOURCES: [&str; 16];`
