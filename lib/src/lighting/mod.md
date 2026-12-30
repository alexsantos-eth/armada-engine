# Lighting

Este dominio de cliente implementa en Macroquad las sombras de nubes, siluetas, atlas y vistas derivados de `iso::lighting`. Materializa los cálculos puros de iluminación como recursos, máscaras y operaciones de presentación.

Debe adaptar el dominio sin introducir reglas alternativas de luz o de fase. La gestión de texturas, cámaras auxiliares y materiales visuales permanece encapsulada en este límite de infraestructura.

No es la fuente de verdad para geometría, exposición ni orden de sombras; esas decisiones pertenecen al crate `iso`.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `light_shafts.rs`

Franjas de luz solar sobre los poblados, como mucho tres por poblado y cada una en el centro de una de sus manzanas, con un charco de luz donde aterrizan. Miden unos dos bloques de ancho, se ven tenues al amanecer y de día; se inclinan al lado contrario de las sombras y respiran despacio. Los gradientes salen de texturas generadas al arrancar, sin assets.

- [`village_shafts`](light_shafts.rs) — Las franjas de un poblado: hasta `MAX_PER_VILLAGE` de sus manzanas, elegidas por un hash de su posición.
  - Firma: `pub fn village_shafts(village: &Settlement) -> Vec<Shaft> {`
- [`shafts_around`](light_shafts.rs) — Las franjas de los poblados al alcance de una celda.
  - Firma: `pub fn shafts_around(field: &WorldSettlements, x: i32, y: i32) -> Vec<Shaft> {`
- [`strength_for`](light_shafts.rs) — Cuánto quieren verse en una fase: tenues al amanecer y de día, nada el resto.
  - Firma: `pub fn strength_for(phase: BakePhase) -> f32 {`

#### Funciones y métodos

- [`approach`](light_shafts.rs) — `strength` movida hacia `target` por `elapsed_ms` de tiempo real.
  - Firma: `pub fn approach(strength: f32, target: f32, elapsed_ms: f64) -> f32 {`
- [`lean_for`](light_shafts.rs) — Cuánto, en longitudes, queda la punta de un haz al lado de su pie bajo `sun`.
  - Firma: `pub fn lean_for(sun: Vec3) -> f32 {`
- [`breath`](light_shafts.rs) — La respiración lenta de la luz de un haz en `seconds`: entre 0,7 y 1,0.
  - Firma: `pub fn breath(shaft: &Shaft, seconds: f64) -> f32 {`
- [`LightShafts::new`](light_shafts.rs) — Los haces, ocultos, con sus texturas hechas.
  - Firma: `pub fn new() -> Self {`
- [`LightShafts::nearby`](light_shafts.rs) — Los haces de los poblados alrededor de la casilla `(x, y)`, según `field`.
  - Firma: `pub fn nearby(&mut self, field: &WorldSettlements, (x, y): (i32, i32)) -> &[Shaft] {`
- [`LightShafts::visible`](light_shafts.rs) — Si se muestra algo.
  - Firma: `pub fn visible(&self) -> bool {`
- [`LightShafts::draw`](light_shafts.rs) — Dibuja `shafts` bajo `sun` en `seconds`.
  - Firma: `pub fn draw( &self, shafts: &[PlacedShaft], sun: Vec3, seconds: f64, tile: (f32, f32), foot: impl Fn(&PlacedShaft) -> Vec2, (width, height, margin): (f32, f32, f32), ) {`

#### Constantes

- [`MAX_PER_VILLAGE`](light_shafts.rs) — Lo máximo de haces que recibe un poblado.
  - Declaración: `pub const MAX_PER_VILLAGE: usize = 3;`
- [`FADE_PER_SECOND`](light_shafts.rs) — Qué rápido se apagan o encienden los haces al cambiar la fase, en fuerza por segundo.
  - Declaración: `pub const FADE_PER_SECOND: f32 = 0.8;`

### `cloud_shadows.rs`

#### Funciones y métodos

- [`new`](cloud_shadows.rs) — El patrón en reposo, dibujado desde `texture`.
  - Firma: `pub fn new(texture: Texture2D) -> Self {`

- [`advance`](cloud_shadows.rs) — Hace avanzar las nubes `elapsed_ms` de tiempo real.
  - Firma: `pub fn advance(&mut self, elapsed_ms: f64) {`

- [`draw`](cloud_shadows.rs) — Dibuja el patrón sobre la vista, con tantas copias como hagan falta para cubrirla.
  - Firma: `pub fn draw(&self, origin: (f64, f64), tile: (f64, f64), screen: (f64, f64)) {`

- [`cloud_copies`](cloud_shadows.rs) — Dónde va cada copia del patrón para cubrir una vista de tamaño `screen`.
  - Firma: `pub fn cloud_copies(anchor: (f64, f64), period: (f64, f64), screen: (f64, f64)) -> Vec<(f64, f64)> {`

#### Constantes

- [`CLOUD_SHADOW_SOURCE`](cloud_shadows.rs) — La ruta desde la que se carga el patrón, relativa a la raíz del cliente.
  - Declaración: `pub const CLOUD_SHADOW_SOURCE: &str = "content/images/cloud-shadow.png";`

- [`CLOUD_PERIOD_TILES`](cloud_shadows.rs) — Cuántas casillas abarca la repetición del patrón, a lo largo de ambos ejes de pantalla.
  - Declaración: `pub const CLOUD_PERIOD_TILES: f64 = 12.0;`

- [`CLOUD_SHADOW_ALPHA`](cloud_shadows.rs) — Opacidad del patrón completo: un tono plano, para que las nubes solapadas nunca se acumulen.
  - Declaración: `pub const CLOUD_SHADOW_ALPHA: f32 = 0.18;`

- [`CLOUD_DRIFT`](cloud_shadows.rs) — A qué velocidad derivan las nubes, en fracción de casilla por segundo real.
  - Declaración: `pub const CLOUD_DRIFT: (f64, f64) = (2.0 / 40.0, 0.5 / 20.0);`

### `shadow_view.rs`

#### Funciones y métodos

- [`new`](shadow_view.rs) — Una escena vacía iluminada por la fase `phase`, que muestrea `masks`.
  - Firma: `pub fn new( phase: BakePhase, masks: SilhouetteMasks, atlas: ShadowAtlas, tile_width: f64, box_height: f64, ) -> Self {`

- [`phase`](shadow_view.rs) — La fase con la que se hornean las sombras actuales.
  - Firma: `pub fn phase(&self) -> BakePhase {`

- [`chunk_fade`](shadow_view.rs) — Cuánto ha desvanecido un chunk: `0.0` justo al terminar el horneado de un cambio de fase, `1.0` pasados `PHASE_TRANSITION_SECONDS` (`game::config`). Los horneados que aterrizan fuera de un cambio de fase reportan `1.0` desde el inicio.
  - Firma: `pub fn chunk_fade(&self, coord: ChunkCoord) -> f32 {`

- [`set_phase`](shadow_view.rs) — Cambia de fase e invalida los mapas derivados para rehornear los chunks visibles. Abre la ventana de fade: los horneados frescos hacen fade-in hasta que `update` encuentra nada pendiente; volver a la misma fase no la abre.
  - Firma: `pub fn set_phase(&mut self, phase: BakePhase) {`

- [`settled`](shadow_view.rs) — Si al horneado no le queda nada por hacer para los chunks dados: sin trabajo en curso, sin nada pendiente de hornear y con todos ellos fundidos del todo. Es lo que espera el paso `settle` de una corrida guionizada antes de capturar.
  - Firma: `pub fn settled(&self, manager: &ChunkManager, shown: &[ChunkCoord]) -> bool {`
- [`erase`](shadow_view.rs) — Quita del horneado la sombra de algo que acaba de salir del mundo: vuelve a leer los proyectores de los chunks tocados y encola un parche por chunk (`iso::lighting::patch_of`) para las columnas de `stale`; `update` los hornea antes que cualquier chunk, dentro del presupuesto, y los copia sobre el hueco del chunk en el atlas. No rehornea chunks enteros ni deja un fotograma sin sombras. Las sombras que recibían las entidades y caras vecinas no se recalculan hasta el próximo horneado del chunk.
  - Firma: `pub fn erase(&mut self, manager: &ChunkManager, stale: iso::grid::WorldRect) {`
- [`forget`](shadow_view.rs) — Descarta el horneado de un chunk para que la siguiente pasada lo hornee otra vez: lo que pide una edición de su terreno o de sus entidades, porque su luz ya no corresponde al suelo.
  - Firma: `pub fn forget(&mut self, coord: ChunkCoord) {`

- [`update`](shadow_view.rs) — Dedica hasta [`BAKE_BUDGET_MS`] a poner al día el horneado para `shown`, olvida lo que el stream ya no tiene y hace avanzar el fade de los chunks horneados para un cambio de fase con `dt_seconds` de tiempo real. Los horneados que aterrizan fuera de un cambio de fase aparecen enteros. Cierra la ventana de fade cuando no queda trabajo.
  - Firma: `pub fn update(&mut self, manager: &ChunkManager, shown: &[ChunkCoord], dt_seconds: f32) {`

- [`collect_faces`](shadow_view.rs) — Encola la sombra en cada cara vertical expuesta del terreno de `coord`.
  - Firma: `pub fn collect_faces( &self, coord: ChunkCoord, projection: ProjectionConfig, out: &mut Vec<SpriteDraw>, ) {`

- [`shade_of`](shadow_view.rs) — Las sombras que caen sobre la entidad situada en `cell`, si se horneó alguna.
  - Firma: `pub fn shade_of(&self, coord: ChunkCoord, cell: (i32, i32)) -> Option<&ShadeGrid> {`

- [`shade_moving`](shadow_view.rs) — Las sombras que caen sobre algo situado donde está el jugador, muestreadas ahora.
  - Firma: `pub fn shade_moving( &self, manager: &ChunkManager, receiver: &ShadowReceiver, ) -> Option<ShadeGrid> {`

- [`collect_ground`](shadow_view.rs) — Encola la sombra de terreno de cada columna sombreada de `chunk`.
  - Firma: `pub fn collect_ground( &self, coord: ChunkCoord, columns: &[TerrainColumn], projection: ProjectionConfig, out: &mut Vec<SpriteDraw>, ) {`

- [`extent_of_ink`](shadow_view.rs) — Dónde se dibuja un dibujo medido alrededor del punto de terreno sobre el que se apoya, en píxeles de pantalla.
  - Firma: `pub fn extent_of_ink(ink: InkBox, tile_width: f64) -> SpriteExtent {`

- [`receiver_of`](shadow_view.rs) — El receiver que forma un sprite dibujado en `layout` y situado en `foot` a elevación `elevation`.
  - Firma: `pub fn receiver_of( layout: SpriteLayout, feet: ScreenPoint, foot: (f64, f64), elevation: f64, ) -> ShadowReceiver {`

- [`lattice_of`](shadow_view.rs) — Una retícula lista para dibujar un sprite, con su oscuridad escalada por `fade`, compartida mediante `Rc`, o `None` cuando al final nada lo sombrea (o cuando `fade` es cero).
  - Firma: `pub fn lattice_of(grid: &ShadeGrid, fade: f32) -> Option<Rc<ShadeLattice>> {`
- [`ShadowVolumes::read`](shadow_view.rs) — Lee los volúmenes de `bytes`; un archivo que no puede leer deja a cada entidad con su recorte.
  - Firma: `pub fn read(bytes: &[u8]) -> Self {`
- [`ShadowVolumes::index_of`](shadow_view.rs) — El índice del volumen de la entidad dada, si lo tiene.
  - Firma: `pub fn index_of(&self, source: &str) -> Option<u32> {`
- [`ShadowVolumes::get`](shadow_view.rs) — El volumen en el índice dado.
  - Firma: `pub fn get(&self, index: u32) -> Option<&ShadowVolume> {`
- [`ShadowScene::volume_of`](shadow_view.rs) — El volumen desde el que una entidad proyecta su sombra, cuando su arte lo tiene.
  - Firma: `pub fn volume_of(&self, entity: &Entity) -> Option<u32> {`
- [`ShadowScene::plan_fire_shadows`](shadow_view.rs) — Planea las sombras que `fires` proyectan sobre `casters` este fotograma y envía las nuevas a la tira bajo el atlas.
  - Firma: `pub fn plan_fire_shadows( &mut self, casters: &[crate::lighting::fire_shadow::FireCaster], fires: &[crate::lighting::fire_shadow::FireSource], dt_seconds: f32, ) {`
- [`ShadowScene::collect_fire_shadows`](shadow_view.rs) — Pone en cola las sombras de fuego de este fotograma sobre las casillas del suelo que cubren, cada una al nivel de su columna.
  - Firma: `pub fn collect_fire_shadows( &self, ground_level: impl Fn(i32, i32) -> Option<f64>, projection: ProjectionConfig, out: &mut Vec<SpriteDraw>, ) {`
- [`ShadowScene::casts`](shadow_view.rs) — Si la luz de esta fase proyecta sombras: de noche no, y no se hornea nada.
  - Firma: `pub fn casts(&self) -> bool {`
- [`ShadowScene::stairs_shade`](shadow_view.rs) — La sombra sobre la grada en `cell`.
  - Firma: `pub fn stairs_shade(&self, coord: ChunkCoord, cell: (i32, i32)) -> Option<Rc<ShadeLattice>> {`
- [`ShadowScene::shade_points`](shadow_view.rs) — Cuánto oscurecen ya las sombras horneadas y el propio suelo cada uno de `points`.
  - Firma: `pub fn shade_points(&self, manager: &ChunkManager, points: &[ShadowPoint]) -> Vec<f32> {`

#### Constantes

- [`BAKE_BUDGET_MS`](shadow_view.rs) — Cuánto tiempo puede dedicar un fotograma a hornear sombras.
  - Declaración: `pub const BAKE_BUDGET_MS: f64 = 2.0;`

- [`GROUND_SHADOW_LAYER`](shadow_view.rs) — Las sombras de terreno se dibujan sobre el terreno de su propia columna y bajo cualquier cosa situada sobre él.
  - Declaración: `pub const GROUND_SHADOW_LAYER: i32 = 1;`

- [`FACE_FLOOR`](shadow_view.rs) — Hasta qué profundidad de la cara expuesta de una columna se calcula la sombra, en bloques.
  - Declaración: `pub const FACE_FLOOR: f64 = 10.0;`

- [`ENTITY_SHADE_COLUMNS`](shadow_view.rs) — Esquinas a lo ancho del dibujo de una entidad, y hacia abajo, para las sombras que recibe.
  - Declaración: `pub const ENTITY_SHADE_COLUMNS: u32 = 6;`

- [`ENTITY_SHADE_ROWS`](shadow_view.rs) — Define cuántas filas contiene la banda de sombreado aplicada a entidades.
  - Declaración: `pub const ENTITY_SHADE_ROWS: u32 = 10;`

### `shadow_view_atlas.rs`

#### Funciones y métodos

- [`new`](shadow_view_atlas.rs) — Construye una instancia nueva con los valores iniciales indicados por los parámetros.
  - Firma: `pub fn new() -> Self {`

- [`slot_of`](shadow_view_atlas.rs) — El slot en el que está `coord`, sin contarlo como un uso.
  - Firma: `pub fn slot_of(&self, coord: ChunkCoord) -> Option<usize> {`

- [`touch`](shadow_view_atlas.rs) — El slot en el que está `coord`, contando la petición como el uso más reciente.
  - Firma: `pub fn touch(&mut self, coord: ChunkCoord) -> Option<usize> {`

- [`claim`](shadow_view_atlas.rs) — Asigna a `coord` un slot: el que ya tiene, o uno libre.
  - Firma: `pub fn claim(&mut self, coord: ChunkCoord) -> (usize, Option<ChunkCoord>) {`

- [`release`](shadow_view_atlas.rs) — Libera el slot que `coord` tenga, porque el stream lo ha descartado.
  - Firma: `pub fn release(&mut self, coord: ChunkCoord) {`

- [`slot_origin`](shadow_view_atlas.rs) — Dónde empieza un slot en el atlas, en texels.
  - Firma: `pub fn slot_origin(slot: usize) -> (u32, u32) {`

- [`square_in_slot`](shadow_view_atlas.rs) — El cuadrado de texels de la columna `(x, y)` dentro del slot que aloja su propio chunk.
  - Firma: `pub fn square_in_slot(coord: ChunkCoord, x: i32, y: i32) -> Option<(u32, u32)> {`

- [`atlas_uv`](shadow_view_atlas.rs) — La coordenada de textura de un punto del mapa de un chunk, en `[0, 1]` a lo largo del atlas completo.
  - Firma: `pub fn atlas_uv(slot: usize, texel: (f64, f64)) -> (f32, f32) {`

- [`new`](shadow_view_atlas.rs) — Un atlas vacío.
  - Firma: `pub fn new() -> Self {`

- [`texture`](shadow_view_atlas.rs) — La textura, para entregársela al material de la escena.
  - Firma: `pub fn texture(&self) -> &Texture2D {`

- [`put_rows`](shadow_view_atlas.rs) — Coloca en el slot de `coord` una banda de filas de `map` y devuelve el chunk desalojado de ese slot, si lo hay; el mapa sube por bandas porque un móvil se atasca con una sola subida de 1,5 MB.
  - Firma: `pub fn put_rows(&mut self, coord: ChunkCoord, map: &ShadowMap, from: u32, rows: u32) -> Option<ChunkCoord> {`
- [`put_part`](shadow_view_atlas.rs) — Copia un parche sobre parte del mapa de `coord` en su hueco, y dice si el hueco estaba para recibirlo (y el parche cabe en él).
  - Firma: `pub fn put_part(&mut self, coord: ChunkCoord, copy: &iso::lighting::PatchCopy) -> bool {`

- [`release`](shadow_view_atlas.rs) — Libera el slot de `coord`.
  - Firma: `pub fn release(&mut self, coord: ChunkCoord) {`

- [`touch`](shadow_view_atlas.rs) — Si el mapa de `coord` está en el atlas, contando la petición como un uso.
  - Firma: `pub fn touch(&mut self, coord: ChunkCoord) -> Option<usize> {`

- [`slot_of`](shadow_view_atlas.rs) — En qué slot está el mapa de `coord`, para las coordenadas de textura de sus columnas.
  - Firma: `pub fn slot_of(&self, coord: ChunkCoord) -> Option<usize> {`

- [`holds`](shadow_view_atlas.rs) — Si el mapa de `coord` está en el atlas.
  - Firma: `pub fn holds(&self, coord: ChunkCoord) -> bool {`
- [`fire_uv`](shadow_view_atlas.rs) — La coordenada de textura de un punto del hueco de fuego `slot`, en `[0, 1]` sobre todo el atlas.
  - Firma: `pub fn fire_uv(slot: usize, texel: (f64, f64)) -> (f32, f32) {`
- [`ShadowAtlas::put_fire`](shadow_view_atlas.rs) — Escribe una sombra de `width` por `height` en el hueco de fuego `slot`, en su esquina.
  - Firma: `pub fn put_fire(&mut self, slot: usize, width: u32, height: u32, alpha: &[u8]) -> bool {`

#### Constantes

- [`SLOT_TEXELS`](shadow_view_atlas.rs) — El lado de un slot en texels: las columnas de un chunk más el margen con el que se hornea su mapa.
  - Declaración: `pub const SLOT_TEXELS: u32 = (CHUNK_SIZE + 2 * SHADOW_MAP_MARGIN) as u32 * SHADOW_MAP_PIXELS_PER_TILE;`

- [`SLOTS_ACROSS`](shadow_view_atlas.rs) — Slots a lo ancho del atlas, y a lo alto.
  - Declaración: `pub const SLOTS_ACROSS: u32 = 3;`

- [`SLOT_COUNT`](shadow_view_atlas.rs) — Cuántos chunks retiene el atlas a la vez.
  - Declaración: `pub const SLOT_COUNT: usize = (SLOTS_ACROSS * SLOTS_ACROSS) as usize;`

- [`ATLAS_TEXELS`](shadow_view_atlas.rs) — El lado del atlas en texels.
  - Declaración: `pub const ATLAS_TEXELS: u32 = SLOT_TEXELS * SLOTS_ACROSS;`
- [`FIRE_SLOT_TEXELS`](shadow_view_atlas.rs) — El lado de un hueco de fuego, en texels: la tira bajo los huecos de chunk guarda las sombras.
  - Declaración: `pub const FIRE_SLOT_TEXELS: u32 = 256;`
- [`FIRE_SLOT_COUNT`](shadow_view_atlas.rs) — Cuántas sombras de fuego guarda la tira a la vez.
  - Declaración: `pub const FIRE_SLOT_COUNT: usize = (ATLAS_TEXELS / FIRE_SLOT_TEXELS) as usize;`
- [`ATLAS_HEIGHT`](shadow_view_atlas.rs) — El alto del atlas en texels: los huecos de chunk y la tira de huecos de fuego bajo ellos.
  - Declaración: `pub const ATLAS_HEIGHT: u32 = ATLAS_TEXELS + FIRE_SLOT_TEXELS;`

### `shadow_view_masks.rs`

#### Funciones y métodos


- [`from_image`](shadow_view_masks.rs) — Reduce `image` a cobertura e indexa los frames propios del manifiesto contra ella.
  - Firma: `pub fn from_image(image: &Image, manifest: &AssetManifest) -> Self {`

- [`ink_of`](shadow_view_masks.rs) — Dónde reside el dibujo de `source` alrededor del terreno sobre el que se apoya.
  - Firma: `pub fn ink_of(&self, source: &str) -> Option<InkBox> {`

- [`index_of`](shadow_view_masks.rs) — La silueta del asset en `source`, o `None` si el atlas no tiene ninguna.
  - Firma: `pub fn index_of(&self, source: &str) -> Option<u32> {`

- [`silhouette_of`](shadow_view_masks.rs) — La silueta de `index` como ventana sobre el único plano en el que vive cada máscara, o `None`
  - Firma: `pub fn silhouette_of(&self, index: u32) -> Option<Silhouette<'_>> {`

#### Constantes

- [`MASK_SCALE`](shadow_view_masks.rs) — Cuántos texels del atlas caben en un texel de una máscara, en cada eje.
  - Declaración: `pub const MASK_SCALE: u32 = 4;`


## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `shadow_view.rs`

#### Funciones internas

- [`fade_of`](shadow_view.rs) — Cuánto ha progresado el fade-in de un chunk según los segundos desde que terminó su horneado: smoothstep sobre `PHASE_TRANSITION_SECONDS` (`game::config`), exacto en los extremos.
  - Firma: `fn fade_of(elapsed: f32) -> f32 {`

- [`next_to_bake`](shadow_view.rs) — El chunk que más conviene hornear después.
  - Firma: `fn next_to_bake(&self, manager: &ChunkManager, shown: &[ChunkCoord]) -> Option<ChunkCoord> {`

- [`advance`](shadow_view.rs) — Hace una parte del trabajo en curso e indica si esa fue la última.
  - Firma: `fn advance(&mut self, manager: &ChunkManager) -> bool {`

- [`start`](shadow_view.rs) — Abre un horneado de `coord`, hasta el punto en que hay un mapa sobre el que volcarlo.
  - Firma: `fn start(&mut self, manager: &ChunkManager, coord: ChunkCoord) {`

- [`ground_field`](shadow_view.rs) — Construye el `HeightField` del área muestreando el terreno del manager.
  - Firma: `fn ground_field( manager: &ChunkManager, min_x: i32, min_y: i32, max_x: i32, max_y: i32, ) -> HeightField {`

- [`ground_cover`](shadow_view.rs) — Lee cuáles de las `count` columnas desde `from` tienen algo de cobertura.
  - Firma: `fn ground_cover( &self, manager: &ChunkManager, coord: ChunkCoord, from: usize, count: usize, out: &mut Vec<bool>, ) -> usize {`

- [`casters_of`](shadow_view.rs) — Las entidades del chunk como casters, en las propias medidas del dibujo.
  - Firma: `fn casters_of(&self, manager: &ChunkManager, coord: ChunkCoord) -> Vec<ShadowCaster> {`

- [`casters_for`](shadow_view.rs) — Una entidad como casters: una por celda de su huella, en las propias medidas del dibujo (la celda ancla carga el volumen si lo hay); vacío cuando el atlas no tiene un dibujo medido para ella.
  - Firma: `fn casters_for(&self, entity: &Entity) -> Vec<ShadowCaster> {`

- [`extent_of`](shadow_view.rs) — Dónde se dibuja el dibujo de una entidad alrededor del punto de terreno sobre el que se apoya.
  - Firma: `fn extent_of(&self, entity: &Entity) -> Option<SpriteExtent> {`

- [`shade_entities`](shadow_view.rs) — Las retículas de las entidades propias del chunk en `window`, para aquellas a las que algo sombrea; devuelve cuántas procesó.
  - Firma: `fn shade_entities( &self, manager: &ChunkManager, coord: ChunkCoord, casters: &[ShadowCaster], ground: &HeightField, window: Window, out: &mut HashMap<(i32, i32), ShadeGrid>, ) -> usize {`

- [`walls_of`](shadow_view.rs) — Las caras verticales expuestas del terreno de `coord`, listas para sombrearse por pasos.
  - Firma: `fn walls_of(manager: &ChunkManager, coord: ChunkCoord) -> Vec<TerrainFace> {`

- [`shade_faces`](shadow_view.rs) — La sombra en las caras expuestas en `window`, añadida a `out`; devuelve cuántas procesó.
  - Firma: `fn shade_faces( &self, walls: &[TerrainFace], casters: &[ShadowCaster], ground: &HeightField, window: Window, out: &mut Vec<(TerrainFace, Rc<ShadeLattice>)>, ) -> usize {`

- [`around`](shadow_view.rs) — Los nueve chunks alrededor de `coord`, incluido él mismo, en un orden fijo.
  - Firma: `fn around(coord: ChunkCoord) -> [ChunkCoord; 9] {`

- [`neighbours_loaded`](shadow_view.rs) — Cuáles de los nueve chunks alrededor de `coord` tiene el stream, en un bit cada uno.
  - Firma: `fn neighbours_loaded(manager: &ChunkManager, coord: ChunkCoord) -> u16 {`

- [`fresh_born`](shadow_view.rs) — De qué segundo arranca el reloj de fade de un chunk que acaba de aterrizar: `0.0` mientras un cambio de fase está en rehorneado, `PHASE_TRANSITION_SECONDS` en cualquier otro caso (el chunk aparece con la sombra puesta).
  - Firma: `fn fresh_born(&self) -> f32 {`

- [`phase_changed`](shadow_view.rs) — Abre la ventana de fade tras un cambio de fase real (`set_phase` con otra fase).
  - Firma: `fn phase_changed(&mut self) {`

- [`idle`](shadow_view.rs) — Cierra la ventana de fade: `update` no encontró ningún chunk por hornear ni horneado en curso.
  - Firma: `fn idle(&mut self) {`

#### Tipos internos

- [`Window`](shadow_view.rs) — El tramo del trabajo de un chunk que cubre un paso: `count` elementos a partir de `from`.
  - Declaración: `struct Window {`

- [`PhaseFade`](shadow_view.rs) — Si un cambio de fase todavía debe su fade-in a los horneados frescos; la ventana abre con el cambio de fase y cierra cuando un pase de `update` no encuentra trabajo. No hay fade fuera de un cambio de fase: los chunks que llegan con el stream aterrizan con la sombra puesta.
  - Declaración: `struct PhaseFade {`

#### Constantes internas

- [`GROUND_SHADE_COLUMNS`](shadow_view.rs) — Columnas cuya retícula se lee del mapa en una sola pieza de trabajo.
  - Declaración: `const GROUND_SHADE_COLUMNS: usize = 128;`

- [`ENTITIES_PER_STEP`](shadow_view.rs) — Entidades sombreadas en una sola pieza de trabajo.
  - Declaración: `const ENTITIES_PER_STEP: usize = 16;`

- [`FACES_PER_STEP`](shadow_view.rs) — Caras verticales expuestas sombreadas en una sola pieza de trabajo.
  - Declaración: `const FACES_PER_STEP: usize = 24;`

- [`FACE_SHADE_STEPS`](shadow_view.rs) — Quads a lo ancho de una cara vertical de terreno expuesta, y a lo alto, para la sombra que la cubre.
  - Declaración: `const FACE_SHADE_STEPS: u32 = 3;`

### `shadow_view_atlas.rs`

#### Funciones internas

- [`default`](shadow_view_atlas.rs) — Implementación de `Default`: el atlas de sombras vacío.
  - Firma: `fn default() -> Self {`

### `fire_light.rs` (solo de noche)

Las fogatas dan su brillo en el grado a cualquier hora, pero solo de noche moldean las caras en el shader de escena y proyectan sombras: de día no se ven. Los shaders no recorren las lámparas: leen los mapas de `rendering/fire_map.rs`.

- [`night_share`](fire_light.rs) — Cuánto de noche es el grado: 0 hasta el anochecer, 1 de noche, por la luma del tinte.
- [`at_night`](fire_light.rs) — Las lámparas atenuadas a esa parte; ninguna con 0, así el shader no las recorre.

#### Funciones y métodos

- [`near_view`](fire_light.rs) — Si `point` (píxeles de pantalla) está a `margin` píxeles de una `screen` que empieza en el origen: sobre ella.
  - Firma: `pub fn near_view(point: (f64, f64), screen: (f64, f64), margin: f64) -> bool {`
- [`light_response`](fire_light.rs) — Cuánto se nota una lámpara bajo `grade`: tenue de día, más fuerte de noche, intermedia al atardecer y al alba.
  - Firma: `pub fn light_response(grade: &PhaseGrade) -> f32 {`
- [`flicker`](fire_light.rs) — El parpadeo de un fuego en `time_ms`: dos senos lentos de distinto paso, nunca bajo `0.8` ni sobre `1.0`.
  - Firma: `pub fn flicker(time_ms: f64, phase: f64) -> f32 {`
- [`fire_lights`](fire_light.rs) — Las lámparas de los fuegos de `spots`, la más cercana a `focus` primero y como mucho `most`; las cercanas al borde de `view` se atenúan con `edge_fade`.
  - Firma: `pub fn fire_lights( spots: &[FireSpot], time_ms: f64, projection: ProjectionConfig, response: f32, focus: (f32, f32), view: (f32, f32), most: usize, ) -> Vec<FireLight> {`

#### Constantes

- [`WISP_HEAD`](fire_light.rs) — Bloques sobre los pies del jugador alrededor de los que flota la llama: cerca de su cabeza.
  - Declaración: `pub const WISP_HEAD: f64 = 0.45;`
- [`MAX_FIRE_LIGHTS`](fire_light.rs) — Los fuegos del mundo que entran a la vez en los mapas de luz; ganan los más cercanos. El combate tiene su propio tope.
  - Declaración: `pub const MAX_FIRE_LIGHTS: usize = 8;`
- [`FIRE_RADIUS_TILES`](fire_light.rs) — Hasta dónde llega la luz de una fogata sobre el suelo, en casillas.
  - Declaración: `pub const FIRE_RADIUS_TILES: f32 = 3.2;`
- [`FIRE_LIGHT_HEIGHT`](fire_light.rs) — Bloques sobre las brasas a los que está la luz: el medio de las llamas.
  - Declaración: `pub const FIRE_LIGHT_HEIGHT: f64 = 0.28;`
- [`DAY_RESPONSE`](fire_light.rs) — Cuánto de la luz de un fuego se da de día, frente al `1.0` de la noche.
  - Declaración: `pub const DAY_RESPONSE: f32 = 0.12;`
- [`NIGHT_RESPONSE`](fire_light.rs) — Cuánto de su luz plena da un fuego de noche: lo más fuerte que llega.
  - Declaración: `pub const NIGHT_RESPONSE: f32 = 0.3;`
- [`LIGHT_MARGIN_TILES`](fire_light.rs) — Cuánto más allá de la pantalla cuenta aún un fuego o un árbol para la luz, en casillas: algo más que el radio.
  - Declaración: `pub const LIGHT_MARGIN_TILES: f64 = 9.0;`
- [`LIGHT_FADE_TILES`](fire_light.rs) — Casillas antes de ese margen en que un fuego empieza a aparecer, para que ninguno se encienda a la vista.
  - Declaración: `pub const LIGHT_FADE_TILES: f64 = 4.0;`
- [`edge_fade`](fire_light.rs) — Cuánta luz conserva un fuego en `point`: nada a `margin` fuera de la pantalla, toda `fade` píxeles dentro.
  - Firma: `pub fn edge_fade(point: (f64, f64), screen: (f64, f64), margin: f64, fade: f64) -> f32 {`

### `fire_shadow.rs`

#### Funciones y métodos

- [`FirePatch::cells`](fire_shadow.rs) — Las casillas que cubre y, por cada una, el cuadrado de texels del sello que lee: `(cell, x, y)`.
  - Firma: `pub fn cells(&self) -> Vec<((i32, i32), u32, u32)> {`
- [`FireShadows::plan`](fire_shadow.rs) — Planea los parches de este fotograma para `casters` iluminados por `fires`: los `FIRE_SLOT_COUNT` emisores más cercanos.
  - Firma: `pub fn plan( &mut self, casters: &[FireCaster], fires: &[FireSource], volumes: &ShadowVolumes, metrics: BoxMetrics, dt_seconds: f32, ) -> (Vec<FirePatch>, Vec<SlotWrite>) {`

#### Constantes

- [`FIRE_STAMP_PIXELS_PER_TILE`](fire_shadow.rs) — Texels por casilla de una sombra de fuego: más grueso que los horneados (36), porque la tira es pequeña.
  - Declaración: `pub const FIRE_STAMP_PIXELS_PER_TILE: u32 = 24;`
- [`FIRE_SHADOW_OPACITY`](fire_shadow.rs) — Lo más oscura que llega una sombra de fuego antes de que la escale el brillo del propio fuego.
  - Declaración: `pub const FIRE_SHADOW_OPACITY: f32 = 0.7;`
- [`FIRE_SHADOW_FADE_SECONDS`](fire_shadow.rs) — Segundos que tarda en aparecer la sombra de un fuego cuando su emisor entra en su alcance.
  - Declaración: `pub const FIRE_SHADOW_FADE_SECONDS: f32 = crate::game::config::PHASE_TRANSITION_SECONDS;`
