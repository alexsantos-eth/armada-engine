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
  - Signature: `pub fn new( seed: u64, artwork: impl Fn(&str) -> Option<(SpriteFrame, InkBox)>, biomes: Option<&WorldBiomes>, ) -> (Self, Vec<&'static str>) {`

- [`dressing_mut`](terrain_view_appearance.rs) — The cells dressed by hand: what the maker writes its strokes into.
  - Signature: `pub fn dressing_mut(&mut self) -> &mut Dressing {`

- [`tint_zones`](terrain_view_appearance.rs) — How many colour zones a material's palette has at a column (0 when it is not tinted there): what a chosen zone is an index of.
  - Signature: `pub fn tint_zones(&self, material: TerrainMaterial, x: i32, y: i32) -> usize {`

- [`top_count`](terrain_view_appearance.rs) — How many tops the grass can grow: what a chosen top is an index into.
  - Signature: `pub fn top_count(&self) -> usize {`

- [`tint`](terrain_view_appearance.rs) — What a block of `material` resting on column `(x, y)` is multiplied by; with biomes, the tint comes from the palette of the biome that covers the column, without biomes from the global one. A tile dressed by hand keeps its chosen zone; the rest follow the noise.
  - Signature: `pub fn tint(&self, material: TerrainMaterial, x: i32, y: i32) -> Color {`

- [`top`](terrain_view_appearance.rs) — The artwork of the top face column `(x, y)` grows, when its material grows anything there. A tile dressed by hand grows what it was given, or stays plain; the rest follow the noise.
  - Signature: `pub fn top(&self, material: TerrainMaterial, x: i32, y: i32) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainLook::is_snowy`](terrain_view_appearance.rs) — Whether snow lies over column `(x, y)`: its biome is a snowy one.
  - Signature: `pub fn is_snowy(&self, x: i32, y: i32) -> bool {`
- [`TerrainLook::plain`](terrain_view_appearance.rs) — Which look of the plain block column `(x, y)` shows where it grows nothing.
  - Signature: `pub fn plain( &self, material: TerrainMaterial, x: i32, y: i32, ) -> Option<(SpriteFrame, InkBox)> {`

### `terrain_view_blocks.rs`

#### Functions and methods

- [`new`](terrain_view_blocks.rs) — Resolves each material against the atlas: its block and its reflection sprite, and the sixteen road blocks by connection mask (bit `1` +x, `2` +y, `4` −x, `8` −y). It returns, in that order, the materials without a block, those without a reflection sprite and the masks of the road blocks without a variant. Water has no reflection by design, so it is never listed as a missing one.
  - Signature: `pub fn new( atlas: &SpriteAtlas, ) -> (Self, Vec<TerrainMaterial>, Vec<TerrainMaterial>, Vec<u8>) {`

- [`frame`](terrain_view_blocks.rs) — The block frame of `material`, already resolved against the atlas.
  - Signature: `pub fn frame(&self, material: TerrainMaterial) -> Option<(SpriteFrame, InkBox)> {`

- [`path`](terrain_view_blocks.rs) — The path block artwork whose strips join the sides of connection mask `mask`.
  - Signature: `pub fn path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`

- [`stairs`](terrain_view_blocks.rs) — The stair block whose climb goes towards `direction`, the one `iso::terrain::stairs_direction` returns for that column.
  - Signature: `pub fn stairs(&self, direction: WorldCoord) -> Option<(SpriteFrame, InkBox)> {`

- [`collect_terrain_sprites`](terrain_view_blocks.rs) — Queues the sprites of `columns`, which the caller sorts and draws with everything else. The surface block `Path` draws the variant whose connection mask (`iso::terrain::connection_mask` over the surfaces of `surface_at`) matches; a missing variant falls back to the plain road block. The terrain does not reflect in the water; where a wall comes out of the water, it queues the foam that goes up its face (`WallFoam`) and that of the shore over the water (`Foam`), after the reflections, and it skips the blocks the water in front covers. `surroundings` is how the world answers for the tiles around a column, and `screen` is the window size each block's visibility is checked against; the water comes already indexed in `WaterField`, so the pass looks up no columns per cell.
  - Signature: `pub fn collect_terrain_sprites<H, W, S>( columns: &[TerrainColumn], projection: ProjectionConfig, frames: &TerrainFrames, look: &TerrainLook, surroundings: Surroundings<H, W, S>, screen: (f64, f64), out: &mut Vec<SpriteDraw>, ) where H: Fn(WorldCoord) -> Option<i32>, W: Fn(i32, i32) -> Option<WaterCell>, S: Fn(WorldCoord) -> Option<TerrainMaterial> {`
- [`TerrainFrames::snow_path`](terrain_view_blocks.rs) — The path block of `mask` laid in snow, or the plain one where the atlas has none.
  - Signature: `pub fn snow_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::ground_edge`](terrain_view_blocks.rs) — The grass block whose corners of `mask` touch earth, or `None` when none does. Grass on the same level as neighbouring earth (and without snow) draws it instead of its plain block; see `edge_block`.
  - Signature: `pub fn ground_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::ground_edge_layer`](terrain_view_blocks.rs) — The earth patch of the corners of `mask`, or `None` when none touches earth. A road without snow draws it right over its block when a corner touches earth on the same level, so the road's grass edge melts into the earth without new variants per combination.
  - Signature: `pub fn ground_edge_layer(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::sand_edge`](terrain_view_blocks.rs) — The grass block whose corners in `mask` touch sand, or `None` when no corner does.
  - Signature: `pub fn sand_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::ground_sand_edge`](terrain_view_blocks.rs) — The ground block whose corners in `mask` touch sand, or `None` when no corner does.
  - Signature: `pub fn ground_sand_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::edge_block`](terrain_view_blocks.rs) — The block that blends `host` (grass or earth) with the soft material around it on the same level: grass picks the material that touches the most corners (earth in a tie) and earth only blends with sand. `None` when none touches. It also returns the strip's material and how many corners it touches, with which the block's tint is mixed between the host's and the strip's.
  - Signature: `pub fn edge_block( &self, host: TerrainMaterial, coord: WorldCoord, touches: impl Fn(WorldCoord, TerrainMaterial) -> bool, ) -> Option<EdgeBlock> {`
- [`TerrainFrames::wide_taper`](terrain_view_blocks.rs) — The wide road block whose `narrow` sides taper to a one-column road, or `None` where the atlas has none.
  - Signature: `pub fn wide_taper(&self, wide: u8, narrow: u8, snowy: bool) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::wide_path`](terrain_view_blocks.rs) — The block of a two-column road for `mask`, or the plain path where the atlas has none.
  - Signature: `pub fn wide_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::snow_wide_path`](terrain_view_blocks.rs) — The two-column road of `mask` laid in snow, or the plain snow path where the atlas has none.
  - Signature: `pub fn snow_wide_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`

#### Types

- [`Surroundings`](terrain_view_blocks.rs) — How the world answers for the tiles around a column: their streaming height, the water, if any, lying over them, and the surface of each one, which the road surface block reads to choose its connection mask.
  - Declaration: `pub struct Surroundings<H, W, S> where H: Fn(WorldCoord) -> Option<i32>, W: Fn(i32, i32) -> Option<WaterCell>, S: Fn(WorldCoord) -> Option<TerrainMaterial> { pub height_at: H, pub water_at: W, pub surface_at: S, }`

#### Constants

- [`TERRAIN_LAYER`](terrain_view_blocks.rs) — Terrain draws below everything that stands on it.
  - Declaration: `pub const TERRAIN_LAYER: i32 = 0;`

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

- [`reach`](terrain_view_blocks.rs) — How far the artwork of any of these materials reaches above and below the ground it stands.
  - Signature: `fn reach(&self, tile_width: f64) -> (f64, f64) {`

- [`exposed_floor`](terrain_view_blocks.rs) — The lowest block of a column that still has to be drawn: as far down as the lowest of the columns.
  - Signature: `fn exposed_floor(elevation: i32, in_front: impl IntoIterator<Item = Option<i32>>) -> i32 {`

#### Internal constants

- [`MAX_EXPOSED_BLOCKS`](terrain_view_blocks.rs) — How far below its surface a column is ever stacked: that of a column next to a deep sea pit.
  - Declaration: `const MAX_EXPOSED_BLOCKS: i32 = 10;`
