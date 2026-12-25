# Terrain

Este dominio modela columnas, materiales, ruido, generación, las máscaras de conexión de camino, las gradas que suben el camino de nivel y la apariencia determinista del terreno. Contiene las reglas que convierten una ubicación del mundo en datos de suelo, elevación y aspecto lógico.

La generación debe ser reproducible a partir de su semilla y parámetros. Las estructuras de terreno se mantienen libres de recursos visuales para que puedan usarse en persistencia, simulación y clientes distintos.

No genera mallas, no carga sprites ni emite draw calls. Esas vistas pertenecen al cliente de presentación.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `appearance.rs`

#### Funciones y métodos

- [`new`](appearance.rs) — `scale` es aproximadamente el ancho de un borrón del campo, en columnas.
  - Firma: `pub fn new(seed: u64, label: &str, scale: f64, detail: f64) -> Self {`

- [`sample`](appearance.rs) — El valor del campo en la columna `(x, y)`.
  - Firma: `pub fn sample(&self, x: i32, y: i32) -> f64 {`

- [`derive_seed`](appearance.rs) — Un flujo propio para `label` en el mundo de `seed`: FNV-1a sobre la etiqueta.
  - Firma: `pub fn derive_seed(seed: u64, label: &str) -> u64 {`

- [`new`](appearance.rs) — `colors` son multiplicadores `0xRRGGBB`, ordenados de oscuro a claro; una lista vacía no tiñe nada.
  - Firma: `pub fn new(seed: u64, label: &str, scale: f64, colors: &[u32]) -> Option<Self> {`

- [`zone_count`](appearance.rs) — Cuántas zonas tiene la paleta: aquello de lo que una zona elegida es índice.
  - Firma: `pub fn zone_count(&self) -> usize {`

- [`color`](appearance.rs) — El multiplicador de una zona, acotado a la paleta.
  - Firma: `pub fn color(&self, zone: usize) -> u32 {`

- [`at`](appearance.rs) — El multiplicador de la columna `(x, y)`.
  - Firma: `pub fn at(&self, x: i32, y: i32) -> u32 {`

- [`zone_index`](appearance.rs) — En cuál de las `count` partes iguales de `[0, 1]` cae el valor de campo `value`.
  - Firma: `pub fn zone_index(value: f64, count: usize) -> usize {`

- [`tint_channels`](appearance.rs) — Los tres canales de un multiplicador `0xRRGGBB`, cada uno en `[0, 1]`.
  - Firma: `pub fn tint_channels(color: u32) -> (f32, f32, f32) {`

- [`new`](appearance.rs) — `chances` es la proporción de todas las columnas que debe cubrir cada variante.
  - Firma: `pub fn new(seed: u64, label: &str, chances: &[f64]) -> Option<Self> {`

- [`pick`](appearance.rs) — La variante que crece en la columna `(x, y)`, o `None` para la propia parte superior lisa del material.
  - Firma: `pub fn pick(&self, x: i32, y: i32) -> Option<usize> {`

#### Constantes

- [`VARIANT_PATCH_SCALE`](appearance.rs) — Tamaño de un grupo de variantes, en columnas: donde las plantas crecen juntas.
  - Declaración: `pub const VARIANT_PATCH_SCALE: f64 = 6.0;`

- [`VARIANT_KIND_SCALE`](appearance.rs) — Tamaño de una zona cuyos grupos son todos de un mismo tipo (un prado de flores amarillas, un rincón de hojas).
  - Declaración: `pub const VARIANT_KIND_SCALE: f64 = 24.0;`

- [`VARIANT_PATCH_FILL`](appearance.rs) — Proporción de columnas dentro de un grupo que muestran una variante: un grupo es denso pero no sólido.
  - Declaración: `pub const VARIANT_PATCH_FILL: f64 = 0.7;`

### `columns.rs`

#### Funciones y métodos

- [`material_at`](columns.rs) — Material en un nivel relleno; los bloques bajo una superficie seca sostienen su parte superior.
  - Firma: `pub fn material_at(self, level: i32) -> Option<TerrainMaterial> {`

- [`blocks_from`](columns.rs) — Bloques desde el nivel elegido como suelo hasta la parte superior, inclusive, del más bajo al más alto.
  - Firma: `pub fn blocks_from(self, floor: i32) -> impl Iterator<Item = TerrainBlock> {`
- [`TerrainMaterial::bears_entities`](columns.rs) — Si algo puede estar sobre un bloque de este material.
  - Firma: `pub fn bears_entities(self) -> bool {`

### `connection_mask.rs`

#### Funciones y métodos

- [`connection_mask`](connection_mask.rs) — Las caras de `coord` que unen camino: máscara de cuatro bits con el mismo orden que la lámina de bloques de camino (`1` +x, `2` +y, `4` −x, `8` −y); una grada une como cualquier otro bloque de camino, y un vecino ausente o sin camino no une.
  - Firma: `pub fn connection_mask( coord: WorldCoord, at: impl Fn(WorldCoord) -> Option<TerrainMaterial>, ) -> u8 {`
- [`narrow_road_mask`](connection_mask.rs) — Los lados de `coord` que unen un camino de una columna: vecinos de camino que no forman parte de un camino ancho. Una casilla ancha los dibuja estrechándose hasta el ancho del camino angosto.
  - Firma: `pub fn narrow_road_mask( coord: WorldCoord, at: impl Fn(WorldCoord) -> Option<TerrainMaterial>, ) -> u8 {`
- [`is_wide_road`](connection_mask.rs) — Si `coord` es parte de un camino de dos columnas: está en un cuadrado de cuatro columnas de camino.
  - Firma: `pub fn is_wide_road(coord: WorldCoord, at: impl Fn(WorldCoord) -> Option<TerrainMaterial>) -> bool {`

### `corner_mask.rs`

#### Funciones y métodos

- [`corner_mask`](corner_mask.rs) — Las esquinas de la columna `coord` que tocan un vecino que `touches` acepta (tierra, arena…), como máscara de cuatro bits del arte de borde: una esquina cuenta si alguna de las tres columnas que la comparten (los dos lados y la diagonal) lo cumple. Dos columnas que comparten un lado comparten sus dos esquinas, así que sus bordes casan (Wang de esquinas).
  - Firma: `pub fn corner_mask(coord: WorldCoord, touches: impl Fn(WorldCoord) -> bool) -> u8 {`

### `stairs.rs`

#### Funciones y métodos

- [`stairs_direction`](stairs.rs) — La cara hacia la que sube la grada de `coord` cuando el camino que lleva encima queda un bloque entero por encima del camino de uno de sus lados: la dirección contraria a ese vecino más bajo. `None` si el camino sigue a nivel, cae más de un bloque o solo linda con suelo liso. Las caras se leen en el orden del contrato (+x, +y, −x, −y). La regla solo lee el terreno, así que el mundo materializa la grada y la vista la viste con la misma respuesta.
  - Firma: `pub fn stairs_direction( coord: WorldCoord, elevation: i32, at: impl Fn(WorldCoord) -> Option<(TerrainMaterial, i32)>, ) -> Option<WorldCoord> {`

- [`is_road`](stairs.rs) — Si una superficie lleva el camino: sus bloques de camino y las gradas entre sus niveles.
  - Firma: `pub fn is_road(material: TerrainMaterial) -> bool {`

### `generation.rs`

#### Funciones y métodos

- [`validate`](generation.rs) — Valida la configuración (ruidos finitos en rango, cotas coherentes); `InvalidTerrainConfig` si no.
  - Firma: `pub fn validate(self) -> Result<Self, InvalidTerrainConfig> {`

- [`new`](generation.rs) — Construye una instancia nueva con los valores iniciales indicados por los parámetros.
  - Firma: `pub fn new(config: TerrainConfig) -> Result<Self, InvalidTerrainConfig> {`

- [`flat_chunk`](generation.rs) — Un chunk de columnas planas a un nivel y de un solo material: el suelo del que parte el editor, en el mismo orden x-mayor que produce el generador.
  - Firma: `pub fn flat_chunk( chunk: ChunkCoord, elevation: i32, surface: TerrainMaterial, ) -> Vec<TerrainColumn> {`

- [`height_at`](generation.rs) — Altura en una columna absoluta del mundo, independiente del orden de recorrido de chunks.
  - Firma: `pub fn height_at(&self, coord: WorldCoord) -> i32 {`

- [`column_at`](generation.rs) — Genera la columna de terreno en `coord` (ruido absoluto, determinista por semilla).
  - Firma: `pub fn column_at(&self, coord: WorldCoord) -> TerrainColumn {`

- [`generate_chunk`](generation.rs) — Columnas en orden x-major, incluidos los límites de chunk y las coordenadas con signo.
  - Firma: `pub fn generate_chunk(&self, chunk: ChunkCoord) -> Vec<TerrainColumn> {`

#### Constantes

- [`WORLD_SEED`](generation.rs) — La semilla con la que genera el mundo que arranca el juego: el valor por defecto del dominio y la configuración del cliente la comparten.
  - Declaración: `pub const WORLD_SEED: u64 = 937516841;`
- [`WATER_LEVEL`](generation.rs) — La elevación de toda columna de agua: el mundo tiene un único nivel, por hondo que fuera el ruido.
  - Declaración: `pub const WATER_LEVEL: i32 = -1;`

### `noise.rs`

#### Funciones y métodos

- [`lattice_at`](noise.rs) — El valor de retícula de un punto entero.
  - Firma: `pub fn lattice_at(seed: u64, x: i64, y: i64) -> f64 {`

- [`value_noise`](noise.rs) — Campo suave en `[0, 1]`; la identidad de un chunk nunca entra en el muestreo.
  - Firma: `pub fn value_noise(seed: u64, x: f64, y: f64, scale: f64) -> f64 {`


## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `appearance.rs`

#### Funciones internas

- [`sorted_samples`](appearance.rs) — El campo sobre una cuadrícula fija, en orden ascendente: la muestra a partir de la cual se leen los umbrales.
  - Firma: `fn sorted_samples(field: &NoiseField) -> Vec<f64> {`

- [`quantile`](appearance.rs) — El valor de `sorted` por debajo del cual queda `fraction` de él.
  - Firma: `fn quantile(sorted: &[f64], fraction: f64) -> f64 {`

#### Constantes internas

- [`CALIBRATION_SIDE`](appearance.rs) — Lado, en muestras, de la cuadrícula sobre la que se miden los campos para convertir proporciones en umbrales.
  - Declaración: `const CALIBRATION_SIDE: i32 = 96;`

- [`CALIBRATION_STEP`](appearance.rs) — Columnas entre dos muestras de calibración, de modo que la cuadrícula abarca muchos grupos y muchas zonas.
  - Declaración: `const CALIBRATION_STEP: i32 = 5;`

### `generation.rs`

#### Funciones internas

- [`default`](generation.rs) — Implementación de `Default`: el generador con `WORLD_SEED` y parámetros estándar.
  - Firma: `fn default() -> Self {`

### `noise.rs`

#### Funciones internas

- [`hash`](noise.rs) — Hash de `(seed, x, y)` (FNV-1a mezclada): base del ruido determinista.
  - Firma: `fn hash(seed: u64, x: i64, y: i64) -> u64 {`

- [`lattice`](noise.rs) — Valor de retícula (0..1) en `(x, y)` para `seed`.
  - Firma: `fn lattice(seed: u64, x: i64, y: i64) -> f64 {`

- [`smooth`](noise.rs) — Curva de suavizado cuádrica del interpolante.
  - Firma: `fn smooth(t: f64) -> f64 {`

- [`mix`](noise.rs) — Interpolación lineal entre `a` y `b` por `t`.
  - Firma: `fn mix(a: f64, b: f64, t: f64) -> f64 {`
