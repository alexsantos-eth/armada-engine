# Windows

The lit windows and doors of buildings, which give light only at night.

- **The catalog** (`catalog.rs`): `content/json/entity-windows.json` (from `artifacts/vox/clay/vox_windows_pack.py`, which reads the `parts.json` files) holds, per building sprite, the centre of the outer face of each opening: the `lit` windows (the `dark` ones do not glow; those covered by the eaves, `WALL_TOP`, are left out) and the doors. Each one carries the wall it is on (`x` or `y`) and the size of the glass or the leaf. The voxels are the pipeline's (128 per tile, 85 per block) and `parse_windows` rejects any other unit. The position goes from the model to the grid with `model_to_grid` and `footprint_offset`, like the pieces of `debris`; so does the outward direction of the wall (the model's +x is the grid's −y, +y is −x).

The view (`src/effects/windows.rs`) draws the light of each opening in the emissive pass, without touching the simulation.

## Public API

### `catalog.rs`

#### Functions and methods

- [`parse_windows`](catalog.rs) — Reads `content/json/entity-windows.json`.
  - Signature: `pub fn parse_windows(json: &str) -> Result<WindowCatalog, WindowsError> {`
- [`WindowCatalog::of_sprite`](catalog.rs) — The lit openings of the building drawn with `sprite` (`/assets/house/block_house_stone.png`).
  - Signature: `pub fn of_sprite(&self, sprite: &str) -> &[Opening] {`
- [`WindowCatalog::len`](catalog.rs) — How many buildings have lit openings.
  - Signature: `pub fn len(&self) -> usize {`
- [`WindowCatalog::is_empty`](catalog.rs) — Whether no building has lit openings.
  - Signature: `pub fn is_empty(&self) -> bool {`

#### Types

- [`Opening`](catalog.rs) — A lit window or door: the centre of its leaf on the outer face of the wall (`at` in columns from the anchor, `height` in blocks), its size (`width` in columns, `tall` in blocks), which way the light goes out (`out`) and whether it is a door.
  - Declaration: `pub struct Opening { pub at: GridPoint, pub height: f64, pub width: f64, pub tall: f64, pub out: GridPoint, pub door: bool }`
