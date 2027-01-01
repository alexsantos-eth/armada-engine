# Terrain

This client domain builds the visible views, looks and blocks of the terrain from `iso::terrain`. It turns columns, materials and logical appearance into sprite compositions and draw commands.

It must reuse the shared conventions of projection, assets and scene order. Invalidating views and reusing visual resources are kept here, apart from the generation of the terrain.

It does not change the topology or the seed of the world. The `iso` crate is still the authority on terrain data.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `terrain_view.rs`

#### Constants

- [`MATERIALS`](terrain_view.rs) — Every terrain material, in the order the view's arrays index them.
  - Declaration: `pub const MATERIALS: [TerrainMaterial; 6] = [ TerrainMaterial::Water, TerrainMaterial::Sand, TerrainMaterial::Ground, TerrainMaterial::Grass, TerrainMaterial::Path, TerrainMaterial::Stairs, ];`

- [`MATERIAL_SLOTS`](terrain_view.rs) — How many slots an array indexed by material needs.
  - Declaration: `pub const MATERIAL_SLOTS: usize = MATERIALS.len();`

#### Functions and methods

- [`slot`](terrain_view.rs) — Returns the position of `material` inside the arrays indexed by material.
  - Signature: `pub const fn slot(material: TerrainMaterial) -> usize {`

### `terrain_view_appearance.rs`

#### Functions and methods

- [`new`](terrain_view_appearance.rs) — Resolves the catalogue, asking `artwork` for the frame and the top-face measurement of each top a column can grow; when it receives the world's biomes, each biome paints its own grass and earth, otherwise the whole world keeps the global palette.
  - Signature: `pub fn new( seed: u64, artwork: impl Fn(&str) -> Option<BlockArt>, biomes: Option<&WorldBiomes>, ) -> (Self, Vec<&'static str>) {`

- [`dressing_mut`](terrain_view_appearance.rs) — The cells dressed by hand: what the maker writes its strokes into.
  - Signature: `pub fn dressing_mut(&mut self) -> &mut Dressing {`

- [`tint_zones`](terrain_view_appearance.rs) — How many colour zones a material's palette has at a column (0 when it is not tinted there): what a chosen zone is an index of.
  - Signature: `pub fn tint_zones(&self, material: TerrainMaterial, x: i32, y: i32) -> usize {`

- [`top_count`](terrain_view_appearance.rs) — How many tops the grass can grow: what a chosen top is an index into.
  - Signature: `pub fn top_count(&self) -> usize {`

- [`tint`](terrain_view_appearance.rs) — What a block of `material` resting on column `(x, y)` is multiplied by; with biomes, the tint comes from the palette of the biome that covers the column, without biomes from the global one. A tile dressed by hand keeps its chosen zone; the rest follow the noise.
  - Signature: `pub fn tint(&self, material: TerrainMaterial, x: i32, y: i32) -> Color {`

- [`top`](terrain_view_appearance.rs) — The artwork of the top face column `(x, y)` grows, when its material grows anything there. A tile dressed by hand grows what it was given, or stays plain; the rest follow the noise.
  - Signature: `pub fn top(&self, material: TerrainMaterial, x: i32, y: i32) -> Option<BlockArt> {`
- [`TerrainLook::is_snowy`](terrain_view_appearance.rs) — Whether snow lies over column `(x, y)`: its biome is a snowy one.
  - Signature: `pub fn is_snowy(&self, x: i32, y: i32) -> bool {`
- [`TerrainLook::plain`](terrain_view_appearance.rs) — Which look of the plain block column `(x, y)` shows where it grows nothing.
  - Signature: `pub fn plain( &self, material: TerrainMaterial, x: i32, y: i32, ) -> Option<BlockArt> {`

### `terrain_view_blocks.rs`

The ground is drawn by `iso_engine::blocks::collect_blocks`: which blocks of a column show, their depth, the roads, the edges, the stairs and the shade on them are the engine's. This file gives it the game's artwork (`TerrainFrames`), what the biomes and the maker put over it (`DressedTerrain`) and the world to read (`TerrainLand`).

#### Types

- [`TerrainFrames`](terrain_view_blocks.rs) — The blocks of the ground, resolved once against the atlas: a `BlockSet` with the plain blocks, the stairs, the roads (one and two columns wide, and the tapers between them), the edges of grass with earth, grass with sand and earth with sand, and the earth patches over a road's corners; plus the same roads laid in snow. A snow road the atlas lacks falls back to the plain one.
  - Declaration: `pub struct TerrainFrames { blocks: BlockSet<TerrainMaterial>, snow_roads: RoadArt, }`

- [`DressedTerrain`](terrain_view_blocks.rs) — The `BlockLook` of the game. Over the bare blocks it lays the snow of the snowy biomes (which covers the roads and hides the edges), the plants and stones of `TerrainLook::top`, the alternate plain looks and the tints. An edge wins over a plant: a block that blends with its neighbour grows nothing.
  - Declaration: `pub struct DressedTerrain<'a> { pub frames: &'a TerrainFrames, pub look: &'a TerrainLook, }`

- [`TerrainLand`](terrain_view_blocks.rs) — The `BlockWorld` of the game: columns from the `ChunkManager`, water from the frame's `WaterField` and the shade of the stairs from the baked shadows.
  - Declaration: `pub struct TerrainLand<'a> { pub manager: &'a ChunkManager, pub water: &'a WaterField, pub shadows: Option<&'a ShadowScene>, }`

#### Functions and methods

- [`TerrainFrames::new`](terrain_view_blocks.rs) — Resolves every block with `art`, which finds a source in the atlas. It returns, in that order, the blocks, the materials without one and the masks of the road blocks that are missing.
  - Signature: `pub fn new(art: impl Fn(&str) -> Option<BlockArt>) -> (Self, Vec<TerrainMaterial>, Vec<u8>) {`

#### Constants

- [`TERRAIN_LAYER`](terrain_view_blocks.rs) — Terrain draws below everything that stands on it. It is the engine's default layer for blocks.
  - Declaration: `pub const TERRAIN_LAYER: i32 = BlockConfig::DEFAULT.layer;`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `terrain_view_appearance.rs`

#### Internal constants

- [`GRASS_TINTS`](terrain_view_appearance.rs) — Grass zones, from the lowest noise to the highest: lush and darker, slightly darker, plain, yellowish.
  - Declaration: `const GRASS_TINTS: (f64, &[u32]) = (10.0, &[0xbfd5bd, 0xdde9d4, 0xffffff, 0xfff0c0, 0xffe49c]);`

- [`LAND_TINTS`](terrain_view_appearance.rs) — Bare ground and the broader land tones: much subtler than the grass, because dirt has no season.
  - Declaration: `const LAND_TINTS: (f64, &[u32]) = (11.0, &[0xffffff, 0xfffbea, 0xf4f9df, 0xf2f5d6]);`

- [`GRASS_TINT_SCALE`](terrain_view_appearance.rs) — Scale of the grass and path colour zones, in world columns.
  - Declaration: `const GRASS_TINT_SCALE: f64 = 10.0;`

- [`GROUND_TINT_SCALE`](terrain_view_appearance.rs) — Scale of the bare-ground colour zones, in world columns.
  - Declaration: `const GROUND_TINT_SCALE: f64 = 11.0;`

- [`GRASS_TOPS`](terrain_view_appearance.rs) — The extra tops a grass column can grow, and the share of all grass each should cover.
  - Declaration: `const GRASS_TOPS: &[(&str, f64)] = &[ ("/assets/grass/block_flowers.png", 0.05), ("/assets/grass/block_flowers_2.png", 0.04), ("/assets/grass/block_wildflowers_red.png", 0.025), ("/assets/grass/block_wildflowers_white.png", 0.025), ("/assets/grass/block_leaves.png", 0.04), ("/assets/grass/block_pebbles.png", 0.035), ("/assets/grass/block_mushrooms.png", 0.015), ];`

### `terrain_view_blocks.rs`

#### Internal functions

- [`edges`](terrain_view_blocks.rs) — The artwork of edge blocks, whose sources start at the mask `1`.
  - Signature: `fn edges(sources: &[&str; 15], art: &impl Fn(&str) -> Option<BlockArt>) -> MaskArt {`
