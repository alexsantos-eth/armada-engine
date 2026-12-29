# Minimap

El terreno alrededor del jugador como una cuadrícula de celdas que el HUD pinta. No sabe de colores ni de pantalla: solo qué hay en cada columna.

`MapGrid::sample(centre, radius, column)` lee las columnas a `radius` del centro a través de `column` (en el juego, `ChunkManager::column_at`, que responde `None` en un chunk sin descubrir). Cada celda es `MapCell::Outside` (fuera del borde redondo), `Unseen` (chunk sin descubrir) o `Land` (material y elevación de la superficie). Las filas van de arriba abajo: a la derecha es `+x` del mundo y abajo es `-y`, de modo que girar el mapa un octavo de vuelta da la vista isométrica del juego.

`MapCell::Land` lleva también `snowy` (la columna está en un bioma nevado, donde su hierba es nieve). `marks_around` elige los edificios (mercados, herrerías, la nave y las torres que construyó el jugador, según `MarkKind`) a `radius` del centro como `MapMark` con su desplazamiento en columnas. `MarkKind::of_structure` dice qué estructuras tienen marca: cada torre y tótem la suya (dardos, catapulta, llama, resina y ámbar).

## Catálogo de API pública

### `grid.rs`

- [`MapCell`](grid.rs) — Una celda: fuera del mapa, sin descubrir, o la superficie de una columna.
- [`MapGrid::sample`](grid.rs) — Lee las columnas alrededor de un centro (radio mínimo 1).
  - Firma: `pub fn sample( centre: (i32, i32), radius: i32, column: impl Fn(i32, i32) -> Option<TerrainColumn>, snowy: impl Fn(i32, i32) -> bool, ) -> Self {`
- [`MapGrid::radius`, `MapGrid::side`, `MapGrid::cells`](grid.rs) — El radio, el lado (`2 * radio + 1`) y las celdas por filas.

#### Funciones y métodos

- [`MapGrid::radius`](grid.rs) — Columnas desde el centro hasta el borde.
  - Firma: `pub fn radius(&self) -> i32 {`
- [`MapGrid::side`](grid.rs) — Casillas a lo largo de un lado.
  - Firma: `pub fn side(&self) -> usize {`
- [`MapGrid::cells`](grid.rs) — Las casillas, fila a fila desde arriba.
  - Firma: `pub fn cells(&self) -> &[MapCell] {`

### `marks.rs`

- [`MarkKind`](marks.rs) — Lo que representa una marca: mercado, herrería, nave o una de las cinco torres.
- [`MapMark`](marks.rs) — Un edificio en el mapa: columnas desde el centro y su `MarkKind`.
- [`marks_around`](marks.rs) — Los edificios dentro del borde redondo.
  - Firma: `pub fn marks_around( centre: (i32, i32), radius: i32, buildings: impl IntoIterator<Item = ((i32, i32), MarkKind)>, ) -> Vec<MapMark> {`
