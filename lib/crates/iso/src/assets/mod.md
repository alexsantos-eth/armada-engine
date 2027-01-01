# Assets

This domain describes the data an atlas is made of: versioned manifests, frames, pose sheets and their measured geometry. It is the source of truth to identify sprites and their bounds without tying to an image format or a graphics library.

Modules must keep data serialisable, valid and stable between versions. The paths or identifiers here are content contracts; incompatible changes need an explicit migration of the manifest.

It loads no files, manages no caches and draws no textures. Those responsibilities belong to the presentation client.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `ink.rs`

#### Functions and methods

- [`elevation_step`](ink.rs) — How far one elevation step rises on screen, for artwork drawn to this template.
  - Signature: `pub fn elevation_step(tile_width: f64) -> f64 {`

- [`rounded`](ink.rs) — The box rounded to six decimals of a tile width, for writing into the manifest.
  - Signature: `pub fn rounded(self) -> Self {`

- [`scaled`](ink.rs) — The same drawing scaled about the ground it stands on, so that it stays on its spot.
  - Signature: `pub fn scaled(self, by: f64) -> Self {`

- [`reflection_asset`](ink.rs) — The asset with what the water shows of `source`, the view of its underside: `/assets/tree/block_10.png` → `/assets/tree/block_10-reflection.png`.
  - Signature: `pub fn reflection_asset(source: &str) -> String {`
- [`sidecar_tiles`](ink.rs) — The footprint declared in an asset's `data.json`, `"3x1x5"`: tiles along x, tiles along y and blocks tall. A PNG has no room for it, so it lives in the sidecar next to the image.
  - Signature: `pub fn sidecar_tiles(json: &str) -> Option<&str> {`

- [`template_canvas`](ink.rs) — The template canvas `tiles` implies, as `(x, y, width, height)` in the template's units: the one `artifacts/vox/clay/vox_render.py` uses for an asset of that footprint, so its pixels map back to the template through it.
  - Signature: `pub fn template_canvas(tiles: Option<&str>) -> (f64, f64, f64, f64) {`

- [`measure_ink`](ink.rs) — The artwork's bounding box, from the opaque pixels of an asset drawn on its template canvas.
  - Signature: `pub fn measure_ink(canvas: (u32, u32), bounds: (u32, u32, u32, u32), tiles: Option<&str>) -> Option<InkBox> {`

#### Constants

- [`TEMPLATE_TILE_WIDTH`](ink.rs) — Width of one tile in the template's own units.
  - Declaration: `pub const TEMPLATE_TILE_WIDTH: f64 = 1024.0;`

- [`TEMPLATE_ANCHOR`](ink.rs) — Screen position of the anchor cell's ground centre in the template's own units.
  - Declaration: `pub const TEMPLATE_ANCHOR: (f64, f64) = (512.0, 256.0);`

- [`TEMPLATE_BLOCK_HEIGHT`](ink.rs) — Height of one block's body in the template's own units: how far one elevation step rises.
  - Declaration: `pub const TEMPLATE_BLOCK_HEIGHT: f64 = 341.0;`

### `layout.rs`

#### Functions and methods

- [`ink_layout`](layout.rs) — Places an asset's artwork so that it lands where it was drawn, relative to `ground`: the projected centre.
  - Signature: `pub fn ink_layout(ground: ScreenPoint, ink: InkBox, tile_width: f64) -> SpriteLayout {`

- [`corners`](layout.rs) — The corners of the band on screen, in drawing order.
  - Signature: `pub fn corners(&self) -> &[(f64, f64)] {`

- [`uvs`](layout.rs) — Where each corner reads the whole artwork, as `(along, down)` fractions of the layout's width and height.
  - Signature: `pub fn uvs(&self) -> &[(f64, f64)] {`

- [`footprint_band`](layout.rs) — The band of a multi-cell sprite that stands on the `index`-th cell of its footprint.
  - Signature: `pub fn footprint_band( layout: SpriteLayout, centre: ScreenPoint, step: (f64, f64), index: i32, cells: i32, bleed: f64, ) -> Option<SpriteBand> {`

- [`band_rows`](layout.rs) — The part of a band between two horizontal lines (`top`, `bottom`, open when missing), with `bleed` to spare: this is how a screen column holding several tiles of the footprint is cut.
  - Signature: `pub fn band_rows( band: SpriteBand, top: Option<f64>, bottom: Option<f64>, bleed: f64, ) -> Option<SpriteBand> {`

- [`sway_band`](layout.rs) — The piece of `layout` above (`top: true`), or below, the horizontal line at `cut` (fraction of the height from the top edge, limited to `(0, 1)`; `None` when the cut separates nothing). The far edge of the upper piece ends up `shear` pixels to the right of where it would be; the edge on the cut does not move, so the crown leans around the cut and the trunk stays still.
  - Signature: `pub fn sway_band( layout: SpriteLayout, cut: f64, shear: f64, top: bool, ) -> Option<SpriteBand> {`
- [`wavy_bands`](layout.rs) — The quad `corners` cut along a wavy line into thin vertical strips, the pieces above or below it.
  - Signature: `pub fn wavy_bands( corners: [(f64, f64); 4], cut: f64, wave: (f64, f64, f64), strips: usize, top: bool, ) -> Vec<SpriteBand> {`
- [`sway_cut`](layout.rs) — The part of `band`, a piece of `layout`, above (`top`) or below the horizontal line at `cut`.
  - Signature: `pub fn sway_cut( band: SpriteBand, layout: SpriteLayout, cut: f64, shear: f64, top: bool, ) -> Option<SpriteBand> {`

### `lite.rs`

The half-size art a phone loads: `scripts/lite-atlas.py` packs it and `content/json/assets.lite.json`
says where each sprite landed. The rest (ink, anchors, poses) belongs to the manifest, which measures in tiles and not in pixels.

#### Functions and methods

- [`wants_lite_atlas`](lite.rs) — Whether the half-size artwork is the one to load: on a phone, or where the full atlas breaks the batch.
  - Signature: `pub fn wants_lite_atlas(phone: bool, full_height: u32, limit: u32) -> bool {`

- [`lighten_manifest`](lite.rs) — `manifest` with every frame moved to `lite`, or the id of the first entry `lite` does not hold.
  - Signature: `pub fn lighten_manifest(mut manifest: AssetManifest, lite: &LiteAtlas) -> Result<AssetManifest, String> {`

#### Types

- [`LiteAtlas`](lite.rs) — The half-size copy of the artwork a phone loads: where each sprite of the manifest landed in it.
- [`LiteSheet`](lite.rs) — A sheet of poses at half size: the same grid, in smaller cells.

### `manifest.rs`

#### Functions and methods

- [`primary_frame`](manifest.rs) — Returns the first available frame (single or first of multiple).
  - Signature: `pub fn primary_frame(&self) -> Option<SpriteFrame> {`

- [`sheet_frame`](manifest.rs) — The frame of the pose in `column` of `facing`'s row, for a sheet entry.
  - Signature: `pub fn sheet_frame(&self, facing: usize, column: usize) -> Option<SpriteFrame> {`

- [`texture_size`](manifest.rs) — The size of the texture this entry's frames are cut.
  - Signature: `pub fn texture_size(&self, atlas: SpriteFrame) -> SpriteFrame {`

- [`frame_count`](manifest.rs) — Number of animation frames.
  - Signature: `pub fn frame_count(&self) -> usize {`

- [`artwork_key`](manifest.rs) — An asset's identity without the file it is drawn in: its source path without extension. A repaint is a PNG next to the drawing it replaces, while `entities.json` and the rest of the engine go on naming the drawing, so both meet in a key that does not mention the file.
  - Signature: `pub fn artwork_key(source: &str) -> &str {`

- [`validate_manifest`](manifest.rs) — Validates a manifest: schema version, unique ids, frames inside the atlas.
  - Signature: `pub fn validate_manifest(manifest: &AssetManifest) -> Result<(), ManifestError> {`

- [`atlas_page_count`](manifest.rs) — How many pages an atlas `height` rows tall (the pages stacked end to end) is cut into.
  - Signature: `pub fn atlas_page_count(height: u32) -> u32 {`

- [`atlas_page_used_rows`](manifest.rs) — How many colour rows of page `page` an atlas `height` rows tall actually uses.
  - Signature: `pub fn atlas_page_used_rows(height: u32, page: u32) -> u32 {`

- [`atlas_grid`](manifest.rs) — The `(columns, rows)` of pages a texture of `limit` px a side can hold side by side, if `count` fit in one.
  - Signature: `pub fn atlas_grid(count: u32, limit: u32) -> Option<(u32, u32)> {`

- [`atlas_page_origin`](manifest.rs) — Where page `page` sits, in pixels, in a texture that lays its pages out `columns` to a row.
  - Signature: `pub fn atlas_page_origin(page: u32, columns: u32) -> (u32, u32) {`

- [`atlas_page_path`](manifest.rs) — The file page `page` of the atlas at `atlas` lives in: the atlas itself, then `-1`, `-2`... beside it.
  - Signature: `pub fn atlas_page_path(atlas: &str, page: u32) -> String {`

#### Constants

- [`MANIFEST_SCHEMA_VERSION`](manifest.rs) — Manifest schema version this crate understands.
  - Declaration: `pub const MANIFEST_SCHEMA_VERSION: u32 = 2;`
- [`ATLAS_PAGE_WIDTH`](manifest.rs) — Width of every atlas page, in pixels.
  - Declaration: `pub const ATLAS_PAGE_WIDTH: u32 = 4096;`
- [`ATLAS_PAGE_HEIGHT`](manifest.rs) — Height of every atlas page: the colour rows and, under them, their normals at half size.
  - Declaration: `pub const ATLAS_PAGE_HEIGHT: u32 = ATLAS_PAGE_ROWS + ATLAS_PAGE_ROWS / 2;`
- [`ATLAS_PAGE_ROWS`](manifest.rs) — Rows of colour a full atlas page holds; its normal maps take the half-size rows under them.
  - Declaration: `pub const ATLAS_PAGE_ROWS: u32 = 2730;`

### `sheet.rs`

#### Functions and methods

- [`rows`](sheet.rs) — Rows of the sheet: one per facing.
  - Signature: `pub fn rows(&self) -> usize {`

- [`cell_id`](sheet.rs) — The id of the group holding the pose in `column` of `facing`'s row, as the artwork names it: `east-0`.
  - Signature: `pub fn cell_id(&self, facing: usize, column: usize) -> Option<String> {`

- [`ink`](sheet.rs) — Where the artwork of every cell belongs over the ground the player stands on, in tile widths.
  - Signature: `pub fn ink(&self) -> InkBox {`

- [`parse_sheet`](sheet.rs) — Reads the grid out of a sheet's JSON sidecar, or `None` if there is none or it is not one.
  - Signature: `pub fn parse_sheet(json: &str) -> Option<SheetGrid> {`

#### Constants

- [`TEMPLATE_CANVAS_TOP`](sheet.rs) — Top of the character template's canvas in the template's own units.
  - Declaration: `pub const TEMPLATE_CANVAS_TOP: f64 = -TEMPLATE_BLOCK_HEIGHT;`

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

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `ink.rs`

#### Internal functions

- [`ink_box`](ink.rs) — A measured box, in the template's own units, as the manifest records it: relative to the centre of the ground of the anchor tile and shifted back along the footprint.
  - Signature: `fn ink_box(left: f64, top: f64, width: f64, height: f64, footprint: (i32, bool)) -> InkBox {`


- [`tile_counts`](ink.rs) — The three counts of a footprint string, each at least one: tiles along the drawing's x axis, tiles along its y axis, and blocks tall.
  - Signature: `fn tile_counts(tiles: Option<&str>) -> (i32, i32, i32) {`

#### Internal constants

- [`ROW`](ink.rs) — How far one cell along either axis moves *down* the screen, in tile widths: a quarter.
  - Declaration: `const ROW: f64 = 0.25;`

- [`HALF_TILE`](ink.rs) — How far one cell along either axis moves *across* the screen, in tile widths.
  - Declaration: `const HALF_TILE: f64 = 0.5;`

### `layout.rs`

#### Internal functions

- [`clip`](layout.rs) — Sutherland–Hodgman: the part of a convex polygon where `inside` is not negative.
  - Signature: `fn clip(band: SpriteBand, inside: impl Fn((f64, f64)) -> f64) -> Option<SpriteBand> {`

- [`push`](layout.rs) — Adds the received value to the collection or sequence.
  - Signature: `fn push(&mut self, corner: (f64, f64), uv: (f64, f64)) {`

### `manifest.rs`

#### Internal functions

- [`fmt`](manifest.rs) — Formats the manifest error for `std::fmt::Display`.
  - Signature: `fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {`
