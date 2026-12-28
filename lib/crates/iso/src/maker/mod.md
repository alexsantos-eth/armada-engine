# Maker

Este dominio contiene las **reglas del editor de mundo**: el pincel que el editor tiene en la mano, qué cambia un trazo, qué columna hay bajo el puntero y cómo se deshace lo último. No pinta nada ni lee el teclado: el cliente (`src/maker/`) traduce puntero, teclas y clics del panel a estas reglas, de modo que cada decisión del editor se prueba sin ventana ni GPU.

El editor trabaja sobre **un solo chunk**, el que carga la ruta `/maker` (`MAKER_CHUNK` en `src/game/config.rs`): el cliente lo materializa plano con `terrain::flat_chunk` y lo inyecta con `ChunkManager::load_columns`, sin pasar por la generación ni por el streaming.

Tres clases de cambio, deliberadamente separadas:

- **Terreno**: el trazo escribe por `ChunkManager::edit_column`. El contrato de la columna manda — agua solo por debajo de la orilla —, así que bajar una columna al nivel −1 la convierte en agua y subirla de vuelta a 0 la deja en arena.
- **Vestido** (`Dressing`): los tintes y las variantes de hierba no viven en la columna, sino en un mapa de excepciones por casilla —el `CellMap` del propio dominio, agrupado por chunk, que es lo que recorrerá el guardado de un chunk editado— y responde **antes** que el ruido. Un mundo jugado lleva ese mapa vacío y todo lo decide el ruido, como siempre; `TerrainLook` consulta el mapa solo cuando no está vacío.
- **Entidades**: el trazo valida con `entities::placement_by_hand` (superficies, un único nivel bajo la huella y la ocupación; sin la regla de separación entre iguales, que es de la colocación generada) y la pone con `ChunkManager::put_entity`.

El **giro** de una entidad no es una rotación del sprite: el contenido trae pares por eje (`mead_hall_x` / `mead_hall_y`, `boathouse_x` / `boathouse_y`), así que girar es moverse al hermano del catálogo (`turned_blueprint`). Un blueprint sin eje en el nombre no gira.

Los nombres de las herramientas y de los materiales en pantalla **no viven aquí**: el idioma del overlay es del cliente (`src/maker/panel.rs`), y este dominio solo expone las herramientas y su orden.

El historial guarda una copia del chunk (columnas, entidades y vestido) antes de cada trazo; deshacer la vuelve a escribir. El cliente avisa a las sombras horneadas (`ShadowScene::forget`) cuando un trazo cambió el terreno o las entidades.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `brush.rs`

#### Tipos y constantes

- [`MakerTool`](brush.rs) — La herramienta de un trazo: `Raise`, `Lower`, `Surface`, `Tint`, `Top`, `Place`, `Erase`.
  - Declaración: `pub enum MakerTool { Raise, Lower, Surface, Tint, Top, Place, Erase }`
- [`MAKER_TOOLS`](brush.rs) — Las herramientas en el orden en que el panel las lista.
  - Firma: `pub const MAKER_TOOLS: [MakerTool; 7]`
- [`MAKER_SURFACES`](brush.rs) — Los materiales que puede pintar un trazo, en el orden del panel.
  - Firma: `pub const MAKER_SURFACES: [TerrainMaterial; 6]`
- [`MakerBrush`](brush.rs) — La herramienta en la mano y sus elecciones: material, zona de tinte, variante de hierba e índice de blueprint.
  - Declaración: `pub struct MakerBrush { pub tool: MakerTool, pub surface: TerrainMaterial, pub tint: usize, pub top: Option<usize>, pub blueprint: usize }`

#### Funciones y métodos

- [`turn`](brush.rs) — Mueve el blueprint en la mano a su hermano del otro eje; indica si el catálogo tenía uno.
  - Firma: `pub fn turn(&mut self, catalog: &EntityCatalog) -> bool {`
- [`turned_blueprint`](brush.rs) — El nombre con su segmento de eje cambiado (`mead_hall_x` → `mead_hall_y`); `None` si no lleva eje.
  - Firma: `pub fn turned_blueprint(id: &str) -> Option<String> {`

### `dressing.rs`

#### Tipos

- [`Dressing`](dressing.rs) — Las excepciones de vestido por casilla: zona de color y variante de hierba elegidas a mano.
  - Declaración: `pub struct Dressing { cells: CellMap<CellDressing> }`

#### Funciones y métodos

- [`is_empty`](dressing.rs) — Si no se ha sobrescrito nada, de modo que todo lo decide el ruido.
  - Firma: `pub fn is_empty(&self) -> bool {`
- [`tint`](dressing.rs) — La zona de color elegida para la casilla, o `None` si sigue mandando el ruido.
  - Firma: `pub fn tint(&self, cell: WorldCoord) -> Option<usize> {`
- [`set_tint`](dressing.rs) — Elige la zona de color de la casilla; `None` la devuelve al ruido.
  - Firma: `pub fn set_tint(&mut self, cell: WorldCoord, zone: Option<usize>) {`
- [`top`](dressing.rs) — Qué crece en la casilla: `None` lo decide el ruido, `Some(None)` es bloque plano, `Some(Some(top))` la variante elegida.
  - Firma: `pub fn top(&self, cell: WorldCoord) -> Option<Option<usize>> {`
- [`set_top`](dressing.rs) — Elige qué crece en la casilla; `None` la devuelve al ruido.
  - Firma: `pub fn set_top(&mut self, cell: WorldCoord, top: Option<Option<usize>>) {`
- [`clear`](dressing.rs) — Borra todas las excepciones de la casilla e indica si tenía alguna.
  - Firma: `pub fn clear(&mut self, cell: WorldCoord) -> bool {`

### `edit.rs`

#### Tipos y constantes

- [`MAKER_MIN_ELEVATION`](edit.rs) — Nivel más bajo al que un trazo puede hundir una columna (−3).
  - Firma: `pub const MAKER_MIN_ELEVATION: i32 = -3;`
- [`MAKER_MAX_ELEVATION`](edit.rs) — Nivel más alto al que un trazo puede subir una columna (8).
  - Firma: `pub const MAKER_MAX_ELEVATION: i32 = 8;`
- [`MakerStroke`](edit.rs) — Qué cambió un trazo: `Nothing`, `Terrain`, `Dressing` o `Entities`.
  - Declaración: `pub enum MakerStroke { Nothing, Terrain, Dressing, Entities }`

#### Funciones y métodos

- [`apply_brush`](edit.rs) — Aplica el pincel a una casilla y responde qué cambió; una casilla sin columna no cambia nada.
  - Firma: `pub fn apply_brush( manager: &mut ChunkManager, dressing: &mut Dressing, brush: &MakerBrush, at: WorldCoord, ) -> MakerStroke {`

### `history.rs`

#### Tipos

- [`ChunkSnapshot`](history.rs) — Todo lo que guarda un chunk editado: columnas, entidades y vestido.
  - Declaración: `pub struct ChunkSnapshot { columns: Vec<TerrainColumn>, entities: Vec<Entity>, dressing: Dressing }`
- [`History`](history.rs) — Los pasos dados, el más nuevo al final, hasta un límite.
  - Declaración: `pub struct History { steps: Vec<ChunkSnapshot>, limit: usize }`

#### Funciones y métodos

- [`snapshot`](history.rs) — Lee el estado de un chunk, o `None` si el mundo nunca lo cargó.
  - Firma: `pub fn snapshot( manager: &ChunkManager, dressing: &Dressing, coord: ChunkCoord, ) -> Option<ChunkSnapshot> {`
- [`restore`](history.rs) — Vuelve a escribir un paso sobre el chunk e indica si el mundo seguía teniéndolo.
  - Firma: `pub fn restore( manager: &mut ChunkManager, dressing: &mut Dressing, coord: ChunkCoord, step: ChunkSnapshot, ) -> bool {`
- [`new`](history.rs) — Un historial que conserva como máximo `limit` pasos.
  - Firma: `pub fn new(limit: usize) -> Self {`
- [`record`](history.rs) — Guarda un paso y olvida el más antiguo al llegar al límite.
  - Firma: `pub fn record(&mut self, step: ChunkSnapshot) {`
- [`undo`](history.rs) — Saca el paso más nuevo, o `None` si no queda nada que deshacer.
  - Firma: `pub fn undo(&mut self) -> Option<ChunkSnapshot> {`
- [`len`](history.rs) — Cuántos pasos se pueden deshacer todavía.
  - Firma: `pub fn len(&self) -> usize {`
- [`is_empty`](history.rs) — Si no queda nada que deshacer.
  - Firma: `pub fn is_empty(&self) -> bool {`
- [`ChunkSnapshot::coord`](history.rs) — El chunk del que se tomó esta instantánea.
  - Firma: `pub fn coord(&self) -> ChunkCoord {`

### `picking.rs`

#### Funciones y métodos

- [`pick_column`](picking.rs) — La columna bajo un punto de pantalla: busca del nivel más alto al más bajo, porque las cimas altas tapan el suelo que tienen detrás.
  - Firma: `pub fn pick_column( point: ScreenPoint, projection: ProjectionConfig, levels: RangeInclusive<i32>, at: impl Fn(WorldCoord) -> Option<i32>, ) -> Option<WorldCoord> {`

### `browse.rs`

La búsqueda en el catálogo para el selector de entidades del editor: unas 150 entradas se encuentran por nombre o por categoría, y los pares de ejes (`mead_hall_x` / `mead_hall_y`) salen una sola vez.

- [`ENTITY_CATEGORIES`](browse.rs) — Las seis categorías del selector (Casas, Árboles, Playa, Campo, Páramo, Animados), cada una con las carpetas de arte que agrupa (las defensas de `defence/` van en Casas).
- [`category_of`](browse.rs) — La categoría de un blueprint, por la carpeta de su sprite.
  - Firma: `pub fn category_of(blueprint: &EntityBlueprint) -> usize {`
- [`display_name`](browse.rs) — Un id escrito para leerse: `hut_moss` → `Hut moss`.
  - Firma: `pub fn display_name(id: &str) -> String {`
- [`listed_index`](browse.rs) — La entrada de la lista que representa un blueprint: el primer eje de su par, para que la elección en mano se ilumine girada o no.
  - Firma: `pub fn listed_index(catalog: &EntityCatalog, index: usize) -> usize {`
- [`browse_entities`](browse.rs) — Los blueprints que lista el selector para una búsqueda y una categoría: cada palabra (separada por espacios o `_`) debe estar en el id o en la etiqueta de la categoría, sin distinguir mayúsculas.
  - Firma: `pub fn browse_entities( catalog: &EntityCatalog, query: &str, category: Option<usize>, ) -> Vec<usize> {`

#### Funciones y métodos

- [`EntityCategory::label`](browse.rs) — Lo que dice la etiqueta, en el idioma actual.
  - Firma: `pub fn label(&self) -> String {`

## Detalles de implementación

### `dressing.rs`

#### Tipos internos

- [`CellDressing`](dressing.rs) — Con qué se vistió una casilla a mano: su zona de color y lo que crece; una entrada vacía se borra del mapa.
  - Declaración: `struct CellDressing { tint: Option<usize>, top: Option<Option<usize>> }`

### `edit.rs`

#### Funciones internas

- [`surface_at`](edit.rs) — La superficie que admite una columna en un nivel: agua por debajo de la orilla, arena cuando se pide agua en seco, el material pedido en el resto.
  - Firma: `fn surface_at(elevation: i32, asked: TerrainMaterial) -> TerrainMaterial {`
