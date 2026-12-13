# Minimap

El terreno alrededor del jugador como una cuadrícula de celdas que el HUD pinta. No sabe de colores ni de pantalla: solo qué hay en cada columna.

`MapGrid::sample(centre, radius, column)` lee las columnas a `radius` del centro a través de `column` (en el juego, `ChunkManager::column_at`, que responde `None` en un chunk sin descubrir). Cada celda es `MapCell::Outside` (fuera del borde redondo), `Unseen` (chunk sin descubrir) o `Land` (material y elevación de la superficie). Las filas van de arriba abajo: a la derecha es `+x` del mundo y abajo es `-y`, de modo que girar el mapa un octavo de vuelta da la vista isométrica del juego.

## Catálogo de API pública

### `grid.rs`

- [`MapCell`](grid.rs) — Una celda: fuera del mapa, sin descubrir, o la superficie de una columna.
- [`MapGrid::sample`](grid.rs) — Lee las columnas alrededor de un centro (radio mínimo 1).
  - Firma: `pub fn sample( centre: (i32, i32), radius: i32, column: impl Fn(i32, i32) -> Option<TerrainColumn>, ) -> Self {`
- [`MapGrid::radius`, `MapGrid::side`, `MapGrid::cells`](grid.rs) — El radio, el lado (`2 * radio + 1`) y las celdas por filas.
