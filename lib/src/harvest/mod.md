# Harvest (cliente)

La vista de la recolección: las piezas-item en el suelo, lanzadas desde lo derribado y flotando sobre su sombra (`drop_view.rs`), la sacudida de lo golpeado y las ráfagas de astillas (`impact.rs`), las piezas que salen despedidas cuando lo golpeado cae (`debris_view.rs`), la barra de slots del inventario (abajo en el centro; con controles táctiles, un icono de mochila arriba), la barra de progreso mientras se trabaja, encima de la entidad que se está cosechando, y la nota de lo ganado (`+3 Madera`) durante `GAIN_NOTE_MS`.

Las reglas viven en `iso::harvest`, `iso::inventory` e `iso::items`; el paso fijo que las corre es `Game::step_harvest` (`src/game/frame.rs`) y el guardado de lo que lleva el jugador es `save::snapshot_of`. Esta carpeta solo traduce el estado a pantalla. Es entrada de juego, no overlay: se pinta en todas las rutas que juegan el mundo (también `/` y las corridas guionizadas, antes de escribir las capturas) y no en `/maker`. Los textos van sin tildes porque la fuente por defecto de Macroquad no las dibuja.

La hotbar, el globo de aviso, la nota y las ganancias los pinta el HUD de arcilla y cómic ([`ui`](../ui/mod.md), ver [`docs/UI-KIT.md`](../../docs/UI-KIT.md)), igual en nativo y en web: `hud_frame.rs` traduce el estado a lo que ese HUD dibuja, y `draw_hotbar` queda solo para cuando faltan las piezas exportadas (`content/ui/`).

`draw_hotbar` solo pinta con Macroquad y no tiene test: se comprueba con `scenes/pr-harvest.json` (excepción de GPU de `FILE_STRUCTURE.md`); la geometría, las etiquetas y la barra de progreso son puros y se prueban en `hotbar.test.rs`.

**Explosión** (`debris_view.rs`): al caer una entidad, `Game::step_harvest` busca sus piezas por su sprite (`Game::entity_parts`, de `content/json/entity-parts.json`) y llama a `DebrisView::spawn`; `Game::collect_dust` la envejece con el tiempo real del fotograma y encola el sprite de cada pieza (`SpriteDraw::whole` con el alfa de la pose, encogido sobre su pie, ordenado por `scene_key` donde está en ese momento; si el atlas no tiene el sprite, se salta). El movimiento es de `iso::debris`; aquí solo se colocan las piezas (`Blast::placed`, pura y probada en `debris_view.test.rs`) y se dibujan. Hasta `MAX_BLASTS` entidades a la vez. El suelo de las piezas es la base de la entidad: si caen sobre un terreno a otro nivel se ven a la altura de esa base.

**Construcción** (`assembly.rs`, experimental): lo contrario de la explosión. `DebrisView::assemble` recibe una entidad ya sacada del mundo y sus piezas; `Assembly` las hace volar hacia su sitio con `iso::debris::build_pose_at` (de abajo arriba) y, cuando aterriza la última, `DebrisView::take_built` la devuelve para que `collect_dust` la ponga de nuevo en el mundo con `put_entity`. Hasta entonces solo se ven las piezas. Se dispara desde las escenas con el paso `build` (escena `scenes/pr-tree-build.json`); el juego no lo usa todavía.

**Jugo de la recolección:** `combo.rs` (cada recogida sube el chime por la escala `LADDER`; tras `COMBO_WINDOW_MS` sin recoger vuelve al tono base; `AudioService::play_pitched`, con copias remuestreadas del WAV en `services/pitch.rs` al cargar, porque Macroquad no tiene velocidad de reproducción) y el imán de los drops (`iso::drops::MAGNET_REACH`, `draw_in`), que `DropViews` suaviza al dibujar (`GLIDE_MS`) con una estela constante de `TRAIL_LEN` fantasmas. Escena: `scenes/pr-harvest-juice.json`.

## Catálogo de API pública

### `assembly.rs`

#### Funciones y métodos

- [`Assembly::new`](assembly.rs) — La construcción de `entity`, hecha de `parts`, sobre la casilla centrada en `origin` y el bloque `base`.
  - Firma: `pub(crate) fn new( entity: Entity, parts: &EntityParts, origin: [f64; 2], base: f64, seed: u64, ) -> Self {`
- [`Assembly::age`](assembly.rs) — Envejece la construcción `elapsed_ms` de tiempo real.
  - Firma: `pub(crate) fn age(&mut self, elapsed_ms: f64) {`
- [`Assembly::done`](assembly.rs) — Si todas las piezas han aterrizado en su sitio.
  - Firma: `pub(crate) fn done(&self) -> bool {`
- [`Assembly::into_entity`](assembly.rs) — La entidad que levanta la construcción, para devolverla al mundo al acabar.
  - Firma: `pub(crate) fn into_entity(self) -> Entity {`
- [`Assembly::placed`](assembly.rs) — Cada pieza que ya salió, puesta donde la lleva la construcción.
  - Firma: `pub(crate) fn placed(&self) -> Vec<Placed> {`

#### Tipos

- [`Assembly`](assembly.rs) — Una entidad que sube de sus propios escombros.
  - Declaración: `pub(crate) struct Assembly { .. }`

### `hotbar.rs`

#### Funciones y métodos

- [`slot_rects`](hotbar.rs) — Los cuadrados de `capacity` slots en una fila centrada abajo, encogidos si la fila no cabe entre los márgenes.
  - Firma: `pub(crate) fn slot_rects(width: f32, height: f32, capacity: usize) -> Vec<SlotRect> {`
- [`slot_label`](hotbar.rs) — Nombre y cantidad de una pila tal como los escribe el slot.
  - Firma: `pub(crate) fn slot_label(stack: &ItemStack, items: &ItemCatalog) -> (String, String) {`
- [`prompt`](hotbar.rs) — La barra de progreso del harvest mientras está en marcha, con su fracción hecha.
  - Firma: `pub(crate) fn prompt(status: &HarvestStatus) -> Option<Prompt> {`
- [`gain_text`](hotbar.rs) — La nota de lo que dio una recolección, una entrada por rendimiento.
  - Firma: `pub(crate) fn gain_text(yields: &[HarvestYield], items: &ItemCatalog) -> String {`
- [`draw_hotbar`](hotbar.rs) — Pinta los slots, la barra de progreso mientras se trabaja y la nota.
  - Firma: `pub(crate) fn draw_hotbar( carried: &Carried, items: &ItemCatalog, prompt: Option<&Prompt>, note: Option<&str>, ) {`

#### Constantes

- [`SLOT_SIZE`](hotbar.rs) — Lado máximo de un slot en píxeles. `pub(crate) const SLOT_SIZE: f32 = 54.0;`
- [`SLOT_GAP`](hotbar.rs) — Separación entre slots. `pub(crate) const SLOT_GAP: f32 = 6.0;`
- [`SLOT_MARGIN`](hotbar.rs) — Margen entre la barra y los bordes de la pantalla. `pub(crate) const SLOT_MARGIN: f32 = 24.0;`
- [`GAIN_NOTE_MS`](hotbar.rs) — Cuánto dura la nota de una recolección. `pub(crate) const GAIN_NOTE_MS: f64 = 1600.0;`

#### Tipos

- [`SlotRect`](hotbar.rs) — El cuadrado de un slot en pantalla.
- [`Prompt`](hotbar.rs) — La barra de progreso del harvest mientras está en marcha (su fracción hecha).

### `hud_frame.rs`

Lo que el HUD sabe de la recolección. Puro; se prueba en `hud_frame.test.rs`.

- [`hud_frame`](hud_frame.rs) — El fotograma del HUD: cada slot con id, nombre y cantidad; la acción del `HarvestStatus` con herramienta (`Talar`/`axe`, `Picar`/`pickaxe`, `Atrapar`/`net`, `Recoger`/`hand`, según la regla); el progreso en centésimas mientras se trabaja, el punto arriba del jugador donde satan y el material que va a soltar (el primer rendimiento del target, nombre del `ItemDef`); de la nota solo pasa «Inventario lleno», porque las ganancias van aparte.
  - Firma: `pub(crate) fn hud_frame( carried: &Carried, items: &ItemCatalog, status: &HarvestStatus, note: Option<&str>, touch: bool, progress_at: Option<(f32, f32)>, ) -> UiFrame {`
- [`gains`](hud_frame.rs) — Una ganancia por depósito en un slot, con su índice, el ítem, la cantidad y el punto de salida.
  - Firma: `pub(crate) fn gains(stacks: &[StackGain], items: &ItemCatalog, at: (f32, f32)) -> Vec<UiGain> {`
- [`screen_share`](hud_frame.rs) — Un punto de pantalla como fracción del ancho y el alto, recortado a la pantalla; el centro si la pantalla no tiene tamaño.
  - Firma: `pub(crate) fn screen_share(x: f64, y: f64, width: f32, height: f32) -> (f32, f32) {`

### `impact.rs`

Lo que un golpe hace a la vista. `Game::step_harvest` le pasa a `Impacts::notice` la cuenta de golpes del recolector, lo golpeado, lo derribado en ese paso y el color del item que da; un golpe nuevo sacude la entidad (`SHAKE_MS`, `SHAKE_AMPLITUDE` del ancho de la casilla, `SHAKE_SWINGS` vaivenes que se apagan) y deja una ráfaga pendiente; un derribo deja una ráfaga grande. `notice` devuelve el `Blow` que notó y `step_harvest` lo hace sonar (`HarvestHit` o `HarvestFell`). La escena corre el ancla de la entidad con `shake_of` al colocarla y entrega las ráfagas al polvo (`DustPuffs::chip`). Todo es puro y se prueba en `impact.test.rs`.

- [`shake_offset`](impact.rs) — Desplazamiento lateral de un sprite que se sacude, en partes del ancho de la casilla: un seno que empieza y acaba quieto y se apaga.
  - Firma: `pub(crate) fn shake_offset(left_ms: f64) -> f64 {`
- [`Impacts::notice`](impact.rs) — Nota un golpe o un derribo nuevos: sacude el objetivo y deja la ráfaga pendiente.
  - Firma: `pub(crate) fn notice( &mut self, strikes: u64, struck: Option<&HarvestTarget>, felled: Option<&HarvestTarget>, color: Option<u32>, ) -> Option<Blow> {`
- [`Impacts::advance`](impact.rs) — Envejece la sacudida.
  - Firma: `pub(crate) fn advance(&mut self, elapsed_ms: f64) {`
- [`Impacts::shake_of`](impact.rs) — El desplazamiento de una entidad mientras se sacude.
  - Firma: `pub(crate) fn shake_of(&self, id: &str) -> Option<f64> {`
- [`Impacts::take_bursts`](impact.rs) — Las ráfagas pendientes, vaciadas.
  - Firma: `pub(crate) fn take_bursts(&mut self) -> Vec<Burst> {`
- [`SHAKE_MS`](impact.rs), [`SHAKE_AMPLITUDE`](impact.rs), [`SHAKE_SWINGS`](impact.rs) — Duración, amplitud y vaivenes de la sacudida.
- [`Burst`](impact.rs) — Una ráfaga pendiente: ancla, bloque, color y si es un derribo.
- [`Blow`](impact.rs) — Lo que hizo el golpe de un paso, para su sonido: `Strike` o `Felled`.
- [`Impacts`](impact.rs) — Sacudida y ráfagas en vuelo.

### `drop_view.rs`

Cómo se ve una pieza-item en el suelo. Al aparecer vuela en arco desde lo que lo soltó hasta donde cae (`TOSS_MS`, `TOSS_HEIGHT`) hasta `PIECE_HOVER` sobre el suelo y luego sube y baja un poco (`BOB_LIFT`, `BOB_MS`, con una fase por id para que no floten todos a la vez). `DropViews` lleva cuánto lleva cada uno en el suelo; los que ya estaban al abrir la partida no vuelan (`DropViews::landed`). `Game::collect_drops` (`src/game/scene.rs`) dibuja cada pieza con su sprite de Blender (`Drop::piece`, el mismo `debris/p_<hash>` de la explosión) sobre una sombra pequeña (`DROP_SHADOW_SCALE` de la del jugador), ordenado con las figuras. Las reglas de movimiento son puras y se prueban en `drop_view.test.rs`.

- [`toss`](drop_view.rs) — Dónde se dibuja un montón y a qué altura, `age_ms` después de caer.
  - Firma: `pub(crate) fn toss(age_ms: f64, drop: &Drop) -> DropPose {`
- [`DropViews::landed`](drop_view.rs) — Vistas de montones que ya estaban en el suelo: ninguno vuela.
  - Firma: `pub(crate) fn landed(drops: &[Drop]) -> Self {`
- [`DropViews::advance`](drop_view.rs) — Envejece los montones; uno nuevo empieza a volar y uno que ya no está se olvida. Devuelve cuántos terminaron su vuelo en esa llamada, y `collect_drops` hace sonar `ItemDrop` si fue alguno.
  - Firma: `pub(crate) fn advance(&mut self, elapsed_ms: f64, drops: &[Drop]) -> usize {`
- [`DropViews::age`](drop_view.rs) — Cuánto lleva un montón en el suelo.
  - Firma: `pub(crate) fn age(&self, id: u64) -> f64 {`
- [`TOSS_MS`](drop_view.rs), [`TOSS_HEIGHT`](drop_view.rs), [`BOB_LIFT`](drop_view.rs), [`BOB_MS`](drop_view.rs) — Duración y altura del lanzamiento, y altura y periodo del vaivén.
- [`DropPose`](drop_view.rs) — Dónde se dibuja un montón: su punto en el suelo y su altura.
- [`DropViews`](drop_view.rs) — Cuánto lleva cada montón en el suelo.

**Mano de enseñanza (`marked`).** Una regla con `marked` pone sobre la entidad la pieza `harvest_mark` (una mano), siempre visible, que se dibuja con los iconos de los mercados (`MarketMark::always`). La nave estrellada la lleva: a mano suelta sus alerones y propulsores y la nave entera explota en sus piezas.
