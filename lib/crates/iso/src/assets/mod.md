# Assets

Este dominio describe los datos que componen un atlas: manifiestos versionados, marcos, hojas de poses y su geometría medida. Es la fuente de verdad para identificar sprites y sus límites sin acoplarse a un formato de imagen ni a una biblioteca gráfica.

Los módulos deben mantener datos serializables, validables y estables entre versiones. Las rutas o identificadores incluidos aquí son contratos de contenido; los cambios incompatibles requieren una migración explícita del manifiesto.

No carga archivos, no administra cachés y no dibuja texturas. Esas responsabilidades pertenecen al cliente de presentación.


**Motor.** El manifiesto, la geometría del dibujo, las hojas de poses, las páginas del atlas y el atlas ligero viven en el motor isométrico, `iso_engine_core::assets` ([mod.md](../../../../../engine/crates/iso-engine-core/src/assets/mod.md), en inglés), y este módulo los reexporta: el juego los usa igual que antes, como `iso::assets`. Aquí solo queda lo propio de Armada.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `terrain_sprites.rs`

#### Funciones y métodos

- [`terrain_sprite_source`](terrain_sprites.rs) — Ruta de origen del asset de bloque que dibuja `material`. Las gradas responden con el bloque de camino liso: solo la cima de su columna se lee como escalones, y esa obra la da `stairs_sprite_source` cuando ya se conoce la dirección.
  - Firma: `pub fn terrain_sprite_source(material: TerrainMaterial) -> &'static str {`

- [`path_sprite_source`](terrain_sprites.rs) — Ruta de origen del bloque de camino para la máscara de conexión `mask` (solo los cuatro bits bajos).
  - Firma: `pub fn path_sprite_source(mask: u8) -> &'static str {`

- [`ground_edge_sprite_source`](terrain_sprites.rs) — Ruta del bloque de hierba con borde de tierra para la máscara de esquinas `mask`, o `None` si ninguna esquina toca tierra.
  - Firma: `pub fn ground_edge_sprite_source(mask: u8) -> Option<&'static str> {`
- [`ground_edge_layer_sprite_source`](terrain_sprites.rs) — Ruta del parche de tierra que se pone sobre el borde de hierba de un camino para la máscara de esquinas `mask`, o `None` si ninguna toca tierra.
  - Firma: `pub fn ground_edge_layer_sprite_source(mask: u8) -> Option<&'static str> {`
- [`sand_edge_sprite_source`](terrain_sprites.rs) — Ruta del bloque de hierba con borde de arena para la máscara de esquinas `mask`, o `None` si ninguna toca arena.
  - Firma: `pub fn sand_edge_sprite_source(mask: u8) -> Option<&'static str> {`
- [`ground_sand_edge_sprite_source`](terrain_sprites.rs) — Ruta del bloque de tierra con borde de arena para la máscara `mask`, o `None` si ninguna esquina toca arena.
  - Firma: `pub fn ground_sand_edge_sprite_source(mask: u8) -> Option<&'static str> {`
- [`wide_taper_index`](terrain_sprites.rs) — Índice en `WIDE_TAPER_PAIRS` de una casilla de camino ancho unida a otras anchas por `wide` y a un camino de una columna por `narrow`.
  - Firma: `pub fn wide_taper_index(wide: u8, narrow: u8) -> Option<usize> {`
- [`stairs_sprite_source`](terrain_sprites.rs) — Ruta del bloque de gradas cuya subida va hacia `direction`, o `None` si no es una de las cuatro caras.
  - Firma: `pub fn stairs_sprite_source(direction: WorldCoord) -> Option<&'static str> {`

#### Constantes

- [`PATH_BLOCK_SOURCES`](terrain_sprites.rs) — Las dieciséis rutas de origen de los bloques de camino, una por máscara de conexión: el índice es la máscara (bit `1` se une a +x, `2` a +y, `4` a −x, `8` a −y).
  - Declaración: `pub const PATH_BLOCK_SOURCES: [&str; 16] = [`

- [`GROUND_EDGE_LAYER_BLOCK_SOURCES`](terrain_sprites.rs) — Los quince parches de tierra (`groundedgelayer`), transparentes salvo el lecho, uno por máscara de esquinas `1..=15`; se dibujan sobre un camino.
  - Declaración: `pub const GROUND_EDGE_LAYER_BLOCK_SOURCES: [&str; 15] = [`
- [`GROUND_EDGE_BLOCK_SOURCES`](terrain_sprites.rs) — Los quince bloques de hierba con borde de tierra, uno por máscara de esquinas `1..=15` (índice `mask - 1`; bit `1` esquina +x −y, `2` +x +y, `4` −x +y, `8` −x −y). La máscara `0` es la hierba lisa.
  - Declaración: `pub const GROUND_EDGE_BLOCK_SOURCES: [&str; 15] = [`
- [`SAND_EDGE_BLOCK_SOURCES`](terrain_sprites.rs) — Los quince bloques de hierba con borde de arena, por máscara de esquinas `1..=15` (índice `mask - 1`).
  - Declaración: `pub const SAND_EDGE_BLOCK_SOURCES: [&str; 15] = [`
- [`GROUND_SAND_EDGE_BLOCK_SOURCES`](terrain_sprites.rs) — Los quince bloques de tierra con borde de arena, por máscara de esquinas.
  - Declaración: `pub const GROUND_SAND_EDGE_BLOCK_SOURCES: [&str; 15] = [`
- [`WIDE_TAPER_PAIRS`](terrain_sprites.rs) — Las parejas `(ancho, angosto)` de máscaras de lados de las casillas de camino ancho que unen con uno de una columna, en el orden de sus sprites.
  - Declaración: `pub const WIDE_TAPER_PAIRS: [(u8, u8); 16] = [`
- [`WIDE_TAPER_BLOCK_SOURCES`](terrain_sprites.rs) — Los bloques de camino ancho cuyos lados angostos se estrechan hasta el camino de una columna, según el índice de `WIDE_TAPER_PAIRS`.
  - Declaración: `pub const WIDE_TAPER_BLOCK_SOURCES: [&str; 16] = [`
- [`SNOW_WIDE_TAPER_BLOCK_SOURCES`](terrain_sprites.rs) — Las mismas transiciones puestas sobre nieve.
  - Declaración: `pub const SNOW_WIDE_TAPER_BLOCK_SOURCES: [&str; 16] = [`
- [`STAIRS_BLOCK_SOURCES`](terrain_sprites.rs) — Ruta del bloque de gradas para cada dirección hacia la que sube la escalera, en el orden del contrato (+x, +y, −x, −y). Cada archivo está dibujado en su propia orientación, nunca espejado, así que las caras iluminadas y las sombreadas se quedan donde las pone el sol.
  - Declaración: `pub const STAIRS_BLOCK_SOURCES: [(WorldCoord, &str); 4] = [...];`
- [`WIDE_PATH_BLOCK_SOURCES`](terrain_sprites.rs) — Los bloques del camino de dos columnas, según la máscara de conexión.
  - Declaración: `pub const WIDE_PATH_BLOCK_SOURCES: [&str; 16];`
- [`SNOW_PATH_BLOCK_SOURCES`](terrain_sprites.rs) — Los mismos caminos puestos sobre nieve, para los biomas nevados.
  - Declaración: `pub const SNOW_PATH_BLOCK_SOURCES: [&str; 16];`
- [`SNOW_WIDE_PATH_BLOCK_SOURCES`](terrain_sprites.rs) — El camino de dos columnas puesto sobre nieve, según la máscara (véase `WIDE_PATH_BLOCK_SOURCES`).
  - Declaración: `pub const SNOW_WIDE_PATH_BLOCK_SOURCES: [&str; 16];`
