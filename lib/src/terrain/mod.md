# Terrain

Este dominio de cliente construye las vistas, apariencias y bloques visibles del terreno a partir de `iso::terrain`. Traduce columnas, materiales y apariencia lógica a composiciones de sprites y órdenes de dibujo.

Debe reutilizar las convenciones de proyección, assets y orden de escena compartidas. La invalidación de vistas y la reutilización de recursos visuales se mantienen aquí, separadas de la generación del terreno.

No modifica la topología ni la semilla del mundo. El crate `iso` sigue siendo autoridad sobre los datos de terreno.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `terrain_view.rs`

#### Constantes

- [`MATERIALS`](terrain_view.rs) — Todos los materiales de terreno, en el orden en que los indexan los arrays de la vista.
  - Declaración: `pub const MATERIALS: [TerrainMaterial; 6] = [ TerrainMaterial::Water, TerrainMaterial::Sand, TerrainMaterial::Ground, TerrainMaterial::Grass, TerrainMaterial::Path, TerrainMaterial::Stairs, ];`

- [`MATERIAL_SLOTS`](terrain_view.rs) — Cuántos slots necesita un array indexado por material.
  - Declaración: `pub const MATERIAL_SLOTS: usize = MATERIALS.len();`

#### Funciones y métodos

- [`slot`](terrain_view.rs) — Devuelve la posición de `material` dentro de los arrays indexados por material.
  - Firma: `pub const fn slot(material: TerrainMaterial) -> usize {`

### `terrain_view_appearance.rs`

#### Funciones y métodos

- [`new`](terrain_view_appearance.rs) — Resuelve el catálogo, pidiendo a `artwork` el frame y la medida de la cara superior de cada cara superior que una columna puede hacer crecer; cuando recibe los biomas del mundo, cada bioma pinta su propia hierba y tierra, si no, el mundo entero guarda la paleta global.
  - Firma: `pub fn new( seed: u64, artwork: impl Fn(&str) -> Option<(SpriteFrame, InkBox)>, biomes: Option<&WorldBiomes>, ) -> (Self, Vec<&'static str>) {`

- [`dressing_mut`](terrain_view_appearance.rs) — Las casillas vestidas a mano: donde el editor escribe sus trazos de tinte y de variante.
  - Firma: `pub fn dressing_mut(&mut self) -> &mut Dressing {`

- [`tint_zones`](terrain_view_appearance.rs) — Cuántas zonas de color tiene la paleta de un material en una columna (0 si ahí no se tiñe): aquello de lo que una zona elegida es índice.
  - Firma: `pub fn tint_zones(&self, material: TerrainMaterial, x: i32, y: i32) -> usize {`

- [`top_count`](terrain_view_appearance.rs) — Cuántas variantes puede crecer la hierba: aquello de lo que una variante elegida es índice.
  - Firma: `pub fn top_count(&self) -> usize {`

- [`tint`](terrain_view_appearance.rs) — Por lo que se multiplica un bloque de `material` apoyado en la columna `(x, y)`; con biomas, el tinte sale de la paleta del bioma que cubre la columna, sin biomas sale de la paleta global. Una casilla vestida a mano conserva su zona elegida; el resto siguen al ruido.
  - Firma: `pub fn tint(&self, material: TerrainMaterial, x: i32, y: i32) -> Color {`

- [`top`](terrain_view_appearance.rs) — El artwork de la cara superior que la columna `(x, y)` hace crecer, si su material hace crecer algo ahí. Una casilla vestida a mano crece lo que se le dio, o se queda plana; el resto siguen al ruido.
  - Firma: `pub fn top(&self, material: TerrainMaterial, x: i32, y: i32) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainLook::is_snowy`](terrain_view_appearance.rs) — Si la nieve cubre la columna `(x, y)`: su bioma es nevado.
  - Firma: `pub fn is_snowy(&self, x: i32, y: i32) -> bool {`
- [`TerrainLook::plain`](terrain_view_appearance.rs) — Qué aspecto del bloque liso muestra la columna `(x, y)` donde no crece nada.
  - Firma: `pub fn plain( &self, material: TerrainMaterial, x: i32, y: i32, ) -> Option<(SpriteFrame, InkBox)> {`

### `terrain_view_blocks.rs`

#### Funciones y métodos

- [`new`](terrain_view_blocks.rs) — Resuelve cada material contra el atlas: su bloque y su sprite de reflejo, y los dieciséis bloques de camino contra la máscara de conexión (bit `1` +x, `2` +y, `4` −x, `8` −y). Devuelve, por ese orden, los materiales de los que no hay bloque, los de los que no hay sprite de reflejo y las máscaras de los bloques de camino de los que no hay variante. El agua no tiene reflejo por diseño, así que nunca figura como reflejo ausente.
  - Firma: `pub fn new( atlas: &SpriteAtlas, ) -> (Self, Vec<TerrainMaterial>, Vec<TerrainMaterial>, Vec<u8>) {`

- [`frame`](terrain_view_blocks.rs) — El frame de bloque de `material`, ya resuelto contra el atlas.
  - Firma: `pub fn frame(&self, material: TerrainMaterial) -> Option<(SpriteFrame, InkBox)> {`

- [`path`](terrain_view_blocks.rs) — El bloque de camino cuyas bandas unen las caras de la máscara de conexión `mask` (solo los cuatro bits bajos).
  - Firma: `pub fn path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`

- [`stairs`](terrain_view_blocks.rs) — El bloque de gradas cuya subida va hacia `direction`, la que devuelve `iso::terrain::stairs_direction` para esa columna.
  - Firma: `pub fn stairs(&self, direction: WorldCoord) -> Option<(SpriteFrame, InkBox)> {`

- [`collect_terrain_sprites`](terrain_view_blocks.rs) — Encola los sprites de `columns`, que el llamante ordena y dibuja con todo lo demás. El bloque de superficie `Path` dibuja la variante cuyo mask de conexión (`iso::terrain::connection_mask` sobre las superficies de `surface_at`) corresponde; una variante ausente cae al bloque de camino plano. El terreno no se refleja en el agua; donde un muro sale del agua, encola la espuma que sube por su cara (`WallFoam`) y la de la orilla sobre el agua (`Foam`), después de los reflejos, y salta los bloques que el agua de delante tapa. `surroundings` es cómo contesta el mundo por las casillas alrededor de una columna, y `screen` es el tamaño de ventana contra el que se comprueba la visibilidad de cada bloque; el agua llega ya indexada en `WaterField`, por lo que la pasada no hace búsquedas de columnas por celda.
  - Firma: `pub fn collect_terrain_sprites<H, W, S>( columns: &[TerrainColumn], projection: ProjectionConfig, frames: &TerrainFrames, look: &TerrainLook, surroundings: Surroundings<H, W, S>, screen: (f64, f64), out: &mut Vec<SpriteDraw>, ) where H: Fn(WorldCoord) -> Option<i32>, W: Fn(i32, i32) -> Option<WaterCell>, S: Fn(WorldCoord) -> Option<TerrainMaterial> {`
- [`TerrainFrames::snow_path`](terrain_view_blocks.rs) — El bloque de camino de `mask` puesto sobre nieve, o el liso donde el atlas no lo tiene.
  - Firma: `pub fn snow_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::ground_edge`](terrain_view_blocks.rs) — El bloque de hierba cuyas esquinas de `mask` tocan tierra, o `None` si ninguna lo hace. La hierba al mismo nivel que tierra vecina (y sin nieve) lo dibuja en vez de su bloque liso; véase `edge_block`.
  - Firma: `pub fn ground_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::ground_edge_layer`](terrain_view_blocks.rs) — El parche de tierra de las esquinas de `mask`, o `None` si ninguna toca tierra. Un camino sin nieve lo dibuja justo encima de su bloque cuando una esquina toca tierra al mismo nivel, así el borde de hierba del camino se funde con la tierra sin variantes nuevas por combinación.
  - Firma: `pub fn ground_edge_layer(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::sand_edge`](terrain_view_blocks.rs) — El bloque de hierba cuyas esquinas de `mask` tocan arena, o `None` si ninguna lo hace.
  - Firma: `pub fn sand_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::ground_sand_edge`](terrain_view_blocks.rs) — El bloque de tierra cuyas esquinas de `mask` tocan arena, o `None` si ninguna lo hace.
  - Firma: `pub fn ground_sand_edge(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::edge_block`](terrain_view_blocks.rs) — El bloque que funde `host` (hierba o tierra) con el material blando que lo rodea al mismo nivel: la hierba elige el material que toca más esquinas (tierra en empate) y la tierra solo se funde con arena. `None` si ninguno toca. Devuelve también el material de la franja y cuántas esquinas toca, con lo que el tinte del bloque se mezcla entre el del anfitrión y el de la franja.
  - Firma: `pub fn edge_block( &self, host: TerrainMaterial, coord: WorldCoord, touches: impl Fn(WorldCoord, TerrainMaterial) -> bool, ) -> Option<EdgeBlock> {`
- [`TerrainFrames::wide_taper`](terrain_view_blocks.rs) — El bloque de camino ancho cuyos lados `narrow` se estrechan hasta un camino de una columna, o `None` donde el atlas no lo tiene (entonces se dibuja el ancho liso).
  - Firma: `pub fn wide_taper(&self, wide: u8, narrow: u8, snowy: bool) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::wide_path`](terrain_view_blocks.rs) — El bloque de un camino de dos columnas para `mask`, o el camino liso donde el atlas no lo tiene.
  - Firma: `pub fn wide_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`
- [`TerrainFrames::snow_wide_path`](terrain_view_blocks.rs) — El camino de dos columnas de `mask` sobre nieve, o el camino liso de nieve donde el atlas no lo tiene.
  - Firma: `pub fn snow_wide_path(&self, mask: u8) -> Option<(SpriteFrame, InkBox)> {`

#### Tipos

- [`Surroundings`](terrain_view_blocks.rs) — Cómo contesta el mundo por las casillas alrededor de una columna: su altura de streaming, el agua, si la hay, que yace sobre ellas, y la superficie de cada una, que el bloque de superficie de camino lee para elegir su máscara de conexión.
  - Declaración: `pub struct Surroundings<H, W, S> where H: Fn(WorldCoord) -> Option<i32>, W: Fn(i32, i32) -> Option<WaterCell>, S: Fn(WorldCoord) -> Option<TerrainMaterial> { pub height_at: H, pub water_at: W, pub surface_at: S, }`

#### Constantes

- [`TERRAIN_LAYER`](terrain_view_blocks.rs) — El terreno se dibuja por debajo de todo lo que se apoya en él.
  - Declaración: `pub const TERRAIN_LAYER: i32 = 0;`

## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `terrain_view_appearance.rs`

#### Constantes internas

- [`GRASS_TINTS`](terrain_view_appearance.rs) — Zonas de hierba globales, del ruido más bajo al más alto: frondosa y más oscura, ligeramente más oscura.
  - Declaración: `const GRASS_TINTS: (f64, &[u32]) = (10.0, &[0xbfd5bd, 0xdde9d4, 0xffffff, 0xfff0c0, 0xffe49c]);`

- [`LAND_TINTS`](terrain_view_appearance.rs) — Suelo desnudo y los tonos de tierra globales: mucho más sutiles que la hierba.
  - Declaración: `const LAND_TINTS: (f64, &[u32]) = (11.0, &[0xffffff, 0xfffbea, 0xf4f9df, 0xf2f5d6]);`

- [`GRASS_TINT_SCALE`](terrain_view_appearance.rs) — Ancho de un borrón de zona de hierba o camino, en columnas.
  - Declaración: `const GRASS_TINT_SCALE: f64 = 10.0;`

- [`GROUND_TINT_SCALE`](terrain_view_appearance.rs) — Ancho de un borrón de zona de tierra, en columnas.
  - Declaración: `const GROUND_TINT_SCALE: f64 = 11.0;`

- [`GRASS_TOPS`](terrain_view_appearance.rs) — Las caras superiores extra que una columna de hierba puede hacer crecer, y la proporción de toda la hierba que cada una debería cubrir.
  - Declaración: `const GRASS_TOPS: &[(&str, f64)] = &[ ("/assets/grass/block_flowers.png", 0.05), ("/assets/grass/block_flowers_2.png", 0.04), ("/assets/grass/block_wildflowers_red.png", 0.025), ("/assets/grass/block_wildflowers_white.png", 0.025), ("/assets/grass/block_leaves.png", 0.04), ("/assets/grass/block_pebbles.png", 0.035), ("/assets/grass/block_mushrooms.png", 0.015), ];`

### `terrain_view_blocks.rs`

#### Funciones internas

- [`reach`](terrain_view_blocks.rs) — Hasta dónde llega el artwork de cualquiera de estos materiales por encima y por debajo del suelo que.
  - Firma: `fn reach(&self, tile_width: f64) -> (f64, f64) {`

- [`exposed_floor`](terrain_view_blocks.rs) — El bloque más bajo de una columna que aún debe dibujarse.
  - Firma: `fn exposed_floor(elevation: i32, in_front: impl IntoIterator<Item = Option<i32>>) -> i32 {`

#### Constantes internas

- [`MAX_EXPOSED_BLOCKS`](terrain_view_blocks.rs) — Hasta qué punto por debajo de su superficie se apila alguna vez una columna. Una columna junto a una fosa marina profunda.
  - Declaración: `const MAX_EXPOSED_BLOCKS: i32 = 10;`
