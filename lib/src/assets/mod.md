# Assets

Este dominio de cliente gestiona el atlas de Macroquad, las hojas de sprites y las órdenes de dibujo que consumen los contratos de `iso::assets`. Traduce datos de contenido del núcleo a recursos y coordenadas que entiende el backend gráfico.

Debe conservar la separación entre manifestos del dominio y recursos cargados del cliente. Las conversiones de UV, medidas de textura y caché de atlas se concentran aquí para no duplicarse en vistas de terreno o entidades.

No redefine la semántica de los assets ni modifica sus manifiestos. Los cambios de contenido se realizan en `iso::assets`.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.


### `sprites.rs`

#### Funciones y métodos

- [`max_texture_size`](sprites.rs) — El lado más largo, en píxeles, de una textura que acepta la GPU en uso.
  - Firma: `pub fn max_texture_size() -> u32 {`

- [`empty_texture`](sprites.rs) — Una textura vacía de `width` por `height` píxeles, filtrada como las de sprites, donde subir las páginas.
  - Firma: `pub fn empty_texture(width: u32, height: u32) -> Texture2D {`

- [`frame`](sprites.rs) — El frame de la pose `pose` en la fila de `facing`, con ambos ajustados a la cuadrícula.
  - Firma: `pub fn frame(&self, facing: usize, pose: usize) -> SpriteFrame {`

- [`rows`](sprites.rs) — En cuántas direcciones está dibujada.
  - Firma: `pub fn rows(&self) -> usize {`
- [`columns`](sprites.rs) — Cuántas poses tiene una fila.
  - Firma: `pub fn columns(&self) -> usize {`

- [`poses`](sprites.rs) — Los nombres que el dibujo da a sus columnas, cuando los nombra (las fases de un salto).
  - Firma: `pub fn poses(&self) -> &[String] {`

- [`new`](sprites.rs) — Construye el acceso sobre las texturas que nombra el manifiesto: las páginas del atlas compartido (con su origen en la textura) y las hojas.
  - Firma: `pub fn new( pages: Vec<Texture2D>, origins: Vec<(u32, u32)>, extra: Vec<(String, Texture2D)>, manifest: &AssetManifest, ) -> Self {`

- [`add_sheets`](sprites.rs) — Incorpora texturas de hoja que `new` dejó fuera; desde entonces se encuentran sus hojas y sprites.
  - Firma: `pub fn add_sheets(&mut self, extra: Vec<(String, Texture2D)>, manifest: &AssetManifest) {`

- [`has_white_patch`](sprites.rs) — Si el atlas incluye [`WHITE_PATCH`]. Sin él las sombras se dibujan igualmente.
  - Firma: `pub fn has_white_patch(&self) -> bool {`

- [`asset`](sprites.rs) — El sprite empaquetado para `source`, o `None` si el atlas no lo tiene.
  - Firma: `pub fn asset(&self, source: &str) -> Option<SpriteAsset> {`

- [`sheet`](sprites.rs) — La hoja de poses en `source`, para las animaciones del jugador.
  - Firma: `pub fn sheet(&self, source: &str) -> Option<&SheetAsset> {`

- [`standing`](sprites.rs) — El frame para algo situado sobre `ground` y el rectángulo en el que dibujarlo.
  - Firma: `pub fn standing( &self, source: &str, ground: ScreenPoint, tile_width: f64, ) -> Option<(SpriteFrame, SpriteLayout)> {`

- [`draw`](sprites.rs) — Dibuja un frame de `texture` en el rectángulo que describe `layout`, multiplicado por `tint`.
  - Firma: `pub fn draw(&self, texture: usize, frame: SpriteFrame, layout: SpriteLayout, tint: Color) {`

- [`draw_band`](sprites.rs) — Dibuja la parte de un frame que cae dentro de `band`.
  - Firma: `pub fn draw_band( &self, texture: usize, frame: SpriteFrame, band: &SpriteBand, shade: Option<&ShadeLattice>, veil: Veil, ) {`

- [`draw_veiled`](sprites.rs) — Dibuja un frame entero en `layout`, multiplicado por `tint` y aclarado por `veil`: el sprite completo tras el que está el jugador. Es una malla de cuatro vértices porque `draw_texture_ex` no deja escribir `normal.w`.
  - Firma: `pub fn draw_veiled( &mut self, texture: usize, frame: SpriteFrame, layout: SpriteLayout, tint: Color, veil: Veil, ) {`

- [`measure_cover`](sprites.rs) — Mide dónde es sólido cada sprite del atlas compartido, a partir de los píxeles RGBA del propio atlas; se llama una vez al arrancar, antes de soltar la imagen.
  - Firma: `pub fn measure_cover(&mut self, width: u32, height: u32, rgba: &[u8]) {`

- [`cover_mask`](sprites.rs) — La `CoverMask` del arte de `source`, si se midió.
  - Firma: `pub fn cover_mask(&self, source: &str) -> Option<&CoverMask> {`

- [`see_through`](sprites.rs) — El mismo dibujo conservando `opacity` de sí: el sprite de una entidad tras la que está el jugador. Solo se aclaran `DrawKind::Sprite` y `DrawKind::Shaded`; cualquier otro tipo vuelve intacto.
  - Firma: `pub fn see_through(mut self, opacity: f32) -> Self {`

- [`tinted_by`](sprites.rs) — El mismo dibujo multiplicado por `tint`: el pelaje de un personaje. Solo lo toman `DrawKind::Sprite` y un `DrawKind::Shaded` entero; cualquier otro tipo vuelve intacto.
  - Firma: `pub fn tinted_by(mut self, tint: Color) -> Self {`
- [`tint_with`](sprites.rs) — Lo mismo en el sitio: tiñe un dibujo ya encolado (lo que estorba una construcción, en rojo).
  - Firma: `pub fn tint_with(&mut self, tint: Color) {`

- [`draw_quad`](sprites.rs) — Dibuja un frame dentro de un cuadrilátero (en sentido horario desde su esquina superior izquierda) como una sola malla, con o sin sombras: así se dibuja el cuerpo del jugador cuando se inclina o bascula, llevándose el arte consigo.
  - Firma: `pub fn draw_quad( &mut self, texture: usize, frame: SpriteFrame, corners: &[(f64, f64); 4], shade: Option<&ShadeLattice>, ) {`
- [`leaning`](sprites.rs) — Encola un sprite dibujado en un cuadrilátero propio en vez de en un rectángulo recto: el jugador inclinado o basculando.
  - Firma: `pub fn leaning( key: DrawKey, texture: usize, frame: SpriteFrame, corners: [(f64, f64); 4], shade: Option<Rc<ShadeLattice>,> ) -> Self {`
- [`draw_shaded`](sprites.rs) — Dibuja un frame como una retícula de quads, con cada esquina oscurecida por las sombras que caen sobre ella.
  - Firma: `pub fn draw_shaded( &mut self, texture: usize, frame: SpriteFrame, layout: SpriteLayout, shade: &ShadeLattice, veil: Veil, ) {`

- [`draw_face_shadow`](sprites.rs) — Dibuja una sombra sobre el quad plano `corners`: una retícula de negro.
  - Firma: `pub fn draw_face_shadow(&mut self, corners: &[(f64, f64); 4], shade: &ShadeLattice, opacity: f32) {`

- [`draw_voxel`](sprites.rs) — Dibuja una partícula: un grumo de arcilla que llena el voxel, con el color corrido de la cara superior a las laterales, como una única malla.
  - Firma: `pub fn draw_voxel(&mut self, faces: &VoxelFaces, colours: &[Color; 3], lit: bool) {`

- [`draw_ground_shadow`](sprites.rs) — Dibuja la sombra horneada en la cara superior de una columna: un quad, sombreado por el atlas de sombras.
  - Firma: `pub fn draw_ground_shadow( &mut self, corners: &[(f64, f64); 4], map_uv: &[(f32, f32); 4], opacity: f32, ) {`

- [`draw_reflection`](sprites.rs) — Dibuja el dibujo de un sprite como lo muestra el agua: el polígono `points` sobre la superficie del agua, cada
  esquina leyendo su `uv`. Un desenfoque real queda aplazado a la fase de render target.
  - Firma: `pub fn draw_reflection( &mut self, texture: usize, frame: SpriteFrame, points: &[(f64, f64)], uv: &[(f64, f64)], colour: Color, ) {`

- [`draw_ground_ellipse`](sprites.rs) — Dibuja las piezas ya recortadas de la sombra elíptica del jugador mediante la misma malla de trabajo reutilizada por el resto de la cola.

- [`on_screen_in`](sprites.rs) — Si `layout` caería en algún punto de `screen`.
  - Firma: `pub fn on_screen_in(layout: SpriteLayout, screen: (f32, f32)) -> bool {`

- [`on_screen`](sprites.rs) — Si `layout` caería en algún punto de la pantalla.
  - Firma: `pub fn on_screen(layout: SpriteLayout) -> bool {`

- [`faded`](sprites.rs) — Construye en una sola pasada la retícula que dibuja `grid`, aplicando `fade` a la oscuridad; se comparte por referencia contada entre los dibujos de una entidad.
  - Firma: `pub fn faded(grid: &ShadeGrid, fade: f32) -> Self {`

- [`from_coverage`](sprites.rs) — Una retícula directamente a partir de valores de cobertura, fila a fila.
  - Firma: `pub fn from_coverage(columns: u32, rows: u32, coverage: Vec<f32>) -> Self {`

- [`whole`](sprites.rs) — Un sprite dibujado completo, que es todo lo situado sobre una única casilla.
  - Firma: `pub fn whole(key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout) -> Self {`

- [`tinted`](sprites.rs) — Un sprite dibujado completo y multiplicado por `tint`: un bloque de terreno en una zona de color.
  - Firma: `pub fn tinted( key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout, tint: Color, ) -> Self {`

- [`band`](sprites.rs) — Una banda de un sprite cuya huella abarca varias casillas.
  - Firma: `pub fn band( key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout, band: Option<SpriteBand>, ) -> Self {`

- [`shaded`](sprites.rs) — Un sprite oscurecido por las sombras que caen sobre él.
  - Firma: `pub fn shaded( key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout, shade: Rc<ShadeLattice>, ) -> Self {`

- [`shaded_band`](sprites.rs) — Una banda de un sprite que abarca varias casillas, oscurecida por las sombras que caen sobre ella.
  - Firma: `pub fn shaded_band( key: DrawKey, texture: usize, frame: SpriteFrame, layout: SpriteLayout, shade: Rc<ShadeLattice>, band: SpriteBand, ) -> Self {`

- [`ground_shadow`](sprites.rs) — La sombra horneada en la cara superior de una columna, leída del atlas de sombras.
  - Firma: `pub fn ground_shadow( key: DrawKey, corners: [(f64, f64); 4], map_uv: [(f32, f32); 4], opacity: f32, ) -> Self {`

- [`reflection`](sprites.rs) — La parte de lo reflejado por el agua que corresponde a una casilla de agua.
  - Firma: `pub fn reflection( key: DrawKey, texture: usize, frame: SpriteFrame, points: Vec<(f64, f64)>, uv: Vec<(f64, f64)>, colour: Color, ) -> Self {`

- [`voxel`](sprites.rs) — Un voxel de una bocanada del polvo del jugador.
  - Firma: `pub fn voxel(key: DrawKey, faces: VoxelFaces, colours: [Color; 3]) -> Self {`

- [`face_shadow`](sprites.rs) — Una sombra sobre una cara vertical expuesta del terreno.
  - Firma: `pub fn face_shadow( key: DrawKey, corners: [(f64, f64); 4], shade: Rc<ShadeLattice>, opacity: f32, ) -> Self {`

- [`ground_ellipse`](sprites.rs) — Una mancha blanda sobre el suelo, con degradado de núcleo a borde y sesgo de pantalla `shear`, recortada a las caras superiores de las casillas en las que puede apoyarse (`clip`); lista vacía de `clip` la pinta entera.
  - Firma: `pub fn ground_ellipse( key: DrawKey, centre: ScreenPoint, width: f64, height: f64, alpha: f32, shear: [[f64; 2]; 2], clip: Vec<[(f64, f64); 4]>, ) -> Self {`

- [`draw_depth`](sprites.rs) — Redibuja la lista ya ordenada como profundidades para la profundidad de campo, con el material de profundidad ligado por quien llama: solo lo sólido y en pie, nunca sombras, reflejos ni sprites vistos a través (X-Ray).
  - Firma: `pub fn draw_depth(atlas: &mut SpriteAtlas, draws: &[SpriteDraw], frame: &DepthFrame) {`

- [`SpriteDraw::on_surface`](sprites.rs) — Marca el draw como bloque de terreno cuya columna acaba en `top` (`Focus::Surface`).
  - Firma: `pub fn on_surface(mut self, top: f64) -> Self {`

- [`Focus`](sprites.rs) — Cómo coloca en profundidad un draw la pasada de profundidad de campo: `Standing` (todo el sprite a la profundidad de su casilla) `Surface { top }` (cara superior leída píxel a píxel) o `Player` (píxeles visibles con radio de desenfoque cero).
  - Declaración: `pub enum Focus { Standing, Player, Surface { top: f64 } }`

- [`draw_sorted`](sprites.rs) — Ordena los sprites encolados de lejos a cerca y los dibuja, con `material` enlazado durante todo el proceso.
  - Firma: `pub fn draw_sorted( atlas: &mut SpriteAtlas, material: Option<&crate::rendering::scene_material::SceneMaterial>, draws: &mut [SpriteDraw], ) {`

`SpriteAtlas` conserva una malla `Mesh` de trabajo. Las funciones de dibujo la vacían y rellenan;
`draw_mesh` de Macroquad copia sus vértices al batch, por lo que la reutilización no cambia el
resultado y evita reservar los vectores de geometría en cada dibujo.

- [`scene_key`](sprites.rs) — Clave de profundidad de algo situado en la casilla cuyo centro es `(x, y)`, a la elevación `elevation`.
  - Firma: `pub fn scene_key(x: f64, y: f64, elevation: f64, layer: i32, tile_height: f64) -> DrawKey {`

- [`ground_key`](sprites.rs) — Clave de profundidad de la superficie de una casilla: el terreno en sí, y lo pintado sobre él.
  - Firma: `pub fn ground_key(x: f64, y: f64, elevation: f64, layer: i32, tile_height: f64) -> DrawKey {`
- [`SpriteAtlas::cover_of_frame`](sprites.rs) — Dónde es sólido el arte dibujado desde `frame`, si se midió.
  - Firma: `pub fn cover_of_frame(&self, frame: SpriteFrame) -> Option<&CoverMask> {`
- [`SpriteAtlas::draw_terrain`](sprites.rs) — Dibuja un cuadro del atlas compartido como bloque de terreno: el mismo cuadrilátero que [`Self::draw`].
  - Firma: `pub fn draw_terrain(&mut self, frame: SpriteFrame, layout: SpriteLayout, tint: Color) {`
- [`SpriteAtlas::set_glow_material`](sprites.rs) — Da al atlas el material con que se dibuja la luz para esconderse tras la escena.
  - Firma: `pub fn set_glow_material(&mut self, material: Option<GlowMaterial>) {`
- [`SpriteAtlas::has_glow_material`](sprites.rs) — Si hay material de brillo con que dibujar luz.
  - Firma: `pub fn has_glow_material(&self) -> bool {`
- [`SpriteAtlas::aim_glow`](sprites.rs) — Apunta el material de brillo al `depth_map` de este fotograma.
  - Firma: `pub fn aim_glow(&mut self, depth_map: &Texture2D, frame: &DepthFrame) -> bool {`
- [`SpriteAtlas::release_glow`](sprites.rs) — Vuelve a dibujar la luz sin más, sobre todo.
  - Firma: `pub fn release_glow(&mut self) {`
- [`SpriteAtlas::draw_glow`](sprites.rs) — Dibuja luz de `colour` sobre `quads`, cada uno un cuadrilátero plano cuyas esquinas llevan su propio alfa.
  - Firma: `pub fn draw_glow(&mut self, quads: &[GlowQuad], colour: Color) {`
  - Antes de dibujar, [`glow_reaches`](sprites.rs) descarta la luz que cae entera fuera de la pantalla y [`weld_glow`](sprites.rs) suelda los quads: cada esquina compartida va una sola vez (busca entre la primera y las últimas `WELD_REACH`) y los triángulos vacíos de los abanicos no se mandan. La imagen es la misma con una cuarta parte de los vértices.
- [`SpriteAtlas::draw_water`](sprites.rs) — Dibuja la cara superior de una celda de agua: el cuadrilátero `corners`, cada esquina con su posición en el mundo.
  - Firma: `pub fn draw_water( &mut self, corners: &[(f64, f64); 4], world: &[(f32, f32); 4], shore: &[f32; 4], ) {`
- [`SpriteAtlas::draw_foam`](sprites.rs) — Dibuja la espuma de la orilla sobre una celda de agua: lo que pinta `draw_water`, pero solo la espuma.
  - Firma: `pub fn draw_foam( &mut self, corners: &[(f64, f64); 4], world: &[(f32, f32); 4], shore: &[f32; 4], ) {`
- [`SpriteAtlas::draw_wall_foam`](sprites.rs) — Dibuja la espuma de una ola que sube por la cara de la orilla.
  - Firma: `pub fn draw_wall_foam(&mut self, corners: &[(f64, f64); 4], along: &[(f32, f32); 4]) {`
- [`SpriteAtlas::draw_silhouette`](sprites.rs) — Dibuja el arte de un sprite como sombra en el suelo: el polígono `points`.
  - Firma: `pub fn draw_silhouette( &mut self, texture: usize, frame: SpriteFrame, points: &[(f64, f64)], uv: &[(f64, f64)], alphas: &[f32], ) {`
- [`SpriteDraw::fade_reflection`](sprites.rs) — Un reflejo dibujado a `share` de su opacidad; cualquier otro dibujo queda como está.
  - Firma: `pub fn fade_reflection(&mut self, share: f32) {`
- [`SpriteDraw::water`](sprites.rs) — La cara superior de una celda de agua, pintada por el shader de la escena sobre `corners`.
  - Firma: `pub fn water( key: DrawKey, corners: [(f64, f64); 4], world: [(f32, f32); 4], shore: [f32; 4], ) -> Self {`
- [`SpriteDraw::foam`](sprites.rs) — La espuma a lo largo de la orilla de una celda de agua, pintada sobre sus reflejos.
  - Firma: `pub fn foam( key: DrawKey, corners: [(f64, f64); 4], world: [(f32, f32); 4], shore: [f32; 4], ) -> Self {`
- [`SpriteDraw::wall_foam`](sprites.rs) — La espuma de una ola en la cara vertical de la orilla, sobre sus reflejos.
  - Firma: `pub fn wall_foam(key: DrawKey, corners: [(f64, f64); 4], along: [(f32, f32); 4]) -> Self {`
- [`SpriteDraw::hidden_by_scene`](sprites.rs) — Este dibujo, si es un brillo, oculto donde la escena dibuja algo delante.
  - Firma: `pub fn hidden_by_scene(mut self, own: Option<SpriteFrame>) -> Self {`
- [`SpriteDraw::lit`](sprites.rs) — Este dibujo, si es un vóxel, sombreado por la luz de la escena en vez de dibujado tal cual: para lo que recibe luz.
  - Firma: `pub fn lit(mut self, strength: f32) -> Self {`
- [`SpriteDraw::cloud`](sprites.rs) — Este dibujo, si es un vóxel, dibujado como una nubecilla en vez de una bola redonda: para humo, vapor, polvo.
  - Firma: `pub fn cloud(mut self) -> Self {`
- [`SpriteDraw::cloud_seeded`](sprites.rs) — La misma nube, de la forma que crece `seed`, para que un hilo de humo no tenga dos bocanadas iguales.
  - Firma: `pub fn cloud_seeded(mut self, seed: u32) -> Self {`
- [`SpriteDraw::silhouette`](sprites.rs) — La parte de una celda de la sombra proyectada de un cuerpo, dibujada con el arte del propio cuerpo.
  - Firma: `pub fn silhouette( key: DrawKey, texture: usize, frame: SpriteFrame, (points, uv, alphas): SilhouetteCorners, ) -> Self {`

#### Constantes

- [`ATLAS_TEXTURE`](sprites.rs) — El atlas compartido, que es la textura de todo lo que no es una hoja de poses del jugador.
  - Declaración: `pub const ATLAS_TEXTURE: usize = 0;`

- [`WHITE_PATCH`](sprites.rs) — El asset que no es más que blanco opaco, para dibujar color plano a partir del atlas compartido.
  - Declaración: `pub const WHITE_PATCH: &str = "/assets/shadow/white.png";`

## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `sprites.rs`

#### Funciones internas

- [`texture`](sprites.rs) — La textura que nombra una orden de dibujo, o el atlas compartido si nombra una que no está cargada.
  - Firma: `fn texture(&self, index: usize) -> &Texture2D {`

- [`draw_polygon`](sprites.rs) — Dibuja el dibujo de `frame` sobre el polígono convexo `points`.
  - Firma: `fn draw_polygon( &self, texture: usize, frame: SpriteFrame, points: &[(f64, f64)], uv: &[(f64, f64)], colour: Color, ) {`

- [`source`](sprites.rs) — Los píxeles del frame en el atlas, con medio texel de margen por cada lado.
  - Firma: `fn source(&self, frame: SpriteFrame) -> Rect {`

- [`faded`](sprites.rs) — La retícula horneada con el `fade` del horneado (smooth para el fade-in tras un horneado; `0.0` levanta toda la retícula a totalmente iluminada y `1.0` conserva las sombras de la rejilla). Construida en una sola pasada, sin copia que escalar.
  - Firma: `pub fn faded(grid: &ShadeGrid, fade: f32) -> Self {`

- [`light_in`](sprites.rs) — La luz `along` a través de la retícula y `down` por ella, ambas en `[0, 1]`.
  - Firma: `fn light_in(&self, along: f32, down: f32) -> f32 {`

- [`light_at`](sprites.rs) — Intensidad de luz del atlas en `column`,`row` (0..1) para el horneado.
  - Firma: `fn light_at(&self, column: u32, row: u32) -> f32 {`

- [`draw_queue`](sprites.rs) — Dibuja `draws` en orden ya ordenado con el atlas y el material.
  - Firma: `fn draw_queue(atlas: &SpriteAtlas, draws: &mut [SpriteDraw]) {`

#### Constantes internas

- [`INSET`](sprites.rs) — Desborde de medio texel para el muestreo del atlas.
  - Declaración: `const INSET: f32 = 0.5;`

## Luz sobre la escena (`DrawKind::Glow`)

- [`SpriteDraw::glow`](sprites.rs) — Luz de un color sobre quads planos (`GlowQuad`: cuatro esquinas y el alfa de cada una), para el pase emisivo. `.hidden_by_scene(own)` la marca para que lo que la escena dibuja delante la tape (salvo el sprite `own`, el del edificio del que sale).
  - Firma: `pub fn glow(key: DrawKey, quads: Vec<GlowQuad>, colour: Color) -> Self {`
- [`hide_behind_scene`](sprites.rs) — Quita la luz de las esquinas de cada glow marcado que cubre una entidad (capa de entidades) que se ordena después de él: usa la máscara de cobertura del atlas (`SpriteAtlas::cover_of_frame`) y la banda del sprite.
  - Firma: `pub fn hide_behind_scene(atlas: &SpriteAtlas, scene: &[SpriteDraw], glows: &mut [SpriteDraw]) {`
