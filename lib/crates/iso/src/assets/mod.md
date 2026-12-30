# Assets

Este dominio describe los datos que componen un atlas: manifiestos versionados, marcos, hojas de poses y su geometría medida. Es la fuente de verdad para identificar sprites y sus límites sin acoplarse a un formato de imagen ni a una biblioteca gráfica.

Los módulos deben mantener datos serializables, validables y estables entre versiones. Las rutas o identificadores incluidos aquí son contratos de contenido; los cambios incompatibles requieren una migración explícita del manifiesto.

No carga archivos, no administra cachés y no dibuja texturas. Esas responsabilidades pertenecen al cliente de presentación.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `ink.rs`

#### Funciones y métodos

- [`elevation_step`](ink.rs) — Hasta dónde sube un paso de elevación en pantalla, para los dibujos trazados según esta plantilla.
  - Firma: `pub fn elevation_step(tile_width: f64) -> f64 {`

- [`rounded`](ink.rs) — La caja redondeada a seis decimales de un ancho de casilla, para escribirla en el manifiesto.
  - Firma: `pub fn rounded(self) -> Self {`

- [`scaled`](ink.rs) — El mismo dibujo escalado en torno al suelo sobre el que se apoya, de modo que permanezca en su sitio.
  - Firma: `pub fn scaled(self, by: f64) -> Self {`

- [`reflection_asset`](ink.rs) — El asset con lo que el agua muestra de `source`, la vista de su parte de abajo: `/assets/tree/block_10.png` → `/assets/tree/block_10-reflection.png`.
  - Firma: `pub fn reflection_asset(source: &str) -> String {`
- [`sidecar_tiles`](ink.rs) — La huella declarada en el `data.json` de un asset, `"3x1x5"`: casillas a lo largo de x, casillas a lo largo de y y bloques de alto. Un PNG no tiene sitio para ella, así que vive en el sidecar junto a la imagen.
  - Firma: `pub fn sidecar_tiles(json: &str) -> Option<&str> {`

- [`template_canvas`](ink.rs) — El lienzo de plantilla que implican las `tiles`, como `(x, y, ancho, alto)` en las unidades de la plantilla: el que `artifacts/vox/clay/vox_render.py` usa para un asset de esa huella, de modo que sus píxeles vuelven a la plantilla por él.
  - Firma: `pub fn template_canvas(tiles: Option<&str>) -> (f64, f64, f64, f64) {`

- [`measure_ink`](ink.rs) — La caja del dibujo, a partir de los píxeles opacos de un asset dibujado sobre su lienzo de plantilla.
  - Firma: `pub fn measure_ink(canvas: (u32, u32), bounds: (u32, u32, u32, u32), tiles: Option<&str>) -> Option<InkBox> {`

#### Constantes

- [`TEMPLATE_TILE_WIDTH`](ink.rs) — Ancho de una casilla en las unidades propias de la plantilla.
  - Declaración: `pub const TEMPLATE_TILE_WIDTH: f64 = 1024.0;`

- [`TEMPLATE_ANCHOR`](ink.rs) — Posición en pantalla del centro del suelo de la casilla de ancla en las unidades propias de la plantilla.
  - Declaración: `pub const TEMPLATE_ANCHOR: (f64, f64) = (512.0, 256.0);`

- [`TEMPLATE_BLOCK_HEIGHT`](ink.rs) — Altura del cuerpo de un bloque en las unidades propias de la plantilla: hasta dónde sube un paso de elevación.
  - Declaración: `pub const TEMPLATE_BLOCK_HEIGHT: f64 = 341.0;`

### `layout.rs`

#### Funciones y métodos

- [`ink_layout`](layout.rs) — Coloca el dibujo de un asset de modo que aterrice donde fue trazado, en relación con `ground`.
  - Firma: `pub fn ink_layout(ground: ScreenPoint, ink: InkBox, tile_width: f64) -> SpriteLayout {`

- [`corners`](layout.rs) — Las esquinas de la banda en pantalla, en orden de dibujo.
  - Firma: `pub fn corners(&self) -> &[(f64, f64)] {`

- [`uvs`](layout.rs) — Dónde cada esquina lee el dibujo completo, como fracciones `(along, down)` de las dimensiones de `layout`; una banda sesgada conserva estas fracciones sin sesgar.
  - Firma: `pub fn uvs(&self) -> &[(f64, f64)] {`

- [`footprint_band`](layout.rs) — La banda de un sprite de varias casillas que se apoya en la casilla `index` de su huella.
  - Firma: `pub fn footprint_band( layout: SpriteLayout, centre: ScreenPoint, step: (f64, f64), index: i32, cells: i32, bleed: f64, ) -> Option<SpriteBand> {`

- [`band_rows`](layout.rs) — La parte de una banda entre dos líneas horizontales (`top`, `bottom`, abiertas si faltan), con holgura `bleed`: así se corta una columna de pantalla que guarda varias casillas de la huella.
  - Firma: `pub fn band_rows( band: SpriteBand, top: Option<f64>, bottom: Option<f64>, bleed: f64, ) -> Option<SpriteBand> {`

- [`sway_band`](layout.rs) — La pieza de `layout` por encima (`top: true`), o por debajo, de la línea horizontal en `cut` (fracción de la altura desde el borde superior, limitada a `(0, 1)`; `None` si el corte no separa nada). El borde lejano de la pieza superior queda `shear` píxeles a la derecha de donde estaría; el borde sobre el corte no se mueve, de modo que la copa se inclina alrededor del corte y el tronco queda quieto.
  - Firma: `pub fn sway_band( layout: SpriteLayout, cut: f64, shear: f64, top: bool, ) -> Option<SpriteBand> {`
- [`wavy_bands`](layout.rs) — El cuadrilátero `corners` cortado por una línea ondulada en tiras verticales finas: las piezas de arriba o de abajo.
  - Firma: `pub fn wavy_bands( corners: [(f64, f64); 4], cut: f64, wave: (f64, f64, f64), strips: usize, top: bool, ) -> Vec<SpriteBand> {`
- [`sway_cut`](layout.rs) — La parte de `band`, una pieza de `layout`, por encima o por debajo de la línea horizontal en `cut`.
  - Firma: `pub fn sway_cut( band: SpriteBand, layout: SpriteLayout, cut: f64, shear: f64, top: bool, ) -> Option<SpriteBand> {`

### `lite.rs`

El arte a mitad de tamaño que carga un móvil: `scripts/lite-atlas.py` lo empaqueta y `content/json/assets.lite.json`
dice dónde cayó cada sprite. Lo demás (tinta, anclas, poses) es del manifiesto, que mide en casillas y no en píxeles.

#### Funciones y métodos

- [`wants_lite_atlas`](lite.rs) — Si toca cargar el arte a mitad de tamaño: en un móvil, o donde la GPU no puede juntar las páginas del atlas completo en una textura.
  - Firma: `pub fn wants_lite_atlas(phone: bool, full_height: u32, limit: u32) -> bool {`

- [`lighten_manifest`](lite.rs) — El manifiesto con cada marco llevado al arte ligero, o el id de la primera entrada que ese arte no tiene.
  - Firma: `pub fn lighten_manifest(mut manifest: AssetManifest, lite: &LiteAtlas) -> Result<AssetManifest, String> {`

#### Tipos

- [`LiteAtlas`](lite.rs) — La copia a mitad de tamaño: el fichero de su primera página, sus filas y el marco o la hoja de cada id.
- [`LiteSheet`](lite.rs) — Una hoja de poses a mitad de tamaño: su textura y el tamaño de una celda.

### `manifest.rs`

#### Funciones y métodos

- [`primary_frame`](manifest.rs) — Devuelve el primer marco disponible (único o primero de varios).
  - Firma: `pub fn primary_frame(&self) -> Option<SpriteFrame> {`

- [`sheet_frame`](manifest.rs) — El marco de la pose en la `column` de la fila de `facing`, para una entrada de hoja.
  - Firma: `pub fn sheet_frame(&self, facing: usize, column: usize) -> Option<SpriteFrame> {`

- [`texture_size`](manifest.rs) — El tamaño de la textura de la que se recortan los marcos de esta entrada.
  - Firma: `pub fn texture_size(&self, atlas: SpriteFrame) -> SpriteFrame {`

- [`frame_count`](manifest.rs) — Número de marcos de animación.
  - Firma: `pub fn frame_count(&self) -> usize {`

- [`artwork_key`](manifest.rs) — La identidad de un asset sin el fichero en el que está dibujado: su ruta de origen sin extensión. Un repintado es un PNG junto al dibujo al que sustituye, mientras que `entities.json` y el resto del motor siguen nombrando el dibujo, así que ambos se encuentran en una clave que no menciona el fichero.
  - Firma: `pub fn artwork_key(source: &str) -> &str {`

- [`validate_manifest`](manifest.rs) — Valida un manifiesto: versión de esquema, ids únicos, marcos dentro del atlas y sin cruzar dos páginas.
  - Firma: `pub fn validate_manifest(manifest: &AssetManifest) -> Result<(), ManifestError> {`

- [`atlas_page_count`](manifest.rs) — En cuántas páginas se corta un atlas de `height` filas (las páginas van apiladas una tras otra).
  - Firma: `pub fn atlas_page_count(height: u32) -> u32 {`

- [`atlas_page_used_rows`](manifest.rs) — Cuántas filas de color de la página `page` usa de verdad un atlas de `height` filas.
  - Firma: `pub fn atlas_page_used_rows(height: u32, page: u32) -> u32 {`

- [`atlas_grid`](manifest.rs) — Las `(columnas, filas)` de páginas con las que caben `count` en una sola textura de `limit` píxeles por lado, si caben.
  - Firma: `pub fn atlas_grid(count: u32, limit: u32) -> Option<(u32, u32)> {`

- [`atlas_page_origin`](manifest.rs) — Dónde está la página `page`, en píxeles, en una textura que las coloca `columns` por fila.
  - Firma: `pub fn atlas_page_origin(page: u32, columns: u32) -> (u32, u32) {`

- [`atlas_page_path`](manifest.rs) — El fichero de la página `page` del atlas en `atlas`: el propio atlas y luego `-1`, `-2`… a su lado.
  - Firma: `pub fn atlas_page_path(atlas: &str, page: u32) -> String {`

#### Constantes

- [`MANIFEST_SCHEMA_VERSION`](manifest.rs) — Versión de esquema de manifiesto que este crate entiende.
  - Declaración: `pub const MANIFEST_SCHEMA_VERSION: u32 = 2;`
- [`ATLAS_PAGE_WIDTH`](manifest.rs) — Ancho de cada página del atlas, en píxeles.
  - Declaración: `pub const ATLAS_PAGE_WIDTH: u32 = 4096;`
- [`ATLAS_PAGE_HEIGHT`](manifest.rs) — Alto de cada página del atlas: las filas de color y, debajo, sus normales a mitad de tamaño.
  - Declaración: `pub const ATLAS_PAGE_HEIGHT: u32 = ATLAS_PAGE_ROWS + ATLAS_PAGE_ROWS / 2;`
- [`ATLAS_PAGE_ROWS`](manifest.rs) — Filas de color de una página llena; sus mapas de normales ocupan debajo las filas a mitad de tamaño.
  - Declaración: `pub const ATLAS_PAGE_ROWS: u32 = 2730;`

### `sheet.rs`

#### Funciones y métodos

- [`rows`](sheet.rs) — Filas de la hoja: una por facing.
  - Firma: `pub fn rows(&self) -> usize {`

- [`cell_id`](sheet.rs) — El id del grupo que contiene la pose en la `column` de la fila de `facing`.
  - Firma: `pub fn cell_id(&self, facing: usize, column: usize) -> Option<String> {`

- [`ink`](sheet.rs) — Dónde pertenece el dibujo de cada casilla sobre el suelo en el que se apoya el jugador.
  - Firma: `pub fn ink(&self) -> InkBox {`

- [`parse_sheet`](sheet.rs) — Lee el sidecar JSON de la hoja (`{"frames": [...]}`), o `None` si no lleva ese esquema.
  - Firma: `pub fn parse_sheet(json: &str) -> Option<SheetGrid> {`

#### Constantes

- [`TEMPLATE_CANVAS_TOP`](sheet.rs) — Parte superior del lienzo de la plantilla de personaje en las unidades propias de la plantilla.
  - Declaración: `pub const TEMPLATE_CANVAS_TOP: f64 = -TEMPLATE_BLOCK_HEIGHT;`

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

## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `ink.rs`

#### Funciones internas

- [`ink_box`](ink.rs) — Una caja medida, en las unidades propias de la plantilla, tal como la recoge el manifiesto: relativa al centro del suelo de la casilla de ancla y desplazada hacia atrás a lo largo de la huella.
  - Firma: `fn ink_box(left: f64, top: f64, width: f64, height: f64, footprint: (i32, bool)) -> InkBox {`


- [`tile_counts`](ink.rs) — Las tres cuentas de una cadena de huella, cada una al menos uno: casillas a lo largo del eje x del dibujo, casillas a lo largo de su eje y, y bloques de alto.
  - Firma: `fn tile_counts(tiles: Option<&str>) -> (i32, i32, i32) {`

#### Constantes internas

- [`ROW`](ink.rs) — Cuánto baja por la pantalla una casilla a lo largo de cualquiera de los ejes, en anchos de casilla: un cuarto.
  - Declaración: `const ROW: f64 = 0.25;`

- [`HALF_TILE`](ink.rs) — Cuánto se desplaza por la pantalla una casilla a lo largo de cualquiera de los ejes, en anchos de casilla.
  - Declaración: `const HALF_TILE: f64 = 0.5;`

### `layout.rs`

#### Funciones internas

- [`clip`](layout.rs) — Sutherland–Hodgman: la parte de un polígono convexo donde `inside` no es negativa.
  - Firma: `fn clip(band: SpriteBand, inside: impl Fn((f64, f64)) -> f64) -> Option<SpriteBand> {`

- [`push`](layout.rs) — Añade el valor recibido a la colección o secuencia administrada.
  - Firma: `fn push(&mut self, corner: (f64, f64), uv: (f64, f64)) {`

### `manifest.rs`

#### Funciones internas

- [`fmt`](manifest.rs) — Formato del error de manifiesto para `std::fmt::Display`.
  - Firma: `fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {`
