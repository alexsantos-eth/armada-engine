# Windows

Las ventanas y puertas encendidas de los edificios, que dan luz solo de noche.

- **El catálogo** (`catalog.rs`): `content/json/entity-windows.json` (de `artifacts/vox/clay/vox_windows_pack.py`, que lee los `parts.json`) trae, por sprite de edificio, el centro de la cara exterior de cada abertura: las ventanas `lit` (las `dark` no brillan; quedan fuera las que el alero tapa, `WALL_TOP`) y las puertas. Cada una lleva el muro en que está (`x` o `y`) y el tamaño del cristal o la hoja. Los vóxeles son los del pipeline (128 por casilla, 85 por bloque) y `parse_windows` rechaza otra unidad. La posición pasa del modelo a la rejilla con `model_to_grid` y `footprint_offset`, igual que las piezas de `debris`; el sentido hacia fuera del muro también (+x del modelo es −y de la rejilla, +y es −x).

La vista (`src/effects/windows.rs`) dibuja la luz de cada abertura en el pase emisivo, sin tocar la simulación.

## Catálogo de API pública

### `catalog.rs`

#### Funciones y métodos

- [`parse_windows`](catalog.rs) — Lee `content/json/entity-windows.json`.
  - Firma: `pub fn parse_windows(json: &str) -> Result<WindowCatalog, WindowsError> {`
- [`WindowCatalog::of_sprite`](catalog.rs) — Las aberturas encendidas del edificio que se dibuja con `sprite`.
  - Firma: `pub fn of_sprite(&self, sprite: &str) -> &[Opening] {`
- [`WindowCatalog::len`](catalog.rs) — Cuántos edificios tienen aberturas iluminadas.
  - Firma: `pub fn len(&self) -> usize {`
- [`WindowCatalog::is_empty`](catalog.rs) — Si ningún edificio tiene aberturas iluminadas.
  - Firma: `pub fn is_empty(&self) -> bool {`

#### Tipos

- [`Opening`](catalog.rs) — Una ventana o puerta encendida: el centro de su hoja en la cara exterior del muro (`at` en columnas desde el ancla, `height` en bloques), su tamaño (`width` en columnas, `tall` en bloques), hacia dónde sale la luz (`out`) y si es puerta.
  - Declaración: `pub struct Opening { pub at: GridPoint, pub height: f64, pub width: f64, pub tall: f64, pub out: GridPoint, pub door: bool }`
