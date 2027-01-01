# Biomes

This domain models the world's nature biomes: which trees grow in each region, in what proportion, with which ground palette and how strongly the wind sways them. Biomes do not show in buildings or structures: only nature. It holds the content catalog (`data/biomes.json`), its cross-validation against the entity catalog, the field that decides which biome covers each column and the single-species groves each biome grows.

The biome is a pure function of the seed and the coordinates: it is not saved to disk, it is computed again on load. The `iso` crate knows nothing of textures or sprites: the client decides how each palette is painted.

It does not change the shape of the terrain: water, sand and elevation rule over where something can grow; the biome decides what grows and what colour the earth is drawn in.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `catalog.rs`

#### Functions and methods

- [`parse_biomes`](catalog.rs) — Parses and validates the biome content against the entity catalog it references. A species the entity catalog does not have is a load error, not a tree that never sprouts.
  - Signature: `pub fn parse_biomes(json: &str, entities: &EntityCatalog) -> Result<BiomeCatalog, BiomeError> {`

#### Constants

- [`BIOMES_SCHEMA_VERSION`](catalog.rs) — The schema version of the biomes content this validator accepts.
  - Declaration: `pub const BIOMES_SCHEMA_VERSION: u32 = 1;`

#### Types

- [`BiomeCatalog`](catalog.rs) — The versioned biomes catalogue, `schema_version` is [`BIOMES_SCHEMA_VERSION`].
  - Declaration: `pub struct BiomeCatalog { pub schema_version: u32, pub biomes: Vec<Biome>, }`

- [`Biome`](catalog.rs) — A biome: its `share` (relative weight of world coverage), its `tree_coverage` (share of the world's columns where trees sprout, groves included), the eligible species with their weight, its `wind_strength` (multiplier of how far the wind sways the sprites with `sway` on its ground; `0` is still air, `1` the authored amplitude; optional, `1` by default), its ground palettes (`grassTints` for grass and road, `groundTints` for bare earth; `0xRRGGBB` multipliers, from dark to light) and `snowy` (optional, `false` by default: its grass is drawn as snow and its water freezes). A biome without trees is legal.
  - Declaration: `pub struct Biome { pub id: String, pub share: f64, pub tree_coverage: f64, pub trees: Vec<BiomeTree>, pub wind_strength: f64, pub grass_tints: Vec<u32>, pub ground_tints: Vec<u32>, pub snowy: bool, }`

- [`BiomeTree`](catalog.rs) — One tree species a biome can grow, with the relative weight it takes inside its groves.
  - Declaration: `pub struct BiomeTree { pub blueprint: String, pub weight: f64, }`

- [`BiomeError`](catalog.rs) — Everything the biome content can declare wrong: unsupported schema, unreadable JSON, empty catalog, empty or repeated ids, `share` or `tree_coverage` not finite or out of range, weights not positive, a `blueprint` the entity catalog does not have, colours that are not six hex digits, `windStrength` not finite or negative.
  - Declaration: `pub enum BiomeError { ... }`

### `field.rs`

The noise (`NoiseField`), the groves (`VariantPicker`) and the calibration (`quantile`, `sorted_samples`) belong to the engine, `iso_engine_core::terrain`.

#### Functions and methods

- [`new`](field.rs) — Builds the biome field for `biomes`, calibrating the cuts between zones so that the `share`s hold on average over the measuring grid.
  - Signature: `pub fn new(seed: u64, biomes: &[Biome]) -> Self {`

- [`at`](field.rs) — The index into the catalogue of the biome covering column `(x, y)`.
  - Signature: `pub fn at(&self, x: i32, y: i32) -> usize {`

- [`new`](field.rs) — Builds the regions and the groves for `catalog` in the world of `seed`. The groves are one `VariantPicker` per biome with its `tree_coverage` shared out among species by weight: the resulting patches hold a single species.
  - Signature: `pub fn new(seed: u64, catalog: &BiomeCatalog) -> Self {`

- [`biome`](field.rs) — The biome covering column `(x, y)`.
  - Signature: `pub fn biome(&self, x: i32, y: i32) -> &Biome {`

- [`biomes`](field.rs) — The biomes of the catalogue, in catalogue order; tint slot sets are indexed the same.
  - Signature: `pub fn biomes(&self) -> &[Biome] {`

- [`biome_index`](field.rs) — The index into the catalogue of the biome covering column `(x, y)`.
  - Signature: `pub fn biome_index(&self, x: i32, y: i32) -> usize {`

- [`formation`](field.rs) — The species index the column's biome grows there, or `None` for open ground.
  - Signature: `pub fn formation(&self, x: i32, y: i32) -> Option<usize> {`

- [`species_of`](field.rs) — Every `(biome index, species index)` pair naming `blueprint` as an eligible species.
  - Signature: `pub fn species_of(&self, blueprint: &str) -> Vec<(usize, usize)> {`
- [`WorldBiomes::frozen`](field.rs) — Whether column `(x, y)` lies in a frozen lake: a snowy biome, inside one of its lakes.
  - Signature: `pub fn frozen(&self, x: i32, y: i32) -> bool {`

#### Constants

- [`BIOME_FIELD_SCALE`](field.rs) — Width of a biome region in world columns; blobs span several chunks, so a region is visible from inside it.
  - Declaration: `pub const BIOME_FIELD_SCALE: f64 = 200.0;`
- [`LAKE_SCALE`](field.rs) — Width of a frozen lake in world columns: small lakes, a few per snowy region.
  - Declaration: `pub const LAKE_SCALE: f64 = 10.0;`
- [`LAKE_SHARE`](field.rs) — Share of a snowy biome's columns the frozen lakes cover.
  - Declaration: `pub const LAKE_SHARE: f64 = 0.16;`

#### Types

- [`WorldBiomes`](field.rs) — The biomes of a world: where each one falls (calibrated field) and what sprouts in its groves (one `VariantPicker` per biome). It is cheap to clone and is rebuilt from the seed, so a reopened save paints the same regions.
  - Declaration: `pub struct WorldBiomes { ... }`

- [`BiomeField`](field.rs) — Which biome covers a column: a broad field cut into as many stretches as biomes the catalog declares, calibrated by quantiles so that the `share`s hold on average.
  - Declaration: `pub struct BiomeField { ... }`
