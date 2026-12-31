# Game

Este dominio de cliente posee el juego en marcha: el arranque (`state.rs`), la configuración del juego (`config.rs`), la mitad de reglas del fotograma — entrada, ticks fijos, streaming de chunks y guardado (`frame.rs`) — y la mitad de vista — la cola de sprites de cada fotograma (`scene.rs`). `main.rs` no compone nada de esto; solo crea la ventana y cede el control a `loops`.

**Luces.** `collect_light_sources` reúne en `lit_fires` los fuegos del mundo y la llama flotante, todos cálidos (`FireSpot::cold` es del combate).

**Colisiones.** `ChunkGround::occupancy_at` da un obstáculo por cada cuadrado de `Entity::collision_squares`: una cerca trae el suyo y uno por cada lado al que se une.

**Colocar una construcción:** mientras se elige sitio, `frame.rs` lo mueve con el jugador (`follow_placing`, que al confirmar lo aparta de ella), no deja recolectar y reserva sus botones para que el stick no los tome (`set_ui_blocks`). En el editor pasa lo mismo con la entidad en la mano (`update_editor_placing`, tras la sesión).

**Perks de herramienta:** al terminar una recolección, `frame.rs` tala el objetivo con `fell` y, si se lleva una herramienta `area`, también los vecinos que `iso::harvest::area_targets` elige (cada uno con su rendimiento doblado si toca); el imán de `pick_up_drops` se estira con `magnet_factor`. Con la mochila llena lo que no cabe se queda en el suelo, sin imán, y `pick_up_drops` sacude la mochila del HUD (`ClayHud::shake_full`) con el sonido `InventoryFull`, sin aviso de texto. Un taller abre la tienda con el enfoque de sus familias de herramientas (`Shop::focus`, de `economy.json`) y la pestaña «Mejorar». La meta sale de `goal_view` (`shop.rs`): la herramienta más barata del herrero que aún no se lleva, como icono y barra fina dentro de la cartera (visible desde la primera moneda).

El mundo nunca se toca desde el dibujo: `frame.rs` muta estado, `scene.rs` solo lee y rellena la cola de dibujo. Los adaptadores de locomoción y reflexión viven en `ground.rs`.

La **ruta** decide qué se arranca (`gui::Route`, que `app::run` consulta y pasa a `Game::new` junto con la escena guionizada, si la hay). Dos banderas de `Game` sustituyen a «¿hay sesión de edición?»: `streams` (el mundo se transmite alrededor del jugador) y `persists` (esta corrida carga y escribe la partida); un mundo plano, lo pida el editor o una escena, no transmite ni guarda. `lit` y `shown` son lo que la vista dejó del último fotograma: si lo que hay en pantalla está generado y con la luz horneada, y qué chunks dibujó. `state.rs` carga el atlas página a página (`atlas.png`, `atlas-1.png`…; cada una trae sus normales debajo del color), las pega en una sola textura si la GPU la admite (así el atlas se dibuja en un lote) y apila el color de todas en una sola imagen para medir las máscaras. En la ruta del editor, `state.rs` no carga el guardado ni genera nada: inyecta `MAKER_CHUNK` plano con `terrain::flat_chunk` y crea la sesión de edición (`maker`), y `frame.rs` toma entonces su propio camino — un trazo del editor en vez de streaming, sin descargas ni guardado, con el horneado de luz repetido solo cuando el trazo cambió terreno o entidades. El resto del fotograma (entrada, ticks, cámara, escena) es el mismo.

La **cámara de mirar** (`camera_rig.rs`) mueve la cámara real: el desplazamiento va al origen de la proyección y el zoom a las métricas de casilla del fotograma. Arrastre con botón derecho o central y rueda en escritorio; dos dedos (arrastre y pellizco) en táctil. Límites `PAN_LIMIT`, `MIN_ZOOM`, `MAX_ZOOM`; al soltar (la rueda cuenta como soltada tras `WHEEL_HOLD_MS`) un muelle subamortiguado devuelve el desplazamiento y el zoom a su sitio con rebote. Tras `IDLE_DELAY_MS` (4 s) sin tocar nada (sin caminar, saltar, recolectar ni mirar, menú o toma de apertura cerrados, y la vista ya asentada) la cámara «respira»: una deriva lentísima (≈1,5 % de la pantalla, periodos de 9 a 15 s) que entra en 4 s y se retira en medio segundo en cuanto hay entrada. Nunca es sacudida. Las escenas de capturas no la usan.

**Reloj:** `frame.rs` avanza el reloj del mundo en el paso fijo salvo mientras la guía lo congela (`Guide::freezes_time`, del arranque hasta el paso de la primera horda).

**Items sueltos:** `forage` (`frame.rs`) deja en el paso fijo cosas para recoger en casillas libres, sin agua ni caminos, alrededor de quien explora (`iso::drops::Forage`).

**Entrar a un chunk nuevo.** `step_npcs` solo espera a que terminen de colocarse las entidades (`ChunkManager::ensure_entities`) en las escenas guionizadas, que así salen siempre iguales. Jugando no se espera: el hilo de colocación aterriza unos fotogramas después, fuera de pantalla, y los animales del chunk nacen entonces. Esperar costaba un fotograma de 10 a 20 ms por chunk, un tirón visible al caminar.

**Hordas:** la dirección que pide el jugador pasa por `Hero::stride` antes de la física: el veneno la acorta y el mareo la tuerce. `frame.rs` llama a `step_combat` tras la recolección y a `update_level_menu` antes de la tienda; `scene.rs` llama a `collect_combat` tras `collect_npcs` y reparte al polvo las astillas del combate. `Game::push_figure` (con `Figure`) dibuja a cualquier figura que camina (animales y enemigos): sombra de silueta, reflejo y sombreado. `ChunkGround` implementa `iso::combat::ArenaGround` y `config.rs` tiene el arte de cada enemigo (`raider_art`, `RAIDER_SCALE`) y de cada ayudante (`helper_art`, `HELPER_SCALE`). El jugador que lanza o hace el hechizo cambia de hoja en `tossing` (`PLAYER_THROW_SHEET`, `PLAYER_THROW_WALK_SHEET`, `PLAYER_CAST_SHEET`), solo en el suelo y si no recolecta; una defensa se dibuja con `structure_stance` y, mientras se monta, no se dibuja (`is_going_up`); una torre que apunta se dibuja en dos sprites, cuerpo y máquina (`turret_layers`, `TURRET_DEPTH`). `scene.rs` solo pinta la marca de los mercaderes que la guía deja ver (`guide_allows`). Mientras se elige el sitio de una construcción, `scene.rs` tiñe de rojo (`BLOCKER_TINT`) lo que ya estorba en sus casillas. Todo lo demás vive en [`combat`](../combat/mod.md).

Las teclas se leen por acciones de [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), nunca por `KeyCode`; las que nombra este documento son las de por defecto.

**Configuración:** la elección de modo (`mode_choice.rs`) tiene, sin controles táctiles, un tercer botón que abre la configuración de las teclas (`ModeChoice::settings`, un `controls::ControlsMenu`). Mientras está abierta los botones no se leen ni se pintan (`tune` la hace correr y la cierra) y `Save` no guarda la partida. Las escenas la abren con `"settings": true` (`held_settings`).

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto al código porque no forman parte del contrato estable.

### `mod.rs`

#### Reexportaciones

- [`Game`](state.rs) — El juego compuesto: mundo, jugador, cámara, arte y guardado.
  - Firma: `pub(crate) use state::Game;`

### `config.rs`

#### Constantes

- [`GAME_TITLE`](config.rs) — Nombre visible del juego: título de la ventana, nombre del `.app` y carpeta de soporte en macOS. Es el único sitio donde renombrar el juego.
  - Declaración: `pub const GAME_TITLE: &str = "Yorch Adventure";`
- [`MAKER_CHUNK`](config.rs) — El único chunk que el editor de mundo carga plano y edita; la ruta `/maker` empieza ahí.
  - Declaración: `pub const MAKER_CHUNK: iso::grid::ChunkCoord = iso::grid::ChunkCoord { cx: 0, cy: 0 };`
- [`PREVIEW_TILE_WIDTH`](config.rs) — Zoom de la escena: ancho de una casilla en píxeles de pantalla.
  - Declaración: `pub const PREVIEW_TILE_WIDTH: f64 = 280.0;`
- [`PREVIEW_TILE_HEIGHT`](config.rs) — Alto de una casilla en píxeles.
  - Declaración: `pub const PREVIEW_TILE_HEIGHT: f64 = PREVIEW_TILE_WIDTH / 2.0;`
- [`PREVIEW_ELEVATION_STEP`](config.rs) — Altura de un nivel de elevación en píxeles.
  - Declaración: `pub const PREVIEW_ELEVATION_STEP: f64 = PREVIEW_TILE_WIDTH * TEMPLATE_BLOCK_HEIGHT / TEMPLATE_TILE_WIDTH;`
- [`MOBILE_ZOOM`](config.rs) — Fracción de la casilla de referencia que dibuja una plataforma de puntero grueso: la escena alejada un poco para ver más mundo en una pantalla táctil pequeña.
  - Declaración: `pub const MOBILE_ZOOM: f64 = 0.7;`
- [`DEFAULT_ZOOM`](config.rs) — El zoom por defecto de la escena, en cualquier plataforma: escala las métricas de casilla de referencia (`SceneMetrics`); uno es la vista de referencia, por debajo uno se aleja y cabe más mundo, por encima uno se acerca. Se compone multiplicativamente con `MOBILE_ZOOM` (puntero grueso) y con el `zoom` de una escena guionizada.
  - Declaración: `pub const DEFAULT_ZOOM: f64 = 0.9;`
- [`MAX_FRAME_MS`](config.rs) — Milisegundos de simulación que un fotograma puede avanzar, uno por tick: tras un bloqueo (GC, GPU, horneado) el juego se ralentiza en vez de saltar varios ticks de golpe.
  - Declaración: `pub(crate) const MAX_FRAME_MS: f64 = iso::simulation::STEP_MS;`

- [`BAND_BLEED`](config.rs) — Cuánto alcanza cada banda de un sprite multi-casilla más allá de su corte.
  - Declaración: `pub const BAND_BLEED: f64 = 0.5;`
- [`ENTITY_LAYER`](config.rs) — Capa de dibujo de las entidades.
  - Declaración: `pub const ENTITY_LAYER: i32 = 3;`
- [`PLAYER_BEHIND_LAYER`](config.rs) — Capa del jugador en la mitad lejana de su casilla.
  - Declaración: `pub const PLAYER_BEHIND_LAYER: i32 = 2;`
- [`PLAYER_FRONT_LAYER`](config.rs) — Capa del jugador en la mitad cercana de su casilla.
  - Declaración: `pub const PLAYER_FRONT_LAYER: i32 = 4;`
- [`PLAYER_SCALE`](config.rs) — Tamaño del jugador como fracción del que tiene su arte.
  - Declaración: `pub const PLAYER_SCALE: f64 = 0.75;`

- [`PLAYER_XRAY`](config.rs) — Interruptor de la oclusión X-Ray: con `true` el sprite de una entidad que tapa al jugador se aclara para dejarlo ver; con `false` todo se dibuja sólido, como antes.
  - Declaración: `pub const PLAYER_XRAY: bool = true;`
- [`PLAYER_SPRITE`](config.rs) — Ruta del manifiesto de la figura quieta del jugador.
  - Declaración: `pub const PLAYER_SPRITE: &str = "/assets/player/block.png";`
- [`PLAYER_WALK_SHEET`](config.rs) — Hoja de poses al andar.
  - Declaración: `pub const PLAYER_WALK_SHEET: &str = "/assets/player-16/walk.png";`
- [`PLAYER_IDLE_SHEET`](config.rs) — Hoja de poses en reposo.
  - Declaración: `pub const PLAYER_IDLE_SHEET: &str = "/assets/player-16/idle.png";`
- [`PLAYER_JUMP_SHEET`](config.rs) — Hoja de poses de salto.
  - Declaración: `pub const PLAYER_JUMP_SHEET: &str = "/assets/player-16/jump.png";`
- [`PLAYER_CLIMB_SHEET`](config.rs) — Hoja de poses de escalada.
  - Declaración: `pub const PLAYER_CLIMB_SHEET: &str = "/assets/player-16/climb.png";`
- [`PLAYER_SWIM_SHEET`](config.rs) — Hoja de poses nadando.
  - Declaración: `pub const PLAYER_SWIM_SHEET: &str = "/assets/player-16/swim.png";`
- [`PLAYER_FLIP_SHEET`](config.rs) — Hoja del mortal del segundo salto.
  - Declaración: `pub const PLAYER_FLIP_SHEET: &str = "/assets/player-16/flip.png";`
- [`PLAYER_GATHER_SHEET`](config.rs) — Hoja del golpe con las dos manos del jugador que recolecta (`artifacts/vox/player/player_gather.py`).
  - Declaración: `pub const PLAYER_GATHER_SHEET: &str = "/assets/player-16/gather.png";`
- [`chop_sheet`](config.rs) — Hoja del jugador talando con una herramienta (`player-16/chop_<id>.png`, una por herramienta de `items.json`): el mismo golpe por encima de la cabeza con la herramienta en la mano derecha (`artifacts/vox/player/player_chop.py`).
  - Firma: `pub fn chop_sheet(tool: &str) -> String {`
- [`PLAYER_JETPACK_SHEET`](config.rs) — El jetpack de la espalda: una columna por orientación, recortado donde el cuerpo de pie lo tapa, así que se dibuja sobre cualquier pose.
  - Declaración: `pub const PLAYER_JETPACK_SHEET: &str = "/assets/player-16/jetpack.png";`
- [`PLAYER_JETPACK_DEPTH`](config.rs) — Profundidad que se suma al jetpack sobre el cuerpo, para que la mochila se dibuje justo después de él.
  - Declaración: `pub const PLAYER_JETPACK_DEPTH: f64 = 0.00001;`
- [`LAND_SOUND_MIN_IMPACT`](config.rs) — Fuerza mínima del impacto de un aterrizaje, en bloques por tick, para que haga sonido; el volumen crece con la fuerza.
  - Declaración: `pub const LAND_SOUND_MIN_IMPACT: f64 = 0.1;`
- [`CHUNK_CULL_MARGIN`](config.rs) — Margen extra de visibilidad de chunks alrededor de la pantalla.
  - Declaración: `pub const CHUNK_CULL_MARGIN: f64 = 0.0;`
- [`CHUNK_RADII`](config.rs) — Radios de carga/predescarga/conservación de este cliente (1 / 1 / 2).
  - Declaración: `pub const CHUNK_RADII: ChunkRadii = ChunkRadii { ... };`
- [`UNBOUNDED_CAMERA_LIMITS`](config.rs) — Límites finitos para el seguimiento exponencial de un mundo sin fronteras: tan anchos que la pinza nunca se aplica; solo los exige `follow_camera`.
  - Declaración: `pub(crate) const UNBOUNDED_CAMERA_LIMITS: iso::camera::CameraLimits = iso::camera::CameraLimits { ... };`
- [`WORLD_SEED`](config.rs) — La semilla con la que genera el mundo; el valor por defecto del dominio (`iso::terrain::WORLD_SEED`) y los tests la comparten.
  - Declaración: `pub const WORLD_SEED: u64 = iso::terrain::WORLD_SEED;`
- [`PHASE_TRANSITION_SECONDS`](config.rs) — Segundos que dura el cambio de fase de punta a punta: el crossfade del grado y el fade-in de sombras de los chunks rehorneados para la nueva fase.
  - Declaración: `pub const PHASE_TRANSITION_SECONDS: f32 = 0.6;`
- [`CRAB_ART`](config.rs) — El cangrejo de playa: quieto y correteando de lado.
  - Declaración: `pub const CRAB_ART: NpcArt = NpcArt;`
- [`RABBIT_ART`](config.rs) — El conejo de pradera: sentado, saltitos y un salto mayor de vez en cuando.
  - Declaración: `pub const RABBIT_ART: NpcArt = NpcArt;`
- [`CHICKEN_ART`](config.rs) — La gallina blanca del poblado: picoteando el suelo parada y un paso rápido.
  - Declaración: `pub const CHICKEN_ART: NpcArt = NpcArt;`
- [`HEN_ART`](config.rs) — La gallina marrón del poblado: la gemela de la blanca con otro plumaje.
  - Declaración: `pub const HEN_ART: NpcArt = NpcArt;`
- [`DEER_ART`](config.rs) — El ciervo: pastando con la cabeza baja parado, y un trote.
  - Declaración: `pub const DEER_ART: NpcArt = NpcArt;`
- [`BUMP_LOUD_SPEED`](config.rs) — Columnas por tick contra un cuerpo a las que un golpe suena a todo volumen.
  - Declaración: `pub const BUMP_LOUD_SPEED: f64 = 0.2;`
- [`BUMP_MIN_VOLUME`](config.rs) — Lo más bajo que suena un golpe.
  - Declaración: `pub const BUMP_MIN_VOLUME: f64 = 0.4;`

#### Tipos

- [`SceneMetrics`](config.rs) — Las métricas de la casilla de una escena, en píxeles de pantalla: casilla y nivel de elevación.
  - Firma: `pub struct SceneMetrics { pub tile_width: f64, pub tile_height: f64, pub elevation_step: f64 }`

#### Funciones y métodos

- [`SceneMetrics::REFERENCE`](config.rs) — Las métricas de referencia que dibuja una plataforma de puntero fino (escritorio).
  - Declaración: `pub const REFERENCE: Self = Self { ... };`
- [`SceneMetrics::for_pointer`](config.rs) — Las métricas para `coarse`: la referencia en escritorio, la escena alejada un poco (`MOBILE_ZOOM`) en plataformas táctiles.
  - Firma: `pub fn for_pointer(coarse: bool) -> Self {`
- [`SceneMetrics::scaled`](config.rs) — Estas métricas a un zoom dado: por debajo de uno la escena se aleja y cabe más mundo, por encima se acerca. Lo usa el `zoom` de una escena guionizada; un zoom que no sea un número positivo no cambia nada.
  - Firma: `pub fn scaled(self, zoom: f64) -> Self {`
- [`npc_art`](config.rs) — El arte de cada animal.
  - Firma: `pub fn npc_art(kind: iso::npc::NpcKind) -> NpcArt {`

### `ground.rs`

#### Tipos

- [`ChunkGround`](ground.rs) — Envuelve un `ChunkManager` para que satisfaga `PlayerGround` en la locomoción.
  - Firma: `pub(crate) struct ChunkGround<'a> { pub(crate) manager: &'a ChunkManager }`

#### Funciones y métodos

- [`WaterStamp`](ground.rs) — Lo que tenían los chunks visibles cuando se construyó un `WaterField`: el contador de ediciones del manager y, por chunk, dónde viven su terreno y sus entidades. Mientras no cambie, el fotograma reutiliza el campo de agua en vez de rehacerlo.
  - Declaración: `pub(crate) struct WaterStamp { revision: u64, chunks: Vec<(ChunkCoord, usize, usize, usize, usize)> }`
- [`WaterField`](ground.rs) — Índice de las casillas de agua de los chunks visibles del fotograma. Responde a terreno y reflejos sin volver a consultar el mundo por cada celda; si está vacío, la escena omite por completo la pasada de reflejos.
  - Declaración: `pub(crate) struct WaterField { cells: HashMap<(i32, i32), WaterCell> }`

### `frame.rs`

#### Tipos

- [`FrameView`](frame.rs) — Lo que la mitad de vista del fotograma necesita tras la actualización: posición de render, proyección, chunks cullados, `frame_ms`, el instante en que la simulación terminó, los dos costes que el perf log desglosa — `stream_ms` (generación del chunk: terreno, entidades, carreteras, archive y descarga) y `bake_ms` (horneado de sombras y subida al atlas) — y las capturas que una corrida guionizada pide de este fotograma (`shots`).
  - Firma: `pub(crate) struct FrameView { ... }`

#### Funciones y métodos

- [`struck_target`](frame.rs) — Lo que golpea el jugador: el objetivo de la recolección mientras está en el estado `Gathering`, para la orientación del golpe, el balanceo y la sacudida.
  - Firma: `pub(crate) fn struck_target(&self) -> Option<iso::harvest::HarvestTarget> {`
- [`step_harvest`](frame.rs) — La parte de la recolección en el paso fijo: elige lo que está al alcance en los chunks alrededor del jugador (`iso::harvest::pick_harvest_target`), avanza el trabajo mientras se mantiene `E`, pasa a `Impacts` los golpes nuevos y, al terminar, quita la entidad del mundo, deja caer su rendimiento al suelo (`iso::drops`), recoge los montones al alcance de los pies (`pick_up_drops`) y marca la partida como no guardada. Solo corre si el mundo se transmite (no en `/maker`).
  - La nave no entra: tiene su menú (`combat/ship.rs`).
  - Firma: `fn step_harvest(&mut self, held: bool, ticks: u32) {`
- [`toggle_jetpack`](frame.rs) — Se pone o se quita el jetpack en cualquier ruta. Devuelve si queda puesto. Lo llaman la tecla `J` de la entrada y el interruptor del HUD.
  - Firma: `pub(crate) fn toggle_jetpack(&mut self) -> bool {`
- [`update`](frame.rs) — Entrada, ticks fijos, reloj del mundo (avanza solo en el paso fijo), fase efectiva de sombras (override o `phase_at` del reloj), streaming de chunks, sonido ligado al movimiento y guardado de un fotograma. `None` si el jugador pidió salir (tras volcar el guardado si hacía falta).
  - Firma: `pub(crate) fn update(&mut self, frame_ms: f64) -> Option<FrameView> {`

### `intro.rs`

La toma de apertura: al entrar en el mundo (ruta `/`, sin escena ni aterrizaje) el mundo aparece con un fundido desde la imagen del planeta de la pantalla de carga mientras la cámara empieza muy alejada y se acerca al zoom por defecto, sin desplazarse (zoom ×0,6 a ×1, interpolado en escala con ease-out, 2 s; el fundido dura 1,2 s). Mientras corre no hay HUD, controles táctiles ni entrada; un toque pasada la primera pantalla la acelera ×3. `Game.intro` la guarda y `frame.rs` la avanza y multiplica el zoom de la cámara. La escena guionizada la congela con `"intro": <ms>`.

- [`Intro`](intro.rs) — El estado de la toma: `advance` la hace correr, `zoom_factor` y `veil` dicen cómo dibujarla, `is_done` marca el fin y `held` la congela para las capturas.
  - Firma: `pub(crate) struct Intro {`

### `soundscape.rs`

Los fondos del mundo y los cantos sueltos de pájaro, mezclados una vez por fotograma desde donde está el jugador. `Game::update_soundscape` corre en la mitad de vista justo después de `collect_fires`, así que oye los géiseres que hay en pantalla (`effect_spots`); el fuego no suena; cada fondo se suaviza hacia su nivel con `iso::services::soundscape::ease_volume` partiendo de `MacroquadAudio::ambient_level`.

- `geyser_level_at` — El vapor de los géiseres, que crece con su erupción: usa `geyser_burst` con el reloj del viento, el mismo con el que se dibuja el chorro.
- `birds_level` — El canto de los árboles alrededor (`BIRDS_PER_TREE` por árbol, atenuado y combinado) por lo que cantan en la fase (`bird_level`). Es a la vez la probabilidad y el volumen de un canto.
- `Game::maybe_call_a_bird` — Los pájaros no son un fondo: cada fotograma suma a `since_bird_call_ms` y, pasado `BIRD_CALL_GAP_MS` (dos minutos), busca los árboles y tira `bird_call_due` con `bird_random` (semilla del mundo). Si toca, suena una de las `BIRD_CALLS` frases a `birds_level`.
- `Game::trees_in_hearing` — Los árboles a menos de `HEARING_FAR`: entidades que se recolectan con hacha, de los chunks alrededor.
- `Game::update_soundscape` — Viento (bioma bajo el jugador y rachas) y géiser, cada uno suavizado y entregado con `set_ambient`, y la tirada de los pájaros.

Las pisadas de los NPCs suenan en `step_npcs` (`frame.rs`): guarda `Npc::footfalls` de cada uno antes del paso y reproduce lo que devuelve `footfall_sounds`, con `play_with_volume` según la distancia.

### `scene.rs`

#### Funciones y métodos

- [`preview_projection`](scene.rs) — La proyección de esta vista con su origen en `(origin_x, origin_y)`: las métricas de casilla son las de la escena, el origen sigue a la cámara.
  - Firma: `pub(crate) fn preview_projection(origin_x: f64, origin_y: f64, metrics: SceneMetrics) -> ProjectionConfig {`
- [`player_sheets`](scene.rs) — Cuántas poses trae cada hoja del jugador en el atlas.
  - Firma: `pub(crate) fn player_sheets(atlas: &SpriteAtlas) -> crate::player::player_view::PlayerSheets {`
- [`player_key`](scene.rs) — La clave de profundidad del jugador y de su sombra: la casilla redondeada, pero la elevación de los pies, para que el orden frente a quien lo tapa cambie gradualmente al subir o bajar gradas.
  - Firma: `pub(crate) fn player_key(column: WorldCoord, feet_elevation: f64, layer: i32, tile_height: f64) -> DrawKey {`
- [`nudge_figure_key`](scene.rs) — Desempata a dos figuras (el jugador, los NPCs) que comparten casilla, y por tanto profundidad y capa: la más cercana a la cámara (menor `x + y`) se dibuja después. Una clave levantada sobre decoración del suelo solo avanza, para no volver detrás de la roca.
  - Firma: `pub(crate) fn nudge_figure_key( key: DrawKey, position: GridPoint, column: WorldCoord, lifted: bool, ) -> DrawKey {`

- [`player_layer`](scene.rs) — Qué capa ocupa el jugador sobre la casilla que pisa.
  - Firma: `pub(crate) fn player_layer(position: GridPoint, column: WorldCoord) -> i32 {`
- [`player_feet`](scene.rs) — Proyecta el punto donde los pies del jugador tocan la cima de su casilla.
  - Firma: `pub(crate) fn player_feet(position: GridPoint, elevation: f64, projection: ProjectionConfig) -> ScreenPoint {`

- [`hides`](scene.rs) — Si el sprite de una entidad tapa al jugador: alguna de sus casillas se dibuja después y la parte del arte apoyada en ella cae sobre la caja del jugador (con la `CoverMask` del atlas si la hay; sin ella, el rectángulo).
  - Firma: `pub(crate) fn hides(&self, player: &Occludee, tile_height: f64) -> bool {`

- [`scale_player_layout`](scene.rs) — Escala el arte del jugador alrededor de sus pies sin deslizar su punto de contacto.
  - Firma: `pub(crate) fn scale_player_layout(layout: SpriteLayout, feet: ScreenPoint, scale: BodyScale) -> SpriteLayout {`
- [`frame_projection`](scene.rs) — El origen de la proyección del fotograma a partir de la cámara, su nivel y las métricas de casilla de la escena.
  - Firma: `pub(crate) fn frame_projection(camera: Camera, level: f64, width: f32, height: f32, metrics: SceneMetrics) -> ProjectionConfig {`
- [`draw_clouds`](scene.rs) — Dibuja las sombras de nubes sobre la escena terminada, bajo el HUD.
  - Firma: `pub(crate) fn draw_clouds(&mut self, frame_ms: f64, projection: &ProjectionConfig) {`
- [`collect_scene`](scene.rs) — Los sprites del fotograma: terreno y sombras horneadas, entidades y reflejos, jugador y polvo. Reutiliza la cola de dibujo.
  - Firma: `pub(crate) fn collect_scene(&mut self, view: &FrameView) -> SceneStats {`

#### Tipos

- [`StandingSprite`](scene.rs) — El sprite de una entidad tal como lo coloca la escena: el rectángulo de su arte, su máscara de cobertura y las casillas de su huella, cada una dibujada como una banda con clave propia.
  - Declaración: `pub(crate) struct StandingSprite<'a> {`

- [`PlayerSprite`](scene.rs) — El arte del jugador: su frame en el atlas y dónde pertenece sobre el suelo.
  - Firma: `pub(crate) struct PlayerSprite { pub(crate) frame: SpriteFrame, pub(crate) ink: InkBox, pub(crate) texture: usize }`
- [`SceneStats`](scene.rs) — Lo que la pasada de escena midió: chunks dibujados y sprites en cola.
  - Firma: `pub(crate) struct SceneStats { pub(crate) chunks_drawn: usize, pub(crate) sprites: usize }`

### `state.rs`

#### Tipos

- [`Game`](state.rs) — El juego compuesto: manager, archivo de guardado, jugador, cámara, stepper, reloj del mundo (`clock`), override de fase (`phase_override`), arte, sombras, polvo, cola de dibujo, servicios (audio, UI, perf), los controles táctiles (`touch`), las métricas de casilla (`tile_metrics`), los mapas de luz de los fuegos (`fire_map`), el jetpack (`jetpack`, si lo lleva puesto), el catálogo de items (`items`), lo que lleva el jugador (`carried`, guardado en `systems.inventory`), la recolección en curso (`harvester`, `harvest_status`, `gain_note`, `impacts`), los montones del suelo (`drops`, guardados en `systems.drops`, y su vista `drop_views`) y la sesión de edición (`maker`, solo en la ruta del editor). Quien abre sin guía (partida anterior a ella, editor o escena) empieza con la brújula y el reloj; una escena con `noGadgets` no.
  - Audio: `MacroquadAudio` carga los veinticuatro WAVs de `content/sounds/` al arrancar (catorce sueltos, nueve bucles del jugador y dos fondos); `last_motion` es la memoria de una pasada por fotograma para los bucles.
  - Firma: `pub(crate) struct Game { ... }`

#### Funciones y métodos

- [`Game::new`](state.rs) — Arranque: carga catálogo, manifiesto y sonidos, restaura el guardado si existe, genera la zona de aparición y encuadra al jugador. En la ruta del editor no toca el guardado y, en vez de generar, inyecta `MAKER_CHUNK` plano y abre la sesión de edición. Una escena guionizada (`scene`) decide además semilla, centro, zoom y si el mundo es plano o procedural. `landed` es la semilla del mundo en el que aterrizó la nave del minijuego espacial: gana sobre una semilla fresca o guardada y, si la partida guardada es de otro mundo, no se restaura. Los fallos de assets degradan a avisos, nunca entran en pánico.
  - Firma: `pub(crate) async fn new(route: Route, scene: Option<&iso::testbed::Scene>) -> Self {`

## Detalles de implementación

### `ground.rs`

#### Funciones internas

- [`water_cell_of`](ground.rs) — La regla pura: columna con agua → `WaterCell` con su propio nivel y elevación; cualquier otro material o ninguna columna → `None`. `WaterField` la aplica una vez al construir el índice del fotograma.
  - Firma: `fn water_cell_of(column: Option<TerrainColumn>) -> Option<WaterCell> {`

### `frame.rs`

#### Funciones internas

- [`frame_ticks`](frame.rs) — Ticks a simular este fotograma, saturando en `u32::MAX` en vez de envolver.
  - Firma: `fn frame_ticks(consumed: u64) -> u32 {`
- [`camera_after_follow`](frame.rs) — La traslación de la cámara un fotograma después, siguiendo a `target` con la semivida del seguimiento: filtra las esquinas de velocidad de los ticks de 50 ms para que no lleguen a la pantalla; el zoom nunca cambia.
  - Firma: `fn camera_after_follow(camera: Camera, target: GridPoint, elapsed_ms: f64) -> Camera {`
- [`loop_for_motion`](frame.rs) — El bucle que quiere el estado de movimiento sobre `footing`: andar o correr con las pisadas de ese suelo, o volar con el jetpack; `None` en cualquier otro (incluido estar quieto).
  - Firma: `fn loop_for_motion(motion: PlayerMotionType, footing: Footing) -> Option<SoundLoop> {`
- `footing_under` — Lo que pisa el jugador: la superficie de la columna bajo sus pies (`Footing::of`), tierra si no se conoce o es agua.
- [`shot_for_entering`](frame.rs) — El sonido de un solo disparo que quiere el estado al entrar en él: `Skid` al patinar, `Climb` al trepar; `None` en el resto.
  - Firma: `fn shot_for_entering(motion: PlayerMotionType) -> Option<SoundEvent> {`
- [`update_motion_audio`](frame.rs) — Una pasada por fotograma del sonido ligado al movimiento: dispara el sonido al entrar en patinazo/escalada (desde `last_motion`) y pide cada fotograma el bucle de `PlayerMotionType` y el suelo bajo los pies; el servicio ignora el bucle que ya suena, así que cambiar de hierba a arena cambia las pisadas sin cortar nada más.
  - Firma: `fn update_motion_audio(game: &mut Game) {`
- [`should_save_on_quit`](frame.rs) — El respaldo al salir: solo con cambios sin guardar. El guardado es manual (F5 / Ctrl+S); no hay temporizador de autoguardado.
  - Firma: `fn should_save_on_quit(unsaved_changes: bool, quitting: bool) -> bool {`
- [`EditedFrame`](frame.rs) — Lo que un fotograma de edición entrega a su vista: las mismas medidas que toma un fotograma normal, recogidas donde las tiene el camino del editor.
  - Declaración: `struct EditedFrame { rp: PlayerRenderPosition, projection: ProjectionConfig, width: f32, height: f32, frame_ms: f64, stream_start: f64 }`
- [`editing_view`](frame.rs) — La vista de un fotograma de edición: el único chunk en la mano, su luz horneada otra vez cuando un trazo la cambió, y ningún streaming, guardado ni descarga.
  - Firma: `fn editing_view(&mut self, frame: EditedFrame) -> FrameView {`
- [`settled`](frame.rs) — Si lo que hay en pantalla está listo para mirarse: cada chunk mostrado generado y con sus sombras horneadas para la fase en curso y fundidas del todo. Sin sombras horneadas no hay nada que esperar, así que responde que sí. De ahí sale `Game::lit`, que espera el paso `settle` de una corrida guionizada.
  - Firma: `fn settled(&self, culled: &[iso::grid::ChunkCoord]) -> bool {`

### `scene.rs`

#### Funciones internas

- [`screen_point`](scene.rs) — Proyecta un `GridPoint` a `Vec2` de macroquad.
  - Firma: `fn screen_point(point: GridPoint, projection: ProjectionConfig) -> Vec2 {`
- [`draw_grid`](scene.rs) — La rejilla de depuración que se dibuja cuando el terreno está oculto (T).
  - Firma: `fn draw_grid(projection: ProjectionConfig, centre: WorldCoord) {`
- [`collect_world`](scene.rs) — Terreno y sombras horneadas de los chunks visibles, luego entidades y sus reflejos. Devuelve cuántos chunks se dibujaron.
  - Firma: `fn collect_world(&mut self, view: &FrameView) -> usize {`
- [`collect_player`](scene.rs) — El sprite del jugador: clave de profundidad, pose, arte o figura quieta, el jetpack sobre el cuerpo cuando lo lleva puesto (su propia hoja y su propia tinta, un pelo por delante en profundidad; nadando no se dibuja), su reflejo y la sombra que le cae encima. El cuerpo y el jetpack se marcan como nítidos en la pasada de profundidad. Devuelve cuánto se movió.
  - Firma: `fn collect_player(&mut self, view: &FrameView, water: &WaterField) -> f64 {`
- [`collect_dust`](scene.rs) — El polvo levantado por el movimiento del jugador.
  - Firma: `fn collect_dust(&mut self, view: &FrameView, moved: f64) {`

### `state.rs`

#### Funciones internas

- [`client_path`](state.rs) — De dónde se pide el manifiesto, según la plataforma (dos definiciones con `#[cfg]`): `./` en WASM; en nativo, la ruta tal cual si existe junto al CWD (desarrollo), y desde `Contents/Resources` del bundle cuando corre dentro de un `.app` (`crate::app`).
  - Firma: `fn client_path(path: &str) -> String {`

- [`fitting_manifest`](state.rs) — El manifiesto que toca cargar: el completo, o sobre el arte a mitad de tamaño en un móvil (puntero táctil o escena con `lite`) y donde la GPU no puede juntar las páginas del completo. Si al arte ligero le falta un sprite, avisa y carga el completo.
  - Firma: `fn fitting_manifest(manifest: AssetManifest, phone: bool, limit: u32) -> AssetManifest {`

**Lista de construir:** `Game::building` guarda `data/building.json` ya validado; `state.rs` lo carga después del combate y dice a los items lo que devuelve cada cosa al destruirla.

**Surtido:** al abrir un mercado, `shop.rs` copia en la sesión lo que vende ese edificio (`EconomyCatalog::shelf`); un taller abre con el surtido vacío y sus familias de herramientas.

**Cartera:** `draw_economy` la pinta si hay monedas y la oculta con cualquier menú abierto o un aviso de horda a la vista (`shows_wallet`, `Game::hud_cleared`), porque en el móvil sus paneles llegan a ese sitio; la tienda ya enseña la cuenta. Sin reloj en la mochila (`lacks_clock`) la cartera se pinta en la esquina izquierda, donde iría el botón del reloj.

**Guía y nave.** `Game::guide` ([`src/guide`](../guide/mod.md)) dice al jugador nuevo qué hacer y `update_coach` le enseña los controles, táctiles o de teclado, con lo que acaba de hacer en este fotograma; `update_shop` busca lo construido que está al lado, la nave incluida (`update_owned`), y `menu_open` cuenta su diálogo de mejoras. `feet` y `entities_around` son los pies del jugador y las entidades de los chunks de alrededor.

**Icono de lo recolectable:** `scene.rs` pone sobre lo recolectable a mano la pieza de `shop::hand_piece`: el barquito del minimapa (`ship_mark`) sobre el naufragio y la mano en el resto.

**Menú tras la guía y Google:** al completar la guía (`update_guide`), el juego vuelve al menú principal (`ModeChoice::paused`, sin imagen que fundir): «Continuar» sigue donde se dejó, y están los demás botones y, con guardado online, la cuenta (`Mode::Account`: «Cerrar sesión» con cuenta; de invitado abre el diálogo) y, solo de invitado, el disco (`Mode::Save`) que abre el mismo diálogo de Google (`ModeChoice::signin`, `ui::signin_draw`). «Continuar con Google» escribe la partida (`Game::write_save`) y manda a Google (`save::cloud_login`); «Ahora no» vuelve a los botones. Las escenas: `"signIn": true` (`held_sign_in`) y `"paused": "anonymous" | "linked"` (`held_paused`).

La meta que enseña `goal_view` es la de `guide_goal`: el hacha más barata mientras el jugador no lleva ninguna.
