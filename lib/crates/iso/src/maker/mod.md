# Maker

This domain holds the **rules of the world editor**: the brush the editor has in hand, what a stroke changes, which column is under the pointer and how the last thing is undone. It paints nothing and reads no keyboard: the client (`src/maker/`) translates pointer, keys and panel clicks into these rules, so every decision of the editor is tested without a window or a GPU.

The editor works on **a single chunk**, the one the `/maker` route loads (`MAKER_CHUNK` in `src/game/config.rs`): the client lays it out flat with `terrain::flat_chunk` and injects it with `ChunkManager::load_columns`, without going through generation or streaming.

Three kinds of change, deliberately apart:

- **Terrain**: the stroke writes through `ChunkManager::edit_column`. The column's contract rules — water only below the shore —, so lowering a column to level −1 turns it into water and raising it back to 0 leaves it as sand.
- **Dressing** (`Dressing`): grass tints and variants do not live in the column but in a map of exceptions per tile —the domain's own `CellMap`, grouped by chunk, which is what saving an edited chunk will walk— and it answers **before** the noise. A played world carries that map empty and the noise decides everything, as always; `TerrainLook` only asks the map when it is not empty.
- **Entities**: the stroke validates with `entities::placement_by_hand` (surfaces, a single level under the footprint and occupancy; without the spacing rule between equals, which belongs to generated placement) and places it with `ChunkManager::put_entity`.

**Turning** an entity is not a rotation of the sprite: the content brings pairs per axis (`mead_hall_x` / `mead_hall_y`, `boathouse_x` / `boathouse_y`), so turning is moving to the catalog sibling (`turned_blueprint`). A blueprint without an axis in its name does not turn.

The names of tools and materials on screen **do not live here**: the overlay's language belongs to the client (`src/maker/panel.rs`), and this domain only exposes the tools and their order.

The history keeps a copy of the chunk (columns, entities and dressing) before each stroke; undoing writes it back. The client tells the baked shadows (`ShadowScene::forget`) when a stroke changed the terrain or the entities.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `brush.rs`

#### Types and constants

- [`MakerTool`](brush.rs) — What one stroke of the brush does to the cell under it.
  - Declaration: `pub enum MakerTool { Raise, Lower, Surface, Tint, Top, Place, Erase }`
- [`MAKER_TOOLS`](brush.rs) — The tools the panel offers, in the order it lists them.
  - Signature: `pub const MAKER_TOOLS: [MakerTool; 7]`
- [`MAKER_SURFACES`](brush.rs) — The surfaces a stroke can paint, in the order the panel lists them.
  - Signature: `pub const MAKER_SURFACES: [TerrainMaterial; 6]`
- [`MakerBrush`](brush.rs) — The tool in hand and its choices: material, tint zone, grass variant and blueprint index.
  - Declaration: `pub struct MakerBrush { pub tool: MakerTool, pub surface: TerrainMaterial, pub tint: usize, pub top: Option<usize>, pub blueprint: usize }`

#### Functions and methods

- [`turn`](brush.rs) — Turns the blueprint in hand a quarter turn, which in this content is its sibling along the other axis.
  - Signature: `pub fn turn(&mut self, catalog: &EntityCatalog) -> bool {`
- [`turned_blueprint`](brush.rs) — The name of the blueprint `id` turned a quarter turn: the same name with its axis segment swapped.
  - Signature: `pub fn turned_blueprint(id: &str) -> Option<String> {`

### `dressing.rs`

#### Types

- [`Dressing`](dressing.rs) — The dressing exceptions per tile: colour zone and grass variant chosen by hand.
  - Declaration: `pub struct Dressing { cells: CellMap<CellDressing> }`

#### Functions and methods

- [`is_empty`](dressing.rs) — Whether nothing has been overridden, so every cell keeps the dressing of the noise.
  - Signature: `pub fn is_empty(&self) -> bool {`
- [`tint`](dressing.rs) — The colour zone chosen for `cell`, or `None` when the noise still decides it.
  - Signature: `pub fn tint(&self, cell: WorldCoord) -> Option<usize> {`
- [`set_tint`](dressing.rs) — Chooses the colour zone of `cell`; `None` gives the cell back to the noise.
  - Signature: `pub fn set_tint(&mut self, cell: WorldCoord, zone: Option<usize>) {`
- [`top`](dressing.rs) — What `cell` grows: `None` when the noise decides it, `Some(None)` for a plain block.
  - Signature: `pub fn top(&self, cell: WorldCoord) -> Option<Option<usize>> {`
- [`set_top`](dressing.rs) — Chooses what `cell` grows; `None` gives the cell back to the noise.
  - Signature: `pub fn set_top(&mut self, cell: WorldCoord, top: Option<Option<usize>>) {`
- [`clear`](dressing.rs) — Drops every override of `cell`, and says whether it had any.
  - Signature: `pub fn clear(&mut self, cell: WorldCoord) -> bool {`

### `edit.rs`

#### Types and constants

- [`MAKER_MIN_ELEVATION`](edit.rs) — Lowest level a stroke may sink a column to.
  - Signature: `pub const MAKER_MIN_ELEVATION: i32 = -3;`
- [`MAKER_MAX_ELEVATION`](edit.rs) — Highest level a stroke may lift a column to.
  - Signature: `pub const MAKER_MAX_ELEVATION: i32 = 8;`
- [`MakerStroke`](edit.rs) — What a stroke changed: `Nothing`, `Terrain`, `Dressing` or `Entities`.
  - Declaration: `pub enum MakerStroke { Nothing, Terrain, Dressing, Entities }`

#### Functions and methods

- [`apply_brush`](edit.rs) — Applies `brush` to the cell `at`, and says what it changed.
  - Signature: `pub fn apply_brush( manager: &mut ChunkManager, dressing: &mut Dressing, brush: &MakerBrush, at: WorldCoord, ) -> MakerStroke {`

### `history.rs`

#### Types

- [`ChunkSnapshot`](history.rs) — Everything one chunk of an edited world holds.
  - Declaration: `pub struct ChunkSnapshot { columns: Vec<TerrainColumn>, entities: Vec<Entity>, dressing: Dressing }`
- [`History`](history.rs) — The steps taken so far, newest last, up to a limit.
  - Declaration: `pub struct History { steps: Vec<ChunkSnapshot>, limit: usize }`

#### Functions and methods

- [`snapshot`](history.rs) — Reads the state of `coord`, or `None` when the world never loaded it.
  - Signature: `pub fn snapshot( manager: &ChunkManager, dressing: &Dressing, coord: ChunkCoord, ) -> Option<ChunkSnapshot> {`
- [`restore`](history.rs) — Writes `step` back over `coord`, and says whether the world still held that chunk.
  - Signature: `pub fn restore( manager: &mut ChunkManager, dressing: &mut Dressing, coord: ChunkCoord, step: ChunkSnapshot, ) -> bool {`
- [`new`](history.rs) — A history that keeps at most `limit` steps.
  - Signature: `pub fn new(limit: usize) -> Self {`
- [`record`](history.rs) — Keeps `step`, forgetting the oldest one once the limit is reached.
  - Signature: `pub fn record(&mut self, step: ChunkSnapshot) {`
- [`undo`](history.rs) — Takes the newest step back off, or `None` when there is nothing to undo.
  - Signature: `pub fn undo(&mut self) -> Option<ChunkSnapshot> {`
- [`len`](history.rs) — How many steps can still be taken back.
  - Signature: `pub fn len(&self) -> usize {`
- [`is_empty`](history.rs) — Whether there is nothing left to undo.
  - Signature: `pub fn is_empty(&self) -> bool {`
- [`ChunkSnapshot::coord`](history.rs) — The chunk this snapshot was taken of.
  - Signature: `pub fn coord(&self) -> ChunkCoord {`

### `picking.rs`

#### Functions and methods

- [`pick_column`](picking.rs) — The column under a screen point: it searches from the highest level to the lowest, because high tops cover the ground behind them.
  - Signature: `pub fn pick_column( point: ScreenPoint, projection: ProjectionConfig, levels: RangeInclusive<i32>, at: impl Fn(WorldCoord) -> Option<i32>, ) -> Option<WorldCoord> {`

### `browse.rs`

The catalog search for the editor's entity picker: some 150 entries are found by name or category, and axis pairs (`mead_hall_x` / `mead_hall_y`) come up only once.

- [`ENTITY_CATEGORIES`](browse.rs) — The picker's six categories (Houses, Trees, Beach, Field, Barrens, Animated), each with the art folders it groups (the defences of `defence/` go in Houses).
- [`category_of`](browse.rs) — The category a blueprint belongs to, from the folder of its sprite; the last takes the rest.
  - Signature: `pub fn category_of(blueprint: &EntityBlueprint) -> usize {`
- [`display_name`](browse.rs) — An id written to be read: `hut_moss` as `Hut moss`.
  - Signature: `pub fn display_name(id: &str) -> String {`
- [`listed_index`](browse.rs) — The entry of the browser list that stands for `index`: the blueprint itself, or the first axis of its pair.
  - Signature: `pub fn listed_index(catalog: &EntityCatalog, index: usize) -> usize {`
- [`browse_entities`](browse.rs) — The blueprints the picker lists for a search and a category: each word (separated by spaces or `_`) must be in the id or in the category's label, whatever the case.
  - Signature: `pub fn browse_entities( catalog: &EntityCatalog, query: &str, category: Option<usize>, ) -> Vec<usize> {`

#### Functions and methods

- [`EntityCategory::label`](browse.rs) — What the chip says, in the current language.
  - Signature: `pub fn label(&self) -> String {`

## Implementation details

### `dressing.rs`

#### Internal types

- [`CellDressing`](dressing.rs) — What a tile was dressed with by hand: its colour zone and what it grows; an empty entry is removed from the map.
  - Declaration: `struct CellDressing { tint: Option<usize>, top: Option<Option<usize>> }`

### `edit.rs`

#### Internal functions

- [`surface_at`](edit.rs) — The surface a column carries at `elevation`: water below the shore, the asked material at or above it.
  - Signature: `fn surface_at(elevation: i32, asked: TerrainMaterial) -> TerrainMaterial {`
