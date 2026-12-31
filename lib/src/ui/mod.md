# Clay (HUD nativo del kit de UI)

El kit de UI de arcilla y cómic (`web/ui/`, ver [`docs/UI-KIT.md`](../../docs/UI-KIT.md)) dibujado con Macroquad. `scripts/export-ui.cjs` pinta cada pieza del kit con el CSS real a PNG en `content/ui/` y escribe `content/ui/ui.json` (tamaño, margen alrededor de la forma, borde de nine-slice y colores de los tokens). Este dominio carga esas piezas y la fuente Fredoka, las estira con nine-slice, las coloca (`layout.rs`) y las anima con las curvas del CSS. Pinta el `UiFrame`/`UiGain` que arma `harvest::hud_frame`.

Es el único HUD del juego: se usa igual en nativo, en web y en las corridas guionizadas (por eso las capturas de los PR muestran el HUD tal como se juega). Si falta `content/ui/` o la fuente, `ClaySkin::load` devuelve `None` y el cliente pinta la hotbar simple de `harvest::hotbar`.

La pantalla de carga (`loading.rs`) dibuja el planeta clay de `/space` girando sobre una nebulosa violeta animada, pintada por shader (`space::PlanetBackdrop`, la malla `content/space/planet_home.mesh` sin nubes; se baja una vez y gira mientras dura toda la carga) con, abajo en la pantalla, el mensaje (con salto de línea y relleno a los lados, para pantallas angostas) sobre la barra de progreso (piezas del kit y fuente Fredoka). La descarga es una sola y completa: `Game::new` carga la malla del planeta y el kit y redibuja la pantalla cada fotograma mientras espera el atlas, todas las hojas y los sonidos (un canvas web no conserva nada entre fotogramas); no queda nada por bajar al empezar. El mensaje cambia cada 4 s recorriendo una lista larga en un orden fijo mezclado (`MESSAGES`, 36 líneas, sin el de los aldeanos; para añadir más basta con sumar líneas y mantener el paso 7 coprimo con la longitud), y la barra avanza siempre: alcanza el avance real y entre etapas sigue subiendo sin llegar nunca al final hasta que todo está descargado (`advance_share`). Al terminar, en la ruta normal el planeta se funde (`game/mode_choice.rs`, 0,7 s; sigue girando) con el mundo ya generado, desenfocado como detrás de un menú, y salen los botones del kit (`key_accent` y `key`, con su versión hundida; `loading::ModePicker` los lee, un toque cuenta si se suelta sobre el botón donde empezó): «Supervivencia» sigue con la toma de apertura (`game/intro.rs`) sobre ese mismo mundo (la cámara espera ya con el zoom de salida de la toma, así que no hay corte, y el blur se aclara con suavidad durante ella: `Intro::blur_share`) y «Creativo» abre `/maker` (`touch::open_maker`: en la web va a esa ruta; en nativo relanza el proceso con `--maker`). El toque del botón es el que desbloquea el sonido. Sin controles táctiles hay un tercer botón, «Configuración» (`Mode::Settings`), que abre el mapeo de teclas. En las demás rutas la pantalla se sostiene con «Toca para empezar», que late (cambia de tamaño, nunca de opacidad: `message_size`), (en la web, ver `touch::loading_done`) y sigue la toma de apertura (`game/intro.rs`). El splash de iOS (`web/splash/`, enlazado en `web/index.html`) sigue saliendo de las imágenes `assets/ui/loading-backdrop/{landscape,portrait}.png` con `python3 scripts/build-loading-backdrop.py`; el juego ya no las dibuja. Las escenas guionizadas no la muestran; `pr-loading-screen.json` y `pr-loading-narrow.json` (`"downloading": 0.55`) la fotografían.

Todo es puro y se prueba (`skin`, `slice`, `layout`, `motion`, `hud`) salvo `draw.rs`, que solo llama a Macroquad y se comprueba con `scenes/pr-harvest.json` (excepción de GPU de `FILE_STRUCTURE.md`). Las rotaciones y escalas se aplican con una cámara de matriz propia (`pose_matrix`), como un `transform` de CSS con su origen en el pivote.

## Catálogo de API pública

### `mod.rs`

- Reexporta `draw_clay_hud`, `draw_clay_stick`, `draw_space_hud`, `space_layout`, `SpaceLayout`, `UiSpace`, `UiFrame`, `UiGain`, `UiAction`, `UiStack`, `ClayHud`, `HudLayout` y `ClaySkin`.

### `frame.rs`

- [`UiStack`](frame.rs) — Una pila en un slot: id del item, nombre y cantidad.
- [`UiAction`](frame.rs) — El botón de acción del HUD: la herramienta y el verbo del harvest.
- [`UiFrame`](frame.rs) — Lo que muestra el HUD este fotograma: visible, controles táctiles en pantalla, slots, progreso (0–1), el punto arriba del jugador dónde satan, el material que va a soltar y nota; acción del botón de acción.
- [`UiGain`](frame.rs) — Un depósito de la recogida con su slot, ítem, nombre, cantidad y punto de salida en fracciones de pantalla.

### `space.rs` y `space_draw.rs`

El HUD del minijuego espacial, con las piezas del kit (no inventa formas ni colores): una etiqueta `toast` arriba a la izquierda con tantos puntos de casco como casco máximo (`hull_pip` llenos y `hull_pip_empty` los perdidos), otra arriba en el centro con el nombre del sistema (texto Fredoka en tinta) y, abajo a la derecha, el botón redondo `action` con el verbo («Aterrizar», «Saltar») que late un poco, se hunde al pulsarlo y lleva la tecla `E` salvo en táctil, donde es un 15 % más grande. `SpaceLayout` es geometría pura (`action_hit` para el clic o el toque); `draw_space_hud` solo pinta.

- [`UiSpace`](space.rs) — Lo que muestra el HUD del espacio: casco, casco máximo, verbo del botón (si hay algo que hacer), nombre del sistema y si el táctil está encendido.
- [`SpaceLayout`](space.rs) — Dónde va cada pieza para un tamaño de pantalla: la etiqueta del casco y sus puntos, la del nombre (que se estrecha antes de pisar el casco) y el botón.
  - Firma: `pub(crate) fn new(width: f32, height: f32, max_hull: u8, name_width: f32, touch: bool) -> Self {`
- [`space_layout`, `draw_space_hud`](space_draw.rs) — El layout con la anchura real del nombre y el pintado de todo el HUD.
  - Firma: `pub(crate) fn draw_space_hud(skin: &ClaySkin, ui: &UiSpace, layout: &SpaceLayout, clock_ms: f64, held: bool) {`

### `loading.rs`

- [`LoadingScreen`](loading.rs) — La pantalla de carga: `show` dibuja un fotograma con el avance dado (el mensaje lo elige el tiempo, la barra lo suaviza) y `during` ejecuta una espera dibujándola cada fotograma; `wait_until` la sostiene con un mensaje fijo hasta que algo se cumple. Apagada para las escenas guionizadas.
  - Firma: `pub(crate) fn new( enabled: bool, backdrop: Option<&'a PlanetBackdrop>, skin: Option<&'a ClaySkin>, ) -> Self {`

### `skin.rs`

- [`REQUIRED_PIECES`](skin.rs) — Las piezas que el HUD dibuja; el manifest debe traerlas todas.
- [`MANIFEST_PATH`](skin.rs) — `content/ui/ui.json`.
- [`DISPLAY_FONT`](skin.rs) — `content/fonts/Fredoka-Bold.ttf`, la fuente display del kit (copia de `assets/fonts/`).
- [`Piece`](skin.rs) — Una pieza exportada: PNG, tamaño en píxeles de imagen, margen alrededor de la forma y borde de nine-slice.
- [`UiManifest`](skin.rs) — El manifest exportado: versión, escala, carpeta de iconos, colores y piezas.
- [`Palette`](skin.rs) — Los colores del kit que el HUD pinta a mano (tinta, crema, marrón, rojo, verde).
- [`UiManifest::palette`](skin.rs) — La paleta, o `None` si falta un token.
  - Firma: `pub(crate) fn palette(&self) -> Option<Palette> {`
- [`hex_rgb`](skin.rs) — `#rrggbb` (con o sin almohadilla) como RGB.
  - Firma: `pub(crate) fn hex_rgb(value: &str) -> Option<[u8; 3]> {`
- [`parse_manifest`](skin.rs) — Lee y comprueba el manifest: versión 1, escala positiva, todas las piezas y colores.
  - Firma: `pub(crate) fn parse_manifest(text: &str) -> Result<UiManifest, String> {`
- [`ClaySkin`](skin.rs) — El kit cargado: manifest, paleta, imagen ([`Art`](sheet.rs)) por pieza y por ítem, y la fuente.
- [`ClaySkin::load`](skin.rs) — Carga el kit por la ruta de contenido del cliente, con un icono por cada id de ítem; `None` con un aviso si falta algo.

### `sheet.rs`

Al cargar, las imágenes del kit se juntan en páginas de 2048 de ancho (una tanda para las piezas y otra para los iconos). Así el HUD de siempre (mochila, brújula, reloj, palanca) sale en una llamada de dibujo en vez de una por imagen, que en un iPhone costaban hasta unos 3 ms de GPU por fotograma. Cada imagen repite su borde en un margen de 2 px para que la lectura suave no toque a la vecina; el guante, más grande que `LARGEST`, conserva su textura.

- [`Art`](sheet.rs) — Una imagen del kit: la textura donde está y los píxeles que son suyos.
- [`Art::part`](sheet.rs) — Un trozo de la imagen, dado desde su esquina, en píxeles de la textura.
- [`gather`](sheet.rs) — Pone unas imágenes en las menos texturas en que caben.
- `lay` reparte por filas, las más altas primero; `compose` pinta las páginas; `stamp` copia una imagen con su borde.

### `slice.rs`

- [`nine_slice`](slice.rs) — Los pares (origen en la imagen, destino en pantalla) que dibujan una pieza alrededor de una forma: uno si la pieza no tiene borde, nueve si lo tiene, con las esquinas a su tamaño exportado y encogidas si la forma es más pequeña.
  - Firma: `pub(crate) fn nine_slice(piece: &Piece, scale: f32, shape: Rect) -> Vec<(Rect, Rect)> {`

### `layout.rs`

- [`HudLayout`](layout.rs) — Los rectángulos del HUD para un tamaño de pantalla: lado de slot, slots, panel, ancla del aviso y botón de acción (solo en escritorio).
- [`HudLayout::new`](layout.rs) — Una fila centrada abajo en escritorio (slots de 30 a 54 px) con el botón de acción en la esquina; con controles táctiles, la barra arriba (una fila fina de 34 a 44 px si cabe, si no filas de seis) y sin botón de acción.
  - Firma: `pub(crate) fn new(width: f32, height: f32, count: usize, touch: bool) -> Self {`
- [`HudLayout::action_hit`](layout.rs) — Si un punto cae en el botón de acción (redondo).
  - Firma: `pub(crate) fn action_hit(&self, x: f32, y: f32) -> bool {`
- [`BOTTOM_MARGIN`](layout.rs), [`TOP_MARGIN`](layout.rs), [`ACTION_MARGIN`](layout.rs), [`SLOT_GAP`](layout.rs), [`SLOT_ASPECT`](layout.rs) — Las medidas del HUD en escritorio.
- [`TOUCH_ROW_SLOT`](layout.rs) — El lado mínimo y máximo de un slot en la fila única táctil; por debajo, la barra pasa a filas de seis.

### `motion.rs`

- [`bubble_pose`](motion.rs) — El globo a una edad: entra pequeño con sacudida (`ac-pop`), descansa y se va subiendo y desvaneciéndose (`ac-out`).
  - Firma: `pub(crate) fn bubble_pose(age_ms: f64) -> BubblePose {`
- [`bubble_done`](motion.rs) — Si el globo terminó de irse.
  - Firma: `pub(crate) fn bubble_done(age_ms: f64) -> bool {`
- [`bump_pose`](motion.rs) — El rebote de un slot (`ac-bump`): escala x, escala y y giro.
  - Firma: `pub(crate) fn bump_pose(age_ms: f64) -> (f32, f32, f32) {`
- [`fly_pose`](motion.rs) — Un número volando del jugador a su slot: parábola que sube 110 px sobre el extremo más alto, crece, se sacude cada vez menos y se desvanece al final (`ArmadaUI.fly`).
  - Firma: `pub(crate) fn fly_pose(age_ms: f64, from: (f32, f32), to: (f32, f32)) -> FlyPose {`
- [`chop_angle`](motion.rs) — El vaivén de la herramienta del botón mientras se trabaja (`ac-chop`).
  - Firma: `pub(crate) fn chop_angle(age_ms: f64) -> f32 {`
- [`rests`](motion.rs) — Si una pose deja lo que dibuja donde estaba: entonces `posed` no cambia de cámara, que obligaría a cortar el lote.
- [`pose_matrix`](motion.rs) — La matriz que escala, gira y mueve lo que se dibuja alrededor de un pivote, en píxeles de pantalla.
  - Firma: `pub(crate) fn pose_matrix( screen: (f32, f32), pivot: (f32, f32), scale: (f32, f32), turn_deg: f32, offset: (f32, f32), ) -> Mat4 {`
- [`BubblePose`](motion.rs), [`FlyPose`](motion.rs) — Las poses del globo y del número volador.
- [`POP_MS`](motion.rs), [`BUBBLE_HOLD_MS`](motion.rs), [`OUT_MS`](motion.rs), [`BUMP_MS`](motion.rs), [`FLY_MS`](motion.rs), [`CHOP_MS`](motion.rs) — Las duraciones del CSS y del JS del kit.

### `hud.rs`

- [`ClayHud`](hud.rs) — El estado de las animaciones, del botón de acción y del inventario táctil; `lacks_compass` y `lacks_clock` esconden los botones, el minimapa y el dial hasta que el jugador construya la brújula y el reloj.
- [`ClayHud::update_inventory`](hud.rs) — Abre el panel con un toque nuevo sobre la mochila; con el panel abierto, una pestaña la muestra y la X o un toque fuera lo cierra. Devuelve el sonido de apertura o cierre.
  - Firma: `pub(crate) fn update_inventory(&mut self, layout: &HudLayout, pack: &PackLayout, touches: &[Touch]) -> Option<SoundEvent>`
- [`ClayHud::shake_full`](hud.rs) — Sacude la mochila porque algo recogido no cupo; dice si empezó (no mientras ya se sacude).
  - Firma: `pub(crate) fn shake_full(&mut self) -> bool {`
- [`ClayHud::full_shaking`](hud.rs) — Cuánto lleva sacudiéndose la mochila por estar llena, mientras lo hace.
  - Firma: `pub(crate) fn full_shaking(&self) -> Option<f64> {`
- [`ClayHud::apply`](hud.rs) — Toma el fotograma y las ganancias: cada ganancia lanza un vuelo al slot donde se depositaron las unidades; una nota nueva abre el globo de aviso.
  - Firma: `pub(crate) fn apply(&mut self, frame: &UiFrame, gains: &[UiGain], size: (f32, f32)) {`
- [`ClayHud::advance`](hud.rs) — Envejece todo; un vuelo que aterriza entrega su cuenta y hace rebotar el slot.
  - Firma: `pub(crate) fn advance(&mut self, elapsed_ms: f64) {`
- [`ClayHud::shown_count`](hud.rs) — Lo que muestra un slot: su cuenta menos lo que aún vuela hacia él.
  - Firma: `pub(crate) fn shown_count(&self, slot: usize, count: u32) -> u32 {`
- [`ClayHud::bump_age`](hud.rs) — Cuánto lleva rebotando un slot, si rebota.
  - Firma: `pub(crate) fn bump_age(&self, slot: usize) -> Option<f64> {`
- [`Flight`](hud.rs) — Un vuelo en curso: item, cantidad, de dónde sale, a qué slot va (o, con los controles táctiles, a la mochila) y a cuánto tiempo.
- [`BubbleContent`](hud.rs), [`Bubble`](hud.rs) — Qué dice el globo de aviso.

### `frame.rs` (tienda)

- [`ShopFrame`](frame.rs) — Lo que muestra la tienda abierta: nombre de la moneda, monedas, pestaña, cursor, filas y mensaje. Lo arma `Game::shop_frame`.

### `scrim.rs`

El método único de los menús: toda ventana (tienda, mochila, mejoras, niveles de una estructura, menú del editor) cuenta en `Game::menu_open`, y eso fija a la vez tres cosas. El mundo se desenfoca (`rendering::backdrop`), `draw_scrim` lo vela con el mismo oscuro (`SCRIM_ALPHA`, que sube y baja con el desenfoque, nunca un rectángulo propio de cada menú) y el resto de la interfaz se aparta: con cualquier menú que no sea la mochila `ClayHud::menu_up` oculta el HUD, y se ocultan la guía, la cartera, las barras y el stick táctil. La mochila conserva su botón para cerrarla. Todo toast (los de arriba: horda, guía, tienda, avisos) aparta la misma interfaz mientras se ve (`Game::hud_cleared`, `Toasts::clears_hud`), pero sin velo ni desenfoque. Un menú nuevo solo debe sumarse a `Game::menu_open`; no dibuja su propio fondo.

- [`draw_scrim`](scrim.rs) — Pinta el velo oscuro sobre el mundo, tan fuerte como el desenfoque.
- [`scrim_alpha`](scrim.rs) — La opacidad del velo para un desenfoque dado.

### `shop.rs`

Pinta la tienda con el kit y no tiene test (excepción de GPU de `FILE_STRUCTURE.md`; se comprueba con `scenes/pr-shop.json`): el panel es la pieza `hotbar`, las filas y las pestañas son `shop_row`, `shop_row_selected` y `shop_row_disabled`, los precios llevan la pieza `coin`, el cierre es `badge` y los mensajes son `bubble` y el icono flotante de cada mercado es `market_mark` (`smithy_mark` en la herrería y `harvest_mark`, una mano, sobre lo que enseña a recolectar a mano, como la nave estrellada). Dónde va cada cosa lo decide `crate::shop::ShopLayout`.

- [`draw_shop`](shop.rs) — Pinta el panel con sus pestañas (en un taller, «Herramientas» y «Mejorar»), las filas visibles, la cartera y el mensaje del último trato.
- [`draw_market_marks`](shop.rs) — El icono que flota sobre cada mercado en pantalla (y la mano sobre la nave, siempre visible), con su vaivén.
- [`draw_wallet`](shop.rs) — La cartera en la esquina: moneda y cuenta; con una meta (`GoalView`) suma, dentro de la misma etiqueta, el icono de la próxima herramienta y una barra fina (`progress`, `progress_fill`) que se llena al ahorrar. Sin texto ni piezas nuevas del kit, para no tapar el mundo. Con cualquier menú abierto no se pinta. Sin reloj (`lacks_clock`) se corre a la esquina izquierda.

### `draw.rs`

- [`draw_clay_stick`](draw.rs) — Pinta el joystick táctil flotante con el kit: la base y el mando (rojo en carrera) y, si hay algo al alcance, su herramienta sobre el mando, que se balancea mientras el joystick quieto recolecta. Invisible mientras el stick descansa idle. No-op si no hay dedo.
  - Firma: `pub(crate) fn draw_clay_stick( skin: &ClaySkin, view: &StickView, tool: Option<&str>, clock_ms: f64, ) {`
- [`draw_clay_hud`](draw.rs) — Pinta la barra de progreso con el material que va a soltar arriba del jugador, el panel y los slots, el botón de acción, el globo de aviso y los números voladores. Dibuja la mochila cerrada o abierta según el estado del inventario táctil. La pieza `progress` es el fondo oscuro de la barra y `progress_fill` se estira dentro de su contorno según el avance.
  - Firma: `pub(crate) fn draw_clay_hud(skin: &ClaySkin, hud: &ClayHud, frame: &UiFrame, layout: &HudLayout) {`

### Minimapa y brújula

La mochila, la brújula y el reloj se pintan antes que el panel de la mochila, y el que quedaría a medias bajo el panel abierto no se pinta (`in_the_clear`).

- `minimap.rs` — La imagen del minimapa: `paint` pinta el `iso::minimap::MapGrid` (el terreno alrededor del jugador, radio `RADIUS`) con los colores `--ac-map-*` del kit (la hierba de un bioma nevado es nieve, `--ac-map-snow`, y el hielo `--ac-map-ice`), más claro cuanto más alto (`shade`), y `Refresh` decide cuándo repintar (al cambiar de columna o cada 600 ms por si cargan chunks). `MinimapView` guarda la textura. Puro y probado en `minimap.test.rs`.
- `minimap_draw.rs` — `draw_compass` (botón `compass` bajo la mochila, hundido con el mapa visible) y `draw_minimap`: la textura girada un octavo de vuelta (+x sube a la derecha, como la vista isométrica) bajo el aro `minimap_frame`, las marcas de los edificios sobre su sitio (`market_mark` con la moneda en los mercados, `smithy_mark` con el martillo en las herrerías, `ship_mark` con la nave modelada en Blender y una marca por torre (`dart_tower_mark`, `boulder_tower_mark`, `flame_tower_mark`, `resin_totem_mark` y `amber_spire_mark`, cada una con su icono de Blender) que construyó el jugador) y la marca `minimap_pin` en el centro y la columna del jugador debajo (`minimap.position` en i18n).
- `clock.rs` — La imagen del reloj del día: `paint` pinta un cielo redondo con una cuña por fase (colores `--ac-phase-*`, `Palette::phases`), el mediodía arriba y la medianoche abajo, con la fase vigente a todo color y las demás atenuadas; `DialView` guarda la textura y la repinta solo al cambiar de fase. Puro y probado en `clock.test.rs`.
- `clock_draw.rs` — `draw_clock_button` (`clock_button`, un reloj de alarma 3D azul en la esquina superior izquierda y del tamaño de la brújula; `clock_button_open` y hundido con el dial visible) y `draw_dial`: el cielo bajo el aro `clock_frame`, el sol o la luna (`clock_sun`, `clock_moon`) en su sitio de la hora (`iso::time::body_direction`) y, debajo, la hora y el nombre de la fase (`clock.reading`, `clock.phase.*` en i18n). El dial va debajo del botón (`HudLayout::dial`) y la cartera de monedas se corre a su derecha (`wallet_origin`); sin reloj en la mochila la cartera ocupa la esquina izquierda.
- El reloj se enciende con su botón o la tecla `C` (`ClayHud::toggle_clock`, `update_clock`), solo si no hay un menú abierto, y como el minimapa no es un menú; cualquier menú abierto lo oculta (`keep_one_menu`). En táctil su botón bloquea el toque como la brújula. Las escenas lo muestran con `{ "clock": "open" }` (`scenes/pr-day-dial.json`).
- El minimapa se enciende con la brújula o la tecla `M` (`ClayHud::toggle_minimap`, `update_minimap`), solo si no hay un menú abierto, y no es un menú: el jugador sigue moviéndose y actuando. En táctil la brújula bloquea el toque como la mochila (`Game` → `set_ui_blocks`). Las escenas lo muestran con `{ "minimap": "open" }`.

### Inventario (mochila)

- `pack.rs` — Dónde va el panel de la mochila: una caja en el centro de la pantalla, como la del mercado, con tres pestañas («Objetos», «Herramientas» y «Construir», cuyas filas `build_rows` y su pie, `build_back`, `build_less` y `build_more`, llena el combate, y `build_press_at` dice qué se tocó; las listas de filas pasan a dos columnas cuando la pantalla es baja o no caben en una, `list_shape`), la X para cerrar, y debajo los slots en cuadrícula con la tarjeta de información del ítem elegido (`info`, `slot_at`) o las herramientas en filas (`PackLayout::new`, `PackLayout::hit`, `PackTab`, `PackHit`). Puro y probado en `pack.test.rs`.
- `pack_draw.rs` — `draw_pack` la pinta con las piezas del kit (`hotbar`, `shop_row`, `close`, los slots de la barra). Con el panel abierto el icono de la mochila se esconde: la X cierra. Tocar o hacer clic en una pestaña la muestra; tocar la X o fuera del panel cierra (`ClayHud::update_inventory`). En «Objetos», tocar un slot lo elige (`ClayHud::picked`; otro toque lo suelta) y la tarjeta de abajo dice su nombre, rareza y cuántos lleva (`draw_info`).
- Mientras el panel o la tienda están abiertos el jugador no se mueve ni actúa (`Game::menu_open`) y el mundo se desenfoca detrás; los iconos flotantes de los mercados se dibujan dentro de la escena para que ese blur también los alcance. En escritorio es igual: la barra de slots de siempre se retiró y el inventario es el icono de la mochila (arriba a la derecha) que abre este mismo panel con un clic, con la tecla `I` (que también lo cierra) y `Esc` lo cierra. El botón de acción se esconde mientras el panel está abierto.

### `text.rs`

Cómo se escribe cualquier texto que pueda no caber: **primero más líneas, después letra más pequeña**. Nadie más encoge texto.

- `TextBlock::fit(skin, texto, tamaño, (ancho, alto))` — Parte el texto en líneas a su tamaño y solo lo encoge (hasta `SHRINKS`) si esas líneas no caben en el alto; `height`, `width` y `draw` lo colocan.
- `draw_text_in` — Un texto centrado en el alto de una caja, a la izquierda o en el medio (`Align`).
- `draw_text_pair` — Un nombre y lo que se cuenta debajo, juntos en una caja (filas de tienda y herramientas).
- `wrap_lines` — El corte en líneas, puro; también lo usa la pantalla de carga.

### Toasts

- `toast.rs` — Notas breves con icono que bajan desde arriba, se quedan `LIFE_MS` (2,8 s) y se desvanecen solas. `Toasts::push(Toast)` las muestra (máximo cuatro; la más vieja sale), `advance(frame_ms)` las envejece, `toast_pose(age_ms)` da su opacidad y desplazamiento. `Toast::new(icono, texto)` (todo toast que se ve aparta el resto de la interfaz: `Toasts::clears_hud`) + `with_coins(monto, ganadas)` + `warning()`. El icono es un item (`ToastIcon::Item`) o una pieza del kit (`ToastIcon::Piece`, p. ej. las herramientas). Cualquier parte del juego puede lanzar una: `game.toasts.push(…)`. Lo puro va probado en `toast.test.rs`.
- `combat_draw.rs` — Pinta lo del combate con piezas del kit: `draw_bars` (vida, `progress_life`, y la bolita de su estado, `ail_burn`, `ail_venom` o `ail_daze`) y `draw_xp` (experiencia, `progress_xp`), `draw_alert` (la bolita `alert` con un número, sobre la esquina que da `alert_on`: filas y estantes de construir, botón de construir, mochila y su pestaña), `draw_placing` (contorno de la casilla, `cell_free` o `cell_taken`, y los botones `place`, `cancel` y `swap` mientras se elige sitio), `draw_level_menu` (tarjetas de mejora y, la primera vez, una nota que explica para qué sirven) y `draw_builds` (lista de construir y su pie de páginas, con las flechas `page_less` y `page_more`). La disposición y los datos son de [`combat`](../combat/mod.md). En pestañas estrechas `draw_pack` pone un icono en vez del nombre. El botón de construir no lleva cuenta cuando lo que se coloca es gratis (el editor).
- `controls_draw.rs` — `draw_controls` pinta la configuración de las teclas ([`controls`](../controls/mod.md)) con piezas del kit: panel `hotbar`, una fila `shop_row` por acción y sus dos teclas (`key`; `key_accent` la que espera).
- `draw.rs::draw_key_badge` — La tecla de una acción sobre su botón: la chapa redonda `badge` si es una letra y la pieza `key` si es una palabra.
- `glove_draw.rs` — `draw_glove` pinta el guante que enseña a tocar ([`src/guide`](../guide/mod.md)): el stick que arrastra, el aro `touch_ring` donde toca y las manos, de la hoja `items/glove.png` (8 fotogramas, `GLOVE`), espejadas si son izquierdas y giradas si vienen de arriba.
- `keys_draw.rs` — `draw_keys` pinta las teclas (piezas `key` y `key_accent_pressed`) y el ratón (`MICE`: `items/mouse*.png`) con que la guía enseña los controles en escritorio.
- `guide_draw.rs` — `draw_guide` pinta la nota de la guía al pie de la pantalla (piezas `toast` y `close`): icono, hasta dos líneas de texto y una X para quitarla; `chip_close` dice dónde está esa X.
- `tally.rs` — El componente de un material: icono del ítem y «tengo/necesito» en tinta, siempre igual (`draw_tally`, `tally_width`, `draw_tallies`). Lo usan la lista de construir, el diálogo de niveles y la pestaña «Mejorar» de la tienda; ninguno escribe el nombre del ítem ni pinta en otro color.
- `owned_draw.rs` — `draw_owned` pinta los botones sobre lo construido (piezas `raise` y `raze`, esta última nunca sobre la nave, con sus `*_pressed`, y la bolita `alert` cuando ya alcanza para mejorar) y `draw_levels` el diálogo de mejoras: una columna por nivel con su dibujo, lo que da y sus materiales, y el botón de abajo. Los materiales se escriben «tengo/necesito» (`Price::tally`), siempre en tinta, sin rojo, y el botón de mejorar solo se apaga. La disposición es de [`combat`](../combat/mod.md).
- Ningún icono es plano: cada uno es un objeto renderizado de frente (regla en [`UI-KIT.md`](../../docs/UI-KIT.md)); la X de cerrar es la pieza `close`, no una letra.
- La mochila se sacude con `motion::shake_angle` mientras `ClayHud::news` lo pide (algo nuevo que construir, [`combat`](../combat/mod.md)).
- `menu_draw.rs` — `draw_maker_menu` pinta los menús del editor `/maker` (engranaje, panel, fichas, fichas con la vista previa del sprite, campo de búsqueda, interruptores y teclas) desde los `Widget` que dispone `maker::menu`, con las piezas `gear`, `hotbar`, `shop_row*`, `slot*`, `field*`, `switch_*`, `key*` y `close` del kit; la vista previa sale del atlas con `SpriteAtlas::draw`. Sin kit cae a rectángulos simples.
- `toast_draw.rs` — `draw_toasts` las pinta de arriba abajo, centradas, con las piezas `toast` (crema) y `toast_warning` (roja) del kit. Un texto largo ocupa hasta tres líneas y la nota crece con él (`toast_height`). Hoy las usa la tienda al vender y comprar.

### `signin_draw.rs`

- [`SignInChoice`](signin_draw.rs), [`SignInPicker`](signin_draw.rs) — Lo que se elige en el diálogo de Google (continuar o «Ahora no») y quien lo lee: un toque cuenta si empieza y acaba en el mismo botón.
- [`draw_sign_in`](signin_draw.rs) — Pinta el diálogo (`shop_row` de panel, `key_accent` y `key` de botones) en lugar de los botones del menú principal, cuando el jugador toca la cuenta de invitado o el disco.
- El inicio (`loading.rs`) suma «Continuar» (arriba de la pila, con `key_accent`), y con guardado online la línea de la cuenta y su botón arriba (`ModeSet`, `Mode::Account`: «Cerrar sesión» con cuenta, «Cuenta de invitado» de invitado) y, solo de invitado, el disco (`save`, `save_pressed`, un objeto de Blender `vox_icons.py: save`) a su lado (`Mode::Save`).
- La nota del menú de mejoras lleva a la izquierda el icono del botón de mejorar (`draw_hint`).
