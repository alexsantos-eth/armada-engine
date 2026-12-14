# Windows

Las ventanas encendidas de los edificios, que brillan solo de noche.

- **El catálogo** (`catalog.rs`): `content/json/entity-windows.json` (de `artifacts/vox/clay/vox_windows_pack.py`, que lee los `parts.json`) trae, por sprite de edificio, el centro del cristal de cada ventana `lit` (las `dark` no brillan) y su ancho. Quedan fuera las que el alero del tejado tapa (`WALL_TOP`). Los vóxeles son los del pipeline (128 por casilla, 85 por bloque) y `parse_windows` rechaza otra unidad. La posición pasa del modelo a la rejilla con `model_to_grid` y `footprint_offset`, igual que las piezas de `debris`.

La vista (`src/effects/windows.rs`) dibuja el halo y el núcleo de cada ventana en el pase emisivo, sin tocar la simulación.

## Catálogo de API pública

### `catalog.rs`

#### Funciones y métodos

- [`parse_windows`](catalog.rs) — Lee `content/json/entity-windows.json`.
  - Firma: `pub fn parse_windows(json: &str) -> Result<WindowCatalog, WindowsError> {`
- [`WindowCatalog::of_sprite`](catalog.rs) — Las ventanas encendidas del edificio que se dibuja con `sprite`.
  - Firma: `pub fn of_sprite(&self, sprite: &str) -> &[Window] {`

#### Tipos

- [`Window`](catalog.rs) — Una ventana encendida: el centro de su cristal (`at` en columnas desde el ancla, `height` en bloques) y su ancho.
  - Declaración: `pub struct Window { pub at: GridPoint, pub height: f64, pub width: f64 }`
