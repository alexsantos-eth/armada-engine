# Minimap

The terrain around the player as a grid of cells the HUD paints. It knows nothing of colours or the screen: only what is in each column.

`MapGrid::sample(centre, radius, column)` reads the columns within `radius` of the centre through `column` (in the game, `ChunkManager::column_at`, which answers `None` in an undiscovered chunk). Each cell is `MapCell::Outside` (beyond the round edge), `Unseen` (undiscovered chunk) or `Land` (surface material and elevation). Rows go from top to bottom: right is the world's `+x` and down is `-y`, so turning the map an eighth of a turn gives the game's isometric view.

`MapCell::Land` also carries `snowy` (the column is in a snowy biome, where its grass is snow). `marks_around` picks the buildings (markets, smithies, the ship and the towers the player built, by `MarkKind`) within `radius` of the centre as `MapMark` with their offset in columns. `MarkKind::of_structure` says which structures have a mark: each tower and totem its own (darts, catapult, flame, resin and amber).

## Public API

### `grid.rs`

- [`MapCell`](grid.rs) — A cell: off the map, undiscovered, or the surface of a column.
- [`MapGrid::sample`](grid.rs) — Reads the columns around `centre` through `column`, which answers `None`.
  - Signature: `pub fn sample( centre: (i32, i32), radius: i32, column: impl Fn(i32, i32) -> Option<TerrainColumn>, snowy: impl Fn(i32, i32) -> bool, ) -> Self {`
- [`MapGrid::radius`, `MapGrid::side`, `MapGrid::cells`](grid.rs) — The radius, the side (`2 * radius + 1`) and the cells by rows.

#### Functions and methods

- [`MapGrid::radius`](grid.rs) — Columns from the centre to the edge.
  - Signature: `pub fn radius(&self) -> i32 {`
- [`MapGrid::side`](grid.rs) — Cells along one side.
  - Signature: `pub fn side(&self) -> usize {`
- [`MapGrid::cells`](grid.rs) — The cells, row by row from the top.
  - Signature: `pub fn cells(&self) -> &[MapCell] {`

### `marks.rs`

- [`MarkKind`](marks.rs) — What a mark stands for: market, smithy, ship or one of the five towers.
- [`MapMark`](marks.rs) — A building on the minimap, as columns from the map's centre.
- [`marks_around`](marks.rs) — The buildings (their column and kind) that lie within `radius` columns of `centre`.
  - Signature: `pub fn marks_around( centre: (i32, i32), radius: i32, buildings: impl IntoIterator<Item = ((i32, i32), MarkKind)>, ) -> Vec<MapMark> {`
