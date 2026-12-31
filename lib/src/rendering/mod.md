# Rendering

Este dominio de cliente contiene materiales y primitivas específicas de Macroquad usados para dibujar la escena y presentar la pasada offscreen. Centraliza los componentes visuales reutilizables que no representan por sí mismos una regla de mundo.

El shader de la escena hace además el dithering de la oclusión del jugador: en la rama de sprites, un vértice con `normal.w > 0` descarta los píxeles cuyo umbral de Bayer 4 × 4 (leído de `gl_FragCoord`) queda por debajo de ese valor. `normal.w` vale 0 en todo lo demás, incluido lo que dibuja `draw_texture_ex`, así que nada cambia para un sprite opaco. `Veil` es quien escribe ese valor.

Los recursos deben tener una propiedad clara y una vida útil controlada por el cliente. Las APIs públicas de este dominio deben expresar conceptos de renderizado y no filtrar decisiones de terreno, entidades o simulación.

No contiene estado persistente del juego ni algoritmos de dominio. Los consumidores le entregan datos ya calculados.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `fire_map.rs`

La luz de los fuegos se calcula una vez por texel de dos mapas pequeños (96 × 96 estirados sobre la pantalla) y no una vez por píxel y por lámpara: los shaders hacen una lectura en vez de recorrer hasta ocho fuegos.

- **Dirección** (`FireAim`, solo de noche): la suma de los vectores hacia cada lámpara, tan largos como fuerte es su luz. `dot(normal, vector)` da lo mismo que sumar las lámparas una a una. El shader de escena aclara con él las caras y tiñe de naranja las que miran al fuego (`FIRE_TINT`); el suelo no se tiñe (ya tiene su mancha) y las hojas de poses, como el jugador, solo un poco (`FIRE_HEAT_SHEET`), porque la llama flotante va siempre con él.
- **Brillo** (`FireGlow`, a cualquier hora con fuegos a la vista): mancha, halo y bloom, cada uno el de la lámpara más fuerte, nunca la suma. El grado lo lee una vez. Como el tinte de noche apaga el rojo, el grado devuelve el calor a los píxeles muy naranjas que caen dentro de la mancha (`ember`).

Las ventanas y puertas encendidas (`PaneLight`) entran en los mismos mapas, pero solo alumbran hacia fuera de su muro (`out`). Lo que tienen delante les da la espalda a la cámara, así que parte de su luz cae desde arriba (`PANE_TOP`, el alfa del mapa de dirección) y se ve en copas y cantos. El suelo no la recibe: su mancha recta la dibuja `effects/windows.rs`. El alfa del mapa de brillo guarda cuánto conserva su color una cara cálida.

Los mapas no guardan color, solo si la luz es **fría**: los rayos de la tormenta (`FireLight::cold`) restan su fuerza del alfa del mapa de dirección (128 es «nada», por encima la luz desde arriba, por debajo la fría) y no suman calor al alfa del de brillo. Con eso los dos shaders eligen entre el naranja del fuego y `BOLT_COLOUR`, sin leer más texturas.

Sin luces no se pinta ni se lee nada (`FireOn`).

- [`FireMap::new`](fire_map.rs) — Dos mapas a oscuras.
- [`FireMap::aim`](fire_map.rs) y [`FireMap::glow`](fire_map.rs) — Las texturas de dirección y de brillo.
- [`FireMap::paint_aim`](fire_map.rs) — Pinta la luz que moldea las caras; sin lámparas no hace nada.
- [`FireMap::paint_glow`](fire_map.rs) — Pinta el brillo; el bloom no depende de la respuesta de la fase.
- [`FIRE_MAP_SIDE`](fire_map.rs) — El lado de los mapas, en texels.
- [`AIM_RANGE`, `WASH_RANGE`, `BLOOM_RANGE`](fire_map.rs) — Cuánto vale un canal lleno; cada shader repite el suyo y un test lo comprueba.

### `scene_material.rs`

#### Funciones y métodos

- [`set_page_uv`](scene_material.rs) — Dice al shader cuánto ocupa una página del atlas como parte de la textura de la que se dibuja.
  - Firma: `pub fn set_page_uv(&self, page: (f32, f32)) {`

- [`load`](scene_material.rs) — Carga el material y lo apunta a `shadow_map`.
  - Firma: `pub fn load(shadow_map: &Texture2D) -> Result<Self, String> {`

- [`bind`](scene_material.rs) — Dibuja todo lo que sigue con este material.
  - Firma: `pub fn bind(&self) {`

- [`release`](scene_material.rs) — Devuelve el dibujado al pipeline propio de Macroquad, para el HUD.
  - Firma: `pub fn release(&self) {`

- [`of`](scene_material.rs) — El `Veil` que deja a un sprite con `opacity` de sí; `dithered` dice si el material de la escena está ligado para descartar los píxeles (rejilla de Bayer en el shader) o si hay que caer a transparencia normal.
  - Firma: `pub fn of(opacity: f32, dithered: bool) -> Self {`

- [`over`](scene_material.rs) — El vértice con el velo puesto: `normal.w` lleva la parte de píxeles a descartar y el alfa del color se multiplica por `alpha`.
  - Firma: `pub fn over(self, mut vertex: Vertex) -> Vertex {`

- [`vertex`](scene_material.rs) — Un vértice de la escena: un punto, de dónde leer la textura vinculada, un color.
  - Firma: `pub fn vertex( position: (f32, f32), uv: (f32, f32), colour: Color, map_uv: (f32, f32), kind: f32, ) -> Vertex {`

El material mezcla los colores con alfa fuente, pero conserva el alfa opaco del render target. Así la composición posterior del target no vuelve a atenuar sprites, sombras ni nubes semitransparentes.
- [`blob_flag`](scene_material.rs) — El `normal.x` de un vértice de grumo con luz de `strength` (limitada a 0..=7): la marca y un octavo.
  - Firma: `pub fn blob_flag(strength: f32) -> f32 {`
- [`blob_weights`](scene_material.rs) — El `(normal.y, normal.z)` de un vértice de grumo con luz que mira a la cara izquierda en `left`.
  - Firma: `pub fn blob_weights(left: f32, right: f32) -> (f32, f32) {`
- [`SceneMaterial::set_light`](scene_material.rs) — Fija la luz con que se sombrean los siguientes dibujos: el `sun`.
  - Firma: `pub fn set_light( &self, (sun, moon): (Vec3, f32), (relief, shade): (f32, Color), (fires, lit): (&FireMap, bool), screen: (f32, f32), ) {`
- [`SceneMaterial::set_time`](scene_material.rs) — Fija cuánto lleva moviéndose el agua, en segundos.
  - Firma: `pub fn set_time(&self, seconds: f32) {`
- [`SceneMaterial::set_wake`](scene_material.rs) — Fija los puntos donde el nadador agita el agua: `(x, y, strength, age)` en celdas del mundo.
  - Firma: `pub fn set_wake(&self, points: &[[f32; 4]; WAKE_POINTS]) {`
- [`SceneMaterial::set_water_plane`](scene_material.rs) — Fija dónde cae el plano del agua en pantalla: el origen del mundo allí y medio ancho y alto de celda.
  - Firma: `pub fn set_water_plane(&self, origin: (f32, f32), half_cell: (f32, f32)) {`
- [`sun_uniform`](scene_material.rs) — El uniforme `Sun` para la dirección hacia el sol: normalizada, y su fuerza.
  - Firma: `pub fn sun_uniform(toward: Vec3) -> Vec4 {`

#### Constantes

- [`SPRITE`](scene_material.rs) — `normal.z` de un vértice dibujado desde la textura vinculada, que es todo sprite.
  - Declaración: `pub const SPRITE: f32 = 0.0;`

- [`SHADOW`](scene_material.rs) — `normal.z` de un vértice cuyo color es la cobertura leída del atlas de sombras. La sombra no se hunde hacia el negro sino hacia el color `Shade` de la fase (`PhaseGrade::shade`, uniform `Shade`).
  - Declaración: `pub const SHADOW: f32 = 1.0;`
- [`UNLIT`](scene_material.rs) — `normal.x` de un vértice de sprite dibujado desde una textura distinta del atlas (una hoja de poses).
  - Declaración: `pub const UNLIT: f32 = 1.0;`
- [`SHEET_NORMALS`](scene_material.rs) — `normal.x` de un vértice de sprite dibujado desde una hoja que lleva su propio mapa de normales en la mitad derecha.
  - Declaración: `pub const SHEET_NORMALS: f32 = 2.0;`
- [`TERRAIN`](scene_material.rs) — `normal.x` de un vértice de un bloque de terreno dibujado desde el atlas compartido.
  - Declaración: `pub const TERRAIN: f32 = 3.0;`
- [`BLOB`](scene_material.rs) — `normal.x` de un vértice de un grumo clay dibujado con luz (una hoja, una gota de agua, una mosca): no tiene mapa.
  - Declaración: `pub const BLOB: f32 = 8.0;`
- [`WATER`](scene_material.rs) — `normal.x` de un vértice de la cara superior de una celda de agua: el shader la pinta entera, desde `uv`.
  - Declaración: `pub const WATER: f32 = 5.0;`
- [`FOAM`](scene_material.rs) — `normal.x` de la espuma que la orilla pone sobre una celda de agua, tras lo que refleja el agua.
  - Declaración: `pub const FOAM: f32 = 6.0;`
- [`WALL_FOAM`](scene_material.rs) — `normal.x` de la espuma que sube por la cara vertical de la orilla en el borde del agua.
  - Declaración: `pub const WALL_FOAM: f32 = 7.0;`
- [`WOBBLE`](scene_material.rs) — Dónde empieza `normal.y` de un vértice de sprite cuando es un reflejo.
  - Declaración: `pub const WOBBLE: f32 = 10.0;`
- [`AMBIENT`](scene_material.rs) — Con qué se ilumina una cara en sombra, como parte de su color.
  - Declaración: `pub const AMBIENT: f32 = 0.375;`

### `grade.rs`

#### Tipos

- [`PhaseGrade`](grade.rs) — Cómo lee una fase en pantalla: el multiplicador sobre la escena, la saturación alrededor de la luma, el levantado de negros, el sol, el relieve y la bruma (`haze`: color del aire, alfa = cuánto se lleva la tierra más lejana).
  - Declaración: `pub struct PhaseGrade { pub tint: Color, pub saturation: f32, pub lift: Color, pub sun: Vec3, pub relief: f32, pub haze: Color }`

- [`GradeTransition`](grade.rs) — El crossfade entre el grado presentado y el que la escena pide tras un cambio de fase; se avanza con el tiempo de frame.
  - Declaración: `pub struct GradeTransition { current: PhaseGrade, from: PhaseGrade, to: PhaseGrade, elapsed: f32 }`

- [`GradeMaterial`](grade.rs) — El material de presentación: una pasada a pantalla completa que aplica el grado y la profundidad de campo al componer la escena offscreen.
  - Declaración: `pub struct GradeMaterial { material: Material }`

#### Funciones y métodos

- [`grade_for`](grade.rs) — El grado con el que presenta una fase horneada.
  - Firma: `pub fn grade_for(phase: BakePhase) -> PhaseGrade {`

- [`lerp_grade`](grade.rs) — La mezcla canal a canal entre dos grados a `t` del crossfade, acotada a `[0, 1]`.
  - Firma: `pub fn lerp_grade(from: PhaseGrade, to: PhaseGrade, t: f32) -> PhaseGrade {`

- [`GradeTransition::new`](grade.rs) — Una transición asentada que presenta `grade`.
  - Firma: `pub fn new(grade: PhaseGrade) -> Self {`

- [`GradeTransition::set_target`](grade.rs) — Apunta la transición a `grade`; re-seleccionar el grado deseado no reinicia nada, y un cambio a mitad parte de lo que se ve.
  - Firma: `pub fn set_target(&mut self, grade: PhaseGrade) {`

- [`GradeTransition::advance`](grade.rs) — Avanza el crossfade `dt` segundos y devuelve el grado a presentar.
  - Firma: `pub fn advance(&mut self, dt: f32) -> PhaseGrade {`

- [`GradeMaterial::load`](grade.rs) — Carga el material; falla igual que el de la escena cuando el contexto no tiene OpenGL.
  - Firma: `pub fn load() -> Result<Self, String> {`

- [`GradeMaterial::bind`](grade.rs) — Aplica los uniforms de grado y de profundidad de campo (escala de un texel del target, mapa de profundidad y foco en los pies del jugador) y dibuja lo que sigue con este material.
  - Firma: `pub fn bind(&self, grade: &PhaseGrade, texel_size: Vec2, depth: &Texture2D, focus: f32) {`

- [`AILMENT_GLSL`](ailment_lens.rs), [`AILS`](ailment_lens.rs) — Lo que el jugador siente por sus estados, en la misma pasada: el mareo ondula la vista y la dobla (`ailSway`, `ailGhost`), el veneno verdea los bordes con un latido y la quemadura los enciende (`ailTone`). `Ails` lleva quemadura, veneno, mareo (0 a 1) y los segundos de su reloj; toda onda cabe entera en la vuelta del reloj. Sin estados no cuesta ninguna muestra de más. No es sacudida de cámara.

- [`GradeMaterial::release`](grade.rs) — Devuelve el dibujado al pipeline propio de Macroquad, para la interfaz.
  - Firma: `pub fn release(&self) {`

#### Constantes

- [`HAZE_START`](grade.rs) — Cuánto por detrás de los pies del jugador (parte del alto de pantalla, en el mapa de profundidad) empieza la bruma: 0,1.
  - Declaración: `pub const HAZE_START: f32 = 0.1;`

- [`HAZE_RAMP`](grade.rs) — Cuánto más atrás tarda la bruma en llegar a toda la fuerza de su fase: 0,5.
  - Declaración: `pub const HAZE_RAMP: f32 = 0.5;`

- [`DAWN_GRADE`](grade.rs) — Amanecer: el sol cálido y bajo; tiñe hacia dorado.
  - Declaración: `pub const DAWN_GRADE: PhaseGrade = PhaseGrade {`

- [`DAY_GRADE`](grade.rs) — Día: la escena sin tocar (identidad).
  - Declaración: `pub const DAY_GRADE: PhaseGrade = PhaseGrade {`

- [`SUNSET_GRADE`](grade.rs) — Atardecer: la hora ámbar, más saturada que el amanecer.
  - Declaración: `pub const SUNSET_GRADE: PhaseGrade = PhaseGrade {`

- [`NIGHT_GRADE`](grade.rs) — Noche: la escena fría, desaturada y con los negros levantados; con `Moon` (la parte de noche del grado) las sombras viran a índigo, lo iluminado a lavanda y el shader de escena añade un borde de luna tenue a lo que mira arriba y atrás.
  - Declaración: `pub const NIGHT_GRADE: PhaseGrade = PhaseGrade {`

El material escribe alfa opaco y se pinta con reemplazo (sin blend), de modo que la pasada de grado nunca deja el framebuffer semitransparente ni se amalgama con el contenido anterior. En esa misma pasada aplica la profundidad de campo (ver `depth_of_field.rs`): el radio del bokeh de disco (ver `lens.rs`) sale de la profundidad isométrica de cada píxel, no de su altura en pantalla; después vienen el tono de lente y el viñeteado. El tamaño real del render target se entrega como uniform para que el radio sea estable en píxeles al redimensionar. El cambio de fase no corta el mundo de golpe: el bucle presenta el grado a través de `GradeTransition`, que interpola tinte, saturación y negros con suavizado (smoothstep) durante `PHASE_TRANSITION_SECONDS` (`game::config`), partiendo de lo que hay en pantalla si se cambia a mitad.

**Sombras de color** (Tunic como referencia, Alex 2026-12-20): cada `PhaseGrade` trae `shade`. Su rgb es el color oscuro hacia el que se mezclan las sombras arrojadas (horneadas, de volumen, del jugador y de nubes: todo lo que pinta la rama `SHADOW` del shader de escena), en vez de negro: azul profundo de día, violeta al amanecer y al ocaso, índigo casi negro de noche. Su alfa es cuánto del tono de ese color toma una cara a la que no le da el sol (`light_by`: `colour *= mix(1, Shade.rgb / luma, Shade.a·(1 − sol))`, conservando el brillo): 0,12–0,14 de día, 0 de noche, donde ya manda la luna. Es un toque, no luz hemisférica (rechazada en el PR #155): no cambia cuánta luz recibe una cara, solo su tono.

**Bruma por distancia** (Tunic como referencia, Alex 2026-12-20): en la misma pasada, tras el tinte y antes de sumar los fuegos, `graded = mix(graded, Haze.rgb, hazeShare(uv)·Haze.a)`. `hazeShare` lee el mismo mapa de profundidad que el DoF y sube con `smoothstep(HAZE_START, HAZE_START + HAZE_RAMP, HazeFocus − profundidad)`. `HazeFocus` (`DepthFrame::haze_focus`) es la profundidad de los pies exactos del jugador, no la de su columna redondeada como el foco del DoF: si no, la bruma salta una casilla de golpe al cruzar cada una y parpadea al caminar (lo vio Alex en iPhone): solo lo que queda detrás del jugador (arriba en pantalla) se funde con el aire; lo de delante y su entorno quedan limpios. Cada fase trae su aire (`haze`): azul claro de día, dorado por la tarde, ámbar al ocaso, índigo oscuro de noche; fuerza 0,26–0,36, nunca tapa la tierra. Se interpola con el resto del grado al cambiar de fase. Los fuegos se suman después, así que una llama lejana no se apaga en la bruma.
- [`MORNING_GRADE`](grade.rs) — Mañana: la luz aún cálida pero ya limpia, entre el alba y el mediodía.
  - Declaración: `pub const MORNING_GRADE: PhaseGrade = PhaseGrade;`
- [`AFTERNOON_GRADE`](grade.rs) — Tarde: luz dorada, entre el mediodía y el atardecer.
  - Declaración: `pub const AFTERNOON_GRADE: PhaseGrade = PhaseGrade;`
- [`DUSK_GRADE`](grade.rs) — Crepúsculo: la hora azul, luz violeta fría con los negros empezando a levantarse.
  - Declaración: `pub const DUSK_GRADE: PhaseGrade = PhaseGrade;`

### `depth_of_field.rs`

La profundidad de campo desenfoca por **profundidad isométrica** (`x + y` del mundo, la misma coordenada que ordena el dibujo) y no por la altura en pantalla: la copa de un árbol alto o el tejado de una torre quedan exactamente tan nítidos como su base. Tras dibujar la escena, el bucle redibuja la lista ya ordenada en un mapa de profundidad a la mitad de resolución por eje que la escena (`DEPTH_MAP_SCALE`, el desenfoque lo lee por coordenadas de textura; `DepthTarget`, `DepthMaterial`, `sprites::draw_depth`): cada draw lleva un `DepthStamp` en el color (dos cotas de 16 bits) y en `normal.x` (la elevación), y el fragmento escribe `clamp((y + lift) / alto, least, most)` en dos bytes, con prueba de alfa a 0,5. Un sprite en pie (`Focus::Standing`) tiene las dos cotas iguales, la de su casilla; las bandas de una entidad de varias casillas (`Focus::Spanning`, que pone `game::scene::read_as_one`) comparten la profundidad media de sus bandas, así la bruma y el desenfoque no dibujan una línea en cada corte de un tejado o una pared; la cara superior de una columna de terreno (`Focus::Surface`) se lee píxel a píxel entre la esquina lejana y la cercana de su casilla, así el suelo plano sigue siendo un degradado continuo y las caras laterales toman la esquina cercana. Las profundidades se miden como la altura en pantalla que tendría el suelo al nivel de la cámara (`DepthFrame`), así que un campo llano al nivel de la cámara lee igual que antes. El foco del entorno cae en la columna redondeada del jugador (`get_player_column`). El cuerpo y el jetpack usan `Focus::Player`: el sello transporta la marca en `normal.y` y el mapa la escribe en alfa para cada píxel visible del sprite, incluidos sus bordes semitransparentes. La composición asigna radio cero a esos píxeles y les aplica el grado de color y el viñeteado de la escena. No entran sombras, reflejos, la elipse del jugador ni lo que el jugador ve a través (X-Ray); lo que no se dibuja (el vacío) cae a la altura en pantalla. El grado lee el mapa y aplica tres zonas, con Tunic como referencia (Alex, 2026-12-20: tilt-shift de maqueta más marcado): banda focal centrada en los pies del jugador (`FOCAL_HALF_HEIGHT` 0,06, banda del 12 % del alto) con CoC 0, rampa larga `smoothstep` de `TRANSITION_HEIGHT` 0,34 y meseta con radio `max_blur_radius(alto)` = `MAX_BLUR_SHARE` 0,022 del alto del target (17,6 px a 800; Alex, 2026-12-31: radio aún mayor), nunca menos de `MIN_MAX_BLUR_PX` 9, así se ve igual en móvil que en monitor. El desenfoque en sí es el bokeh de disco de `lens.rs`. La parte GPU se comprueba con `armada-visual-check`; la aritmética de los dos shaders tiene su espejo en CPU en `depth_of_field.test.rs`.

#### Tipos

- [`DepthFrame`](depth_of_field.rs) — Lo que la proyección del fotograma dice de la profundidad: dónde cae el suelo del nivel de la cámara y dónde está el foco.
  - Declaración: `pub struct DepthFrame { ground_origin, elevation_step, level, tile_height, height, focus }`

- [`DepthStamp`](depth_of_field.rs) — La profundidad que escribe un draw: `least`, `most`, `lift` y la marca de nitidez.
  - Declaración: `pub struct DepthStamp { pub least: f32, pub most: f32, pub lift: f32, sharp: bool }`

- [`DepthMaterial`](depth_of_field.rs) — El material de la pasada de profundidad.
  - Declaración: `pub struct DepthMaterial { material: Material }`

- [`DepthTarget`](depth_of_field.rs) — El mapa que lee el grado, a la misma resolución que la escena.
  - Declaración: `pub struct DepthTarget { target: RenderTarget, size: (u32, u32) }`

#### Funciones y métodos

- [`encode_depth`](depth_of_field.rs) — Empaqueta una profundidad en dos bytes (alto primero), acotada al rango del mapa.
  - Firma: `pub fn encode_depth(depth: f32) -> [u8; 2] {`

- [`DepthFrame::new`](depth_of_field.rs) — El marco de profundidad de `projection` al nivel de cámara `level`, enfocado en la columna redondeada del jugador (`feet` = los pies como proyecta `player_feet`, esperada como `rp + 0,5`; `get_player_column(feet - 0,5)`), igual que ordena `scene_key`.
  - Firma: `pub fn new(projection: ProjectionConfig, level: f64, height: f32, feet: GridPoint) -> Self {`

- [`DepthFrame::focus`](depth_of_field.rs) — La profundidad de la columna redondeada del jugador, centro de la banda focal.
  - Firma: `pub fn focus(&self) -> f32 {`

- [`DepthFrame::height`](depth_of_field.rs) — El alto de pantalla en píxeles del que las profundidades son fracción.
  - Firma: `pub fn height(&self) -> f32 {`

- [`DepthFrame::stamp`](depth_of_field.rs) — Dónde cae en profundidad un draw ordenado por `key`, leído como dice `focus`.
  - Firma: `pub fn stamp(&self, key: DrawKey, focus: Focus) -> DepthStamp {`

- [`DepthStamp::over`](depth_of_field.rs) — Pone el sello sobre un vértice: las dos cotas en el color, la elevación en `normal.x` y la marca de nitidez en `normal.y`.
  - Firma: `pub fn over(&self, vertex: &mut Vertex) {`

- [`DepthMaterial::load`](depth_of_field.rs) — Carga el material; falla como el de la escena sin OpenGL, y entonces el desenfoque sigue la altura en pantalla.
  - Firma: `pub fn load() -> Result<Self, String> {`

- [`DepthTarget::new`](depth_of_field.rs) — Reserva el mapa para un framebuffer de `width` por `height`.
  - Firma: `pub fn new(width: f32, height: f32) -> Self {`

- [`DepthTarget::resize`](depth_of_field.rs) — Solo vuelve a reservar al cambiar el tamaño.
  - Firma: `pub fn resize(&mut self, width: f32, height: f32) {`

- [`DepthTarget::texture`](depth_of_field.rs) — El mapa, para que el grado lo muestree.
  - Firma: `pub fn texture(&self) -> &Texture2D {`

- [`DepthTarget::begin`](depth_of_field.rs) — Limpia el mapa («nada dibujado») y dirige lo que sigue a él con el material, en píxeles de la escena.
  - Firma: `pub fn begin(&self, material: &DepthMaterial, frame: &DepthFrame) {`

- [`DepthTarget::end`](depth_of_field.rs) — Devuelve el dibujado al pipeline de Macroquad.
  - Firma: `pub fn end(&self) {`
- [`max_blur_radius`](depth_of_field.rs) — El radio de desenfoque pleno, en píxeles, para un objetivo de escena de `height` píxeles de alto.
  - Firma: `pub fn max_blur_radius(height: f32) -> f32 {`
- [`DepthFrame::haze_focus`](depth_of_field.rs) — La profundidad exacta de los pies del jugador, sin redondear a columna: la bruma se mide desde ella.
  - Firma: `pub fn haze_focus(&self) -> f32 {`
- [`DepthFrame::tolerance`](depth_of_field.rs) — Cuánto más cerca que un píxel puede leer el mapa de profundidad antes de que la luz sobre él cuente como cubierta: un quinto.
  - Firma: `pub fn tolerance(&self) -> f32 {`

#### Constantes

- [`DEPTH_MIN`](depth_of_field.rs) — La profundidad más baja del mapa, como fracción del alto desde arriba.
  - Declaración: `pub const DEPTH_MIN: f32 = -1.0;`

- [`DEPTH_SPAN`](depth_of_field.rs) — Cuánta profundidad abarca el mapa sobre `DEPTH_MIN` (pies muy por debajo de la pantalla siguen contando).
  - Declaración: `pub const DEPTH_SPAN: f32 = 3.0;`

- [`FOCAL_HALF_HEIGHT`](depth_of_field.rs) — Media altura de la banda focal nítida (CoC 0).
  - Declaración: `pub const FOCAL_HALF_HEIGHT: f32 = 0.10;`

- [`TRANSITION_HEIGHT`](depth_of_field.rs) — Lo que tarda el desenfoque en llegar a su radio completo tras la banda.
  - Declaración: `pub const TRANSITION_HEIGHT: f32 = 0.20;`


- [`DEPTH_MAP`](depth_of_field.rs) — El nombre del sampler del mapa en el grado.
  - Declaración: `pub const DEPTH_MAP: &str = "DepthMap";`

- [`GRADE_DEPTH_GLSL`](depth_of_field.rs) — El GLSL que incluye el grado: lee el mapa (`sceneDepth`) y lo convierte en radio (`blurRadius`).
  - Declaración: `pub const GRADE_DEPTH_GLSL: &str = r#"`

- [`DEPTH_FRAGMENT`](depth_of_field.rs) — El fragmento de la pasada de profundidad: prueba de alfa y profundidad en dos bytes.
  - Declaración: `pub const DEPTH_FRAGMENT: &str = r#"#version 100`
- [`MAX_BLUR_SHARE`](depth_of_field.rs) — El radio de desenfoque pleno como parte del alto del objetivo de escena.
  - Declaración: `pub const MAX_BLUR_SHARE: f32 = 0.022;`
- [`MIN_MAX_BLUR_PX`](depth_of_field.rs) — El radio de desenfoque pleno nunca baja de estos píxeles, en una pantalla baja.
  - Declaración: `pub const MIN_MAX_BLUR_PX: f32 = 9.0;`
- [`DEPTH_MAP_SCALE`](depth_of_field.rs) — El tamaño del mapa de profundidad como parte del de la escena, en cada eje: el desenfoque lo lee por coordenadas de textura.
  - Declaración: `pub const DEPTH_MAP_SCALE: f32 = 0.5;`

### `lens.rs`

La lente del aspecto de maqueta, incluida en el fragmento de presentación. **Bokeh de disco**: `BOKEH_TAPS` (24) muestras en espiral de Vogel, giradas por píxel con ruido de gradiente entrelazado (`BOKEH_TURN_GLSL`, `bokehTurn`) para que con radios grandes las muestras se fundan en un desenfoque liso en vez de verse como copias de la escena; (ángulo áureo, radios de área igual `√((i + ½)/n)`) desenrolladas desde `vogel_offsets`, escaladas por el radio del CoC; cada muestra pesa `1 + BOKEH_HIGHLIGHT·luma⁴`, así los brillos conservan su disco y las esquinas de los bloques desenfocados se redondean como arcilla en vez de lavarse (el filtro anterior de 9 muestras en cruz dejaba fantasmas en rejilla). Con radio < 0,05 px se lee una sola muestra. Con `focus = 1 − radio/máx`, **tono**: saturación `+SCENE_SATURATION + FOCUS_SATURATION·focus` (0 % en toda la escena, +2 % en foco) antes del grado de fase; la lente no toca el contraste (se quitó a petición). **Viñeteado**: `1 − VIGNETTE_STRENGTH·smoothstep(VIGNETTE_START, 1, d)` con `d` 0 en el centro y 1 en la esquina (−14 % en las esquinas), multiplicado con el `Tint`. El cliente no tiene pase de SSAO ni dibuja `contact_shadow`: la oscuridad entre bloques viene horneada del render clay de Blender, y en pantalla no se refuerza (el micro-contraste se probó y se quitó: dentaba las siluetas). La aritmética tiene su espejo en `lens.test.rs`.

#### Funciones y métodos

- [`vogel_offsets`](lens.rs) — Las `count` muestras de una espiral de Vogel sobre el disco unidad.
  - Firma: `pub fn vogel_offsets(count: usize) -> Vec<(f32, f32)> {`

- [`glsl_float`](lens.rs) — `value` escrito como literal float de GLSL.
  - Firma: `pub fn glsl_float(value: f32) -> String {`

- [`lens_glsl`](lens.rs) — El GLSL que incluye la presentación: `bokeh`, `lensTone` y `vignette`, con las constantes como literales.
  - Firma: `pub fn lens_glsl() -> String {`
- [`glow_lens_glsl`](lens.rs) — El GLSL que desenfoca el mapa de brillo con el mismo disco que la escena: `glowBokeh`, la media simple de las muestras.
  - Firma: `pub fn glow_lens_glsl() -> String {`

#### Constantes

- [`BOKEH_TAPS`](lens.rs) — Cuántas muestras lee el disco del bokeh.
  - Declaración: `pub const BOKEH_TAPS: usize = 16;`

- [`GOLDEN_ANGLE`](lens.rs) — El giro entre muestras consecutivas de Vogel, `π(3 − √5)`.
  - Declaración: `pub const GOLDEN_ANGLE: f32 = 2.399_963;`

- [`BOKEH_HIGHLIGHT`](lens.rs) — Cuánto más pesa en el bokeh una muestra blanca que una negra.
  - Declaración: `pub const BOKEH_HIGHLIGHT: f32 = 2.0;`

- [`SCENE_SATURATION`](lens.rs) — Saturación añadida en toda la escena.
  - Declaración: `pub const SCENE_SATURATION: f32 = 0.0;`

- [`FOCUS_SATURATION`](lens.rs) — Saturación añadida encima donde la escena está nítida.
  - Declaración: `pub const FOCUS_SATURATION: f32 = 0.02;`


- [`VIGNETTE_START`](lens.rs) — A qué distancia del centro (0) a la esquina (1) empieza el viñeteado.
  - Declaración: `pub const VIGNETTE_START: f32 = 0.55;`

- [`VIGNETTE_STRENGTH`](lens.rs) — Cuánto oscurece el viñeteado las esquinas.
  - Declaración: `pub const VIGNETTE_STRENGTH: f32 = 0.14;`
- [`BOKEH_TURN_GLSL`](lens.rs) — El GLSL del giro que cada píxel da a la espiral del bokeh: ruido de gradiente entrelazado.
  - Declaración: `pub const BOKEH_TURN_GLSL: &str = r#" mat2 bokehTurn();`

### `render_target.rs`

#### Funciones y métodos

- [`render_target_size`](render_target.rs) — Convierte el tamaño del framebuffer en dimensiones enteras válidas para una textura, redondeando hacia arriba y evitando cero o valores no finitos.
  - Firma: `pub fn render_target_size(width: f32, height: f32) -> (u32, u32) {`

- [`SceneTarget::new`](render_target.rs) — Reserva el target de la escena con filtro nearest para el tamaño del framebuffer inicial.
  - Firma: `pub fn new(width: f32, height: f32) -> Self {`

- [`SceneTarget::resize`](render_target.rs) — Solo vuelve a reservar el target cuando cambian sus dimensiones de textura.
  - Firma: `pub fn resize(&mut self, width: f32, height: f32) -> bool {`

- [`SceneTarget::begin`](render_target.rs) — Dirige el dibujo de escena al target offscreen conservando el sistema de coordenadas en píxeles del framebuffer.
  - Firma: `pub fn begin(&self) {`

- [`SceneTarget::present`](render_target.rs) — Vuelve al framebuffer, invierte verticalmente la textura offscreen y compone la escena ya terminada, aplicando el grado y la profundidad de campo (mapa `depth`, foco `focus`) con el material de presentación cuando está disponible.
  - Firma: `pub fn present( &self, material: Option<&GradeMaterial>, grade: &PhaseGrade, (depth, focus): (&Texture2D, f32), ) {`

## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `grade.rs`

#### Constantes internas

- [`VERTEX`](grade.rs) — Vértice GLSL (`#version 100`) del shader de grado/material.
  - Declaración: `const VERTEX: &str = r#"#version 100 attribute vec3 position;`

- [`FRAGMENT_HEAD`](grade.rs) — Cabecera del fragmento de presentación: precisión, `uv` y los uniforms del grado.
  - Declaración: `const FRAGMENT_HEAD: &str = r#"#version 100 #ifdef GL_FRAGMENT_PRECISION_HIGH`

- [`FRAGMENT_BODY`](grade.rs) — Cuerpo del fragmento: desenfoca con el radio de `blurRadius`, escala por `Tint`, desplaza saturación alrededor de la luma Rec. 601 y añade `Lift`.
  - Declaración: `const FRAGMENT_BODY: &str = r#"`

- [`fragment`](grade.rs) — El fragmento completo: cabecera, `GRADE_DEPTH_GLSL` y cuerpo.
  - Firma: `fn fragment() -> String {`

- [`grade_pipeline`](grade.rs) — La tubería del grado: reemplazo opaco (sin blend) para que la pasada nunca amalgame con el contenido anterior del framebuffer.
  - Firma: `fn grade_pipeline() -> PipelineParams {`

### `scene_material.rs`

#### Constantes internas

- [`SHADOW_MAP`](scene_material.rs) — El nombre que el shader da al atlas de sombras. `Texture` y `_ScreenTexture` son de Macroquad.
  - Declaración: `const SHADOW_MAP: &str = "ShadowMap";`

- [`VERTEX`](scene_material.rs) — Vértice GLSL (`#version 100`) del shader de grado/material.
  - Declaración: `const VERTEX: &str = r#"#version 100 attribute vec3 position;`

- [`FRAGMENT`](scene_material.rs) — Fragmento GLSL (`#version 100`) del shader de material.
  - Declaración: `const FRAGMENT: &str = r#"#version 100 #ifdef GL_FRAGMENT_PRECISION_HIGH precision highp float;`

### `backdrop.rs`

- `fade(blur, open, frame_ms)` — Los píxeles de desenfoque tras un menú abierto en este fotograma: sube hasta `MENU_BLUR_PX` mientras hay un menú abierto (tienda, mochila) y baja a cero al cerrarse. La pasada de presentación lo aplica a toda la escena (`MenuBlur` en `grade.rs`).

- `glow_material`: material de la luz de noche (ventanas y puertas); compara la profundidad de cada píxel con el mapa de la profundidad de campo y descarta lo que queda detrás de terreno o entidades. Sin material o sin mapa, `hide_behind_scene` lo oculta por esquinas.

#### Funciones y métodos

- [`fade`](backdrop.rs) — El desenfoque de `blur` píxeles de ancho un fotograma de `frame_ms` después.
  - Firma: `pub fn fade(blur: f32, open: bool, frame_ms: f64) -> f32 {`

#### Constantes

- [`MENU_BLUR_PX`](backdrop.rs) — El desenfoque, en píxeles del objetivo de escena, con un menú del todo abierto.
  - Declaración: `pub const MENU_BLUR_PX: f32 = 7.0;`
- [`FADE_MS`](backdrop.rs) — Milisegundos que tarda el desenfoque en pasar de nítido a pleno (y de vuelta).
  - Declaración: `pub const FADE_MS: f32 = 180.0;`

## Luz de ventanas y puertas con desenfoque (`glow_material.rs`)

La luz de noche de ventanas y puertas (`DrawKind::Glow`) ya no se dibuja directamente sobre la pantalla: `GlowTarget` es un target propio, limpio donde no hay luz, que guarda luz premultiplicada y su cobertura. `GlowMaterial` la dibuja ahí comparando la profundidad de cada píxel con el mapa de la profundidad de campo (lo que está delante la oculta). El grado (`GlowMap`, `GlowOn`, `glow_lens_glsl`) la desenfoca con el mismo disco que la escena y la pone encima de lo graduado, así un panel fuera de foco se ve tan suave como el muro. Chispas y demás emisivos que no son `Glow` siguen dibujándose sobre la pantalla después del grado. Sin material o sin mapa de profundidad, los glows van directo a la pantalla como antes.

## Checks con contexto OpenGL real (`gpu_check.rs`, solo en tests)

`gpu_check::run_suite` ejecuta checks que dibujan de verdad (compilar los shaders, pintar un `SceneTarget`, presentar con el grado) dentro de `cargo test`. Macroquad abre una sola ventana por proceso, así que el test se vuelve a lanzar a sí mismo como proceso hijo (`ARMADA_GPU_SUITE`), que abre la ventana y corre todos los checks; el padre exige que termine bien. Sin `DISPLAY` se salta; con `ARMADA_GPU_REQUIRED=1` (lo pone el CI) falla en su lugar. En local: `xvfb-run -a cargo test`; en CI, Mesa (llvmpipe) + Xvfb, también bajo `cargo llvm-cov`, así que este código de dibujo cuenta en la cobertura. Para un check nuevo basta una `fn()` más en la lista de `gpu_check.test.rs`.

Los checks de `gpu_check.test.rs` también juegan escenas de `lib/scenes/` enteras con `app::run_scene` (jugador, tienda, herrería, mochila, minimapa, editor, espacio): recorren el frame loop, la UI y los menús con GL real, y eso es lo que sube la cobertura de `game/`, `ui/`, `maker/` y `space/`. Para cubrir una pantalla nueva, añade su escena a la lista.

### `glow_material.rs`

#### Funciones y métodos

- [`span_of`](glow_material.rs) — Lo que lleva un vértice de brillo en `normal.xyz` para el shader: la menor y la mayor profundidad que puede tapar la luz.
  - Firma: `pub fn span_of(stamp: DepthStamp, flat: bool) -> Vec3 {`
- [`GlowMaterial::load`](glow_material.rs) — Carga el material; falla como el de la escena cuando el contexto no tiene OpenGL.
  - Firma: `pub fn load() -> Result<Self, String> {`
- [`GlowMaterial::aim`](glow_material.rs) — Apunta el material al `depth_map` del fotograma para el que se hizo `frame`.
  - Firma: `pub fn aim(&self, depth_map: &Texture2D, frame: &DepthFrame) {`
- [`GlowMaterial::bind`](glow_material.rs) — Dibuja las mallas siguientes con el material.
  - Firma: `pub fn bind(&self) {`
- [`GlowMaterial::release`](glow_material.rs) — Devuelve el dibujo a la tubería propia de Macroquad.
  - Firma: `pub fn release(&self) {`
- [`GlowTarget::new`](glow_material.rs) — Reserva el objetivo para un framebuffer de `width` por `height` píxeles.
  - Firma: `pub fn new(width: f32, height: f32) -> Self {`
- [`GlowTarget::resize`](glow_material.rs) — Reasigna solo si el tamaño del framebuffer cambió.
  - Firma: `pub fn resize(&mut self, width: f32, height: f32) {`
- [`GlowTarget::texture`](glow_material.rs) — La luz, para que la muestree el grado.
  - Firma: `pub fn texture(&self) -> &Texture2D {`
- [`GlowTarget::begin`](glow_material.rs) — Limpia el objetivo y dirige a él lo que se dibuje a continuación, en los píxeles de la escena.
  - Firma: `pub fn begin(&self) {`

### `gpu_check.rs`

#### Funciones y métodos

- [`run_suite`](gpu_check.rs) — Corre `checks` en un contexto GL: la prueba `test_name` de este binario es su propio padre e hijo.
  - Firma: `pub fn run_suite(test_name: &str, checks: &[Check]) {`
