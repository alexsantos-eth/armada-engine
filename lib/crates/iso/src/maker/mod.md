# Maker

This domain holds the **rules of the world editor**: the brush the editor has in hand, what a stroke changes, which column is under the pointer and how the last thing is undone. The brush, its strokes, the dressing, the picking and the undo are the engine's ([`iso_engine_core::maker`](../../../../../engine/crates/iso-engine-core/src/maker/mod.md)), re-exported here; this domain says what world they edit (`EditedWorld`), with which materials and limits, and how the catalog is searched. It paints nothing and reads no keyboard: the client (`src/maker/`) translates pointer, keys and panel clicks into these rules, so every decision of the editor is tested without a window or a GPU.

The editor works on **a single chunk**, the one the `/maker` route loads (`MAKER_CHUNK` in `src/game/config.rs`): the client lays it out flat with `terrain::flat_chunk` and injects it with `ChunkManager::load_columns`, without going through generation or streaming.

Three kinds of change, deliberately apart:

- **Terrain**: the stroke writes through `ChunkManager::edit_column`. The column's contract rules — water only below the shore —, so lowering a column to level −1 turns it into water and raising it back to 0 leaves it as sand.
- **Dressing** (`Dressing`): grass tints and variants do not live in the column but in a map of exceptions per tile —the engine's `CellMap`, grouped by chunk, which is what saving an edited chunk will walk— and it answers **before** the noise. A played world carries that map empty and the noise decides everything, as always; `TerrainLook` only asks the map when it is not empty.
- **Entities**: the stroke validates with `entities::placement_by_hand` (surfaces, a single level under the footprint and occupancy; without the spacing rule between equals, which belongs to generated placement) and places it with `ChunkManager::put_entity`.

**Turning** an entity is not a rotation of the sprite: the content brings pairs per axis (`mead_hall_x` / `mead_hall_y`, `boathouse_x` / `boathouse_y`), so turning is moving to the catalog sibling (`turned_id`). A blueprint without an axis in its name does not turn.

The names of tools and materials on screen **do not live here**: the overlay's language belongs to the client (`src/maker/menu.rs`), and this domain only exposes the tools and their order.

The history keeps each chunk a stroke goes through (columns, entities and dressing) as it was before; a whole drag is one step, even over several chunks, and a press that changes nothing is none. Undoing writes them back. The client tells the baked shadows (`ShadowScene::forget`) when a stroke changed the terrain or the entities.

## Public API

### `mod.rs`

- [`Dressing`, `EditableWorld`, `MakerChoices`, `MakerCommand`, `MakerPointer`, `MakerStroke`, `MakerTool`, `Painted`, `apply_brush`, `display_name`, `pick_column`, `turned_id`](mod.rs) — The engine's, as they are.

### `brush.rs`

- [`MakerBrush`, `MakerEditor`, `MakerStep`](brush.rs) — The engine's, for the materials and the entities of this game: what is in hand, who edits, and how some chunks were before a change.
- [`MAKER_CONFIG`](brush.rs) — The limits of a stroke (levels −3 to 8, 40 steps to undo) and the materials of the shore: water below it and sand where it rises.
- [`MAKER_BRUSH`](brush.rs) — The brush an editor starts with: it raises, and its surface is grass.
- [`MAKER_SURFACES`](brush.rs) — The surfaces a stroke can paint, in the order the panel lists them.

### `world.rs`

- [`EditedWorld`](world.rs) — The `ChunkManager` and the `Dressing`, borrowed for as long as an edit lasts, as the `EditableWorld` the engine's rules ask for. Erasing any tile of an entity finds it in its chunk or in the ones around, since a wide one can stand over the edge.
  - Declaration: `pub struct EditedWorld<'a> { pub manager: &'a mut ChunkManager, pub dressing: &'a mut Dressing }`

### `browse.rs`

The catalog search for the editor's entity picker: some 150 entries are found by name or category, and axis pairs (`mead_hall_x` / `mead_hall_y`) come up only once.

- [`ENTITY_CATEGORIES`](browse.rs) — The picker's six categories (Houses, Trees, Beach, Field, Barrens, Animated), each with the art folders it groups (the defences of `defence/` go in Houses).
- [`category_of`](browse.rs) — The category a blueprint belongs to, from the folder of its sprite; the last takes the rest.
  - Signature: `pub fn category_of(blueprint: &EntityBlueprint) -> usize {`
- [`listed_index`](browse.rs) — The entry of the browser list that stands for `index`: the blueprint itself, or the first axis of its pair.
  - Signature: `pub fn listed_index(catalog: &EntityCatalog, index: usize) -> usize {`
- [`browse_entities`](browse.rs) — The blueprints the picker lists for a search and a category: each word (separated by spaces or `_`) must be in the id or in the category's label, whatever the case.
  - Signature: `pub fn browse_entities( catalog: &EntityCatalog, query: &str, category: Option<usize>, ) -> Vec<usize> {`

#### Functions and methods

- [`EntityCategory::label`](browse.rs) — What the chip says, in the current language.
  - Signature: `pub fn label(&self) -> String {`

## Implementation details

### `browse.rs`

- `entries` — The catalog as the list the engine's `browse` searches, where the label of each blueprint is its category.
