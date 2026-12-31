# Entities

Este dominio define blueprints, instancias de entidades, sus reglas de validación y la colocación determinista sobre el terreno. Reúne los invariantes que permiten que una entidad sea válida antes de que un cliente la represente.

Los blueprints son contratos de datos persistentes y deben conservar compatibilidad de serialización. Las validaciones se concentran aquí para que importadores, generación y edición compartan las mismas reglas.

No contiene sprites, nodos de escena ni efectos visuales. La apariencia y el renderizado se resuelven en los dominios de assets y de cliente.


**Nave del spawn (`crash_site.rs`).** `crashed_ship` (2×2) no sale del WFC (peso 0, que el validador ahora admite): el primer paso del `PlacementPass` la tumba detrás del spawn, el ancla ideal a (-9,-3) y siempre a `KEEPS_OFF` (4) columnas o más del jugador, para que sus botones no salgan al aterrizar (nariz hacia él; `spawn_centre(settlements)`: 4 columnas dentro del extremo de un camino del poblado más cercano al origen, `WorldSettlements::spawn_gate`, para cualquier semilla; `SPAWN_CENTRE` solo si no hay poblado a 3 anillos de sitios), en el primer suelo seco (hierba, arena o tierra) y a un solo nivel que quepa sin cubrir esa columna, buscando hasta 6 columnas alrededor del ancla ideal. Solo decide el chunk que contiene el ancla ideal, así que nunca sale dos veces. `raise_crashed_ship` es la API. Sin escombro suelto alrededor. La nave ya no se recolecta ni se destruye (sin regla en `items.json`); sus piezas `ship_wing` y `ship_engine` siguen en el kit para más adelante.

**Lotes con dueño.** Un lote con `Lot::must` prueba primero ese plano (`lots.rs`); si no cabe, sigue con los de su zona.

**Decoración de 2×2 sin colisión.** `pebble_field`, `stone_garden`, `grass_meadow`, `grass_dry`, `flower_meadow` y `leaf_litter` son blueprints de `length 2 × width 2` con colisión `[0, 0, 0, 0]`: rompen la rejilla de una casilla para dar piedritas, hierba, flores y hojas caídas que se pisan. Salen del WFC con pesos pequeños (`wfc.json`), se ven con `drawUnderPlayer` las planas y se mecen con `sway` las de hierba. Su sprite sale de `vox_models.py`; escena de prueba `lib/scenes/pr-decor-2x2.json`.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

`EntityPlacement` incluye `road_access` (serializado como `roadAccess`): cuando es `true`, la instancia solicita una entrada a la red de caminos materializada por `world` tras el pase de colocación. Si falta, vale `false` y mantiene la compatibilidad del catálogo. También incluye `additional_surfaces` (serializado como `additionalSurfaces`): las superficies sobre las que la casilla ancla puede estar, además de `surfaces[0]`; el resto de la huella conserva sus superficies exigidas. Es cómo un blueprint alcanza los bloques que el pase de colocación nunca ve (los caminos se materializan después; el pase `decor`, tras las carreteras, esquila los `additionalSurfaces` de los blueprints sin colisión —las piedras— sobre el chunk recién tallado). Si falta, vale lista vacía y mantiene la compatibilidad del catálogo. Solo las rocas sin colisión (`rock_small*`) incluyen `path`: las demás se quedan a un costado del camino, y las rocas de arena (`rock_sand*`) solo salen sobre arena.

### `entity.rs`

#### Funciones y métodos

- [`create_entity_id`](entity.rs) — Construye el id por defecto de una entidad generada con su ancla en `(x, y)`.
  - Firma: `pub fn create_entity_id(type_: &str, x: i32, y: i32) -> String {`

- [`new`](entity.rs) — Crea una entidad erguida anclada en `(x, y)` sobre `elevation`, a partir de un blueprint validado.
  - Firma: `pub fn new(x: i32, y: i32, blueprint: &EntityBlueprint, elevation: i32) -> Self {`

- [`restore`](entity.rs) — Restaura una instancia guardada de `blueprint`.
  - Firma: `pub fn restore( x: i32, y: i32, blueprint: &EntityBlueprint, elevation: i32, id: String, color_variant: Option<u32>, metadata: serde_json::Value, ) -> Self {`

- [`built`](entity.rs), [`is_built`](entity.rs) — Marca la instancia como levantada por el jugador (va en su metadata, así que se guarda) y si lo es.

- [`x`](entity.rs) — Columna de mundo ancla de la instancia.
  - Firma: `pub fn x(&self) -> i32 {`

- [`y`](entity.rs) — Fila de mundo ancla de la instancia.
  - Firma: `pub fn y(&self) -> i32 {`

- [`id`](entity.rs) — Id estable de la instancia.
  - Firma: `pub fn id(&self) -> &str {`

- [`type_`](entity.rs) — Id del blueprint del que brota.
  - Firma: `pub fn type_(&self) -> &str {`

- [`walkable`](entity.rs) — Si el blueprint permite pisar su huella.
  - Firma: `pub fn walkable(&self) -> bool {`

- [`elevation`](entity.rs) — Nivel del terreno sobre el que se asienta.
  - Firma: `pub fn elevation(&self) -> i32 {`

- [`height`](entity.rs) — Altura de la instancia en bloques.
  - Firma: `pub fn height(&self) -> i32 {`

- [`length`](entity.rs) — Longitud de la huella en bloques.
  - Firma: `pub fn length(&self) -> i32 {`

- [`width`](entity.rs) — Filas de la huella a lo ancho del eje (`1` = una sola fila); crecen hacia `+y` con el eje `x` y hacia `+x` con el eje `y`.
  - Firma: `pub fn width(&self) -> i32 {`

- [`size`](entity.rs) — Casillas que cubre la huella a lo largo de `x` y de `y`, `(nx, ny)`.
  - Firma: `pub fn size(&self) -> (i32, i32) {`

- [`strips_from_left`](entity.rs) — Si el dibujo se corta en franjas de izquierda a derecha de la pantalla (eje `x`) o de derecha a izquierda (eje `y`).
  - Firma: `pub fn strips_from_left(&self) -> bool {`

- [`length_axis`](entity.rs) — Eje a lo largo del cual se mide `length` (`None` = una casilla).
  - Firma: `pub fn length_axis(&self) -> Option<EntityLengthAxis> {`

- [`road_access`](entity.rs) — Indica si la instancia necesita una entrada conectada a la red de caminos.
  - Firma: `pub fn road_access(&self) -> bool {`

- [`texture_source`](entity.rs) — Sprite del atlas (ruta lógica) que la representa.
  - Firma: `pub fn texture_source(&self) -> &str {`

- [`color_variant`](entity.rs) — Tinte elegido para esta instancia (`None` = la del blueprint).
  - Firma: `pub fn color_variant(&self) -> Option<u32> {`

- [`fire`](entity.rs) — Si la entidad es un fuego que el cliente anima (`asset.fire`).
  - Firma: `pub fn fire(&self) -> bool {`
- [`sway`](entity.rs) — Configuración de mece por viento del blueprint (`None` = rígida).
  - Firma: `pub fn sway(&self) -> Option<&EntitySway> {`

- [`reflection_source`](entity.rs) — Sprite de reflejo propio (`None` = el derivado del sprite).
  - Firma: `pub fn reflection_source(&self) -> Option<&str> {`

- [`metadata`](entity.rs) — Datos de juego de la instancia (opacos al motor).
  - Firma: `pub fn metadata(&self) -> &serde_json::Value {`

- [`collision_at`](entity.rs) — Lado del cuadrado, centrado en la columna `(x, y)`, en el que la entidad bloquea el movimiento. Con `width > 1`, `collision` trae un valor por casilla a lo largo del eje (se repite en cada fila) o uno por casilla de toda la huella, fila a fila desde la del ancla.
  - Firma: `pub fn collision_at(&self, x: i32, y: i32) -> f64 {`

- [`get_entity_footprint`](entity.rs) — Columnas cubiertas por una huella de una fila de `length` bloques anclada en `anchor`, a lo largo de `lengthAxis`
  - Firma: `pub fn get_entity_footprint( anchor: WorldCoord, length: i32, axis: EntityLengthAxis, ) -> Vec<WorldCoord> {`

- [`get_area_footprint`](entity.rs) — Columnas de una huella de `length` bloques a lo largo del eje y `width` filas a lo ancho, anclada en `anchor`, fila a fila (la del ancla primero).
  - Firma: `pub fn get_area_footprint( anchor: WorldCoord, length: i32, width: i32, axis: EntityLengthAxis, ) -> Vec<WorldCoord> {`

- [`get_shape_footprint`](entity.rs) — Columnas que cubre una `EntityShape` anclada en `anchor`.
  - Firma: `pub fn get_shape_footprint(anchor: WorldCoord, shape: &EntityShape) -> Vec<WorldCoord> {`

- [`strip_count`](entity.rs) — Franjas en que se dibuja una huella `(nx, ny)`: una por columna de pantalla que cubre, `nx + ny - 1`.
  - Firma: `pub fn strip_count(size: (i32, i32)) -> i32 {`

- [`strip_origin`](entity.rs) — La casilla (desplazamiento desde el ancla) en cuya columna de pantalla empieza la primera franja.
  - Firma: `pub fn strip_origin(size: (i32, i32), from_left: bool) -> (i32, i32) {`

- [`strip_cells`](entity.rs) — Todas las casillas de la huella (desplazamientos desde el ancla) en la columna de pantalla de la franja `index`, de la más cercana a la cámara a la más lejana; el dibujo de la columna se corta donde se tocan.
  - Firma: `pub fn strip_cells(size: (i32, i32), from_left: bool, index: i32) -> Vec<(i32, i32)> {`

- [`strip_cell`](entity.rs) — La casilla (desplazamiento desde el ancla) que da la clave de profundidad de la franja `index`: la más lejana de su columna, de modo que lo que está dentro de la huella se dibuja sobre las franjas a su altura o delante, y lo de fuera ordena contra la huella entera.
  - Firma: `pub fn strip_cell(size: (i32, i32), from_left: bool, index: i32) -> (i32, i32) {`

- [`get_entity_footprint_for`](entity.rs) — Columnas cubiertas por una entidad.
  - Firma: `pub fn get_entity_footprint_for(entity: &Entity) -> Vec<WorldCoord> {`
- [`Entity::draw_under_player`](entity.rs) — Si el sprite es decoración del suelo, siempre dibujada bajo el jugador.
  - Firma: `pub fn draw_under_player(&self) -> bool {`
- [`Entity::effect`](entity.rs) — Qué anima el cliente sobre el sprite: llamas, un farol, moscas, vapor u hojas.
  - Firma: `pub fn effect(&self) -> Option<EntityEffect> {`
- [`Entity::light`](entity.rs) — Cuánto ilumina su entorno, como parte de lo que ilumina una fogata.
  - Firma: `pub fn light(&self) -> f64 {`
- [`Entity::collision_centre`](entity.rs) — Dónde se centra el cuadrado de colisión de la columna `(x, y)` de la huella, cuando no es el centro de la columna.
  - Firma: `pub fn collision_centre(&self, x: i32, y: i32) -> Option<GridPoint> {`
- [`Entity::collision_squares`](entity.rs), [`CollisionSquare`](entity.rs), [`EntityShape::arms`](blueprint.rs), [`CollisionArm`](blueprint.rs) — Los cuadrados que cierran el paso en una columna. `arms` (`px`, `mx`, `py`, `my`) estira la colisión hasta esos lados de su casilla con el mismo grosor: una cerca (0,3) o un muro (0,45) cierran a lo largo sin ocupar el bloque. Solo para huellas de una casilla.

#### Constantes

- [`MAX_LIGHT`](entity.rs) — Lo más que puede subirse la luz de una entidad, como parte de la de una fogata.
  - Declaración: `pub const MAX_LIGHT: f64 = 7.0;`

### `decor.rs`

#### Funciones y métodos

- [`place_decor`](decor.rs) — Coloca los blueprints sin colisión sobre sus `additionalSurfaces`, sobre las columnas tal como quedan tras tallar los caminos: salta cualquier columna ya ocupada y rueda desde su propio flujo determinista, de modo que las piedras se ponen sobre el camino sin repetir ni solaparse con lo ya en pie. Se aplica después de `connect_roads_into`, sobre las columnas ya talladas.
  - Firma: `pub fn place_decor( columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, ) -> Vec<Entity> {`

#### Constantes internas

- [`DECOR_DENSITY`](decor.rs) — Columnas por instancia de un blueprint, de media, sobre las superficies adicionales.

### `greenery.rs`

#### Funciones y métodos

- [`plant_greens`](greenery.rs) — Siembra la vegetación de las zonas de poblado que cubren `columns`: primero el patio de cada edificio, después el esparcido azul del suelo libre, y devuelve lo que creció en orden de plantado. Sin biomas no crece nada, porque las especies salen del bioma de debajo.
  - Firma: `pub fn plant_greens( columns: &[TerrainColumn], catalog: &EntityCatalog, standing: &[Entity], placed: &mut SpatialIndex<Entity>, content: GreensContent<'_>, ) -> Vec<Entity> {`

#### Tipos

- [`GreensContent`](greenery.rs) — Lo que el pase lee aparte del terreno: los asentamientos cuyas zonas dicen dónde y cuánto crece, los biomas de los que salen las especies y la semilla de sus tiradas.
  - Declaración: `pub struct GreensContent<'a> { pub settlements: &'a WorldSettlements, pub biomes: Option<&'a WorldBiomes>, pub seed: u64, }`

### `lots.rs`

#### Funciones y métodos

- [`raise_lots`](lots.rs) — Levanta un edificio (o un bosquete o decoración en un parque) en cada lote de poblado cuya casilla de fondo cae en `columns`, y viste con el `plot` del contenido las casillas libres de los lotes de 2×2; una manzana no levanta más de `MAX_SHOPS_PER_BLOCK` (2) tiendas, elegido por los pesos `lots` de su zona, con una sola elección por manzana si la zona es `uniform`; si el elegido no cabe (superficie, desnivel, ocupación o el borde del chunk) cede al siguiente hasta agotarlos. Corre tras el pase de biomas y antes del WFC, y devuelve los edificios en orden de lote.
  - Firma: `pub fn raise_lots( columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, content: LotsContent<'_>, ) -> Vec<Entity> {`

#### Tipos

- [`LotsContent`](lots.rs) — Lo que el pase lee aparte del terreno: los asentamientos cuya cuadrícula dispone los lotes y la semilla de sus tiradas.
  - Declaración: `pub struct LotsContent<'a> { pub settlements: &'a WorldSettlements, pub seed: u64, }`

#### Constantes

- [`MAX_SHOPS_PER_BLOCK`](lots.rs) — Lo máximo de tiendas que levanta una manzana, aunque su zona de mercado ofrezca más parcelas.
  - Declaración: `pub const MAX_SHOPS_PER_BLOCK: usize = 2;`

### `placement.rs`

#### Funciones y métodos

- [`new`](placement.rs) — Construye una instancia nueva con los valores iniciales indicados por los parámetros.
  - Firma: `pub fn new(columns: &'a CellMap<TerrainColumn>, placed: &'a mut SpatialIndex<Entity>) -> Self {`

- [`column`](placement.rs) — Referencia a la columna `(x, y)` de las `columns` originales, o `None` fuera del chunk.
  - Firma: `pub fn column(&self, x: i32, y: i32) -> Option<&TerrainColumn> {`

- [`is_taken`](placement.rs) — Si `(x, y)` ya está reclamada por una huella colocada.
  - Firma: `pub fn is_taken(&self, x: i32, y: i32) -> bool {`

- [`PlacementContent`](placement.rs) — El contenido de colocación del pase: los biomas del mundo, el catálogo wfc del resto, los asentamientos cuyas zonas semánticas reescriben qué crece en cada columna y la semilla de sus tiradas. Sin asentamientos, el mundo crece sin zonas y cada columna lee los pesos y la cobertura de árboles tal y como están escritos.
  - Declaración: `pub struct PlacementContent<'a> { pub biomes: Option<&'a WorldBiomes>, pub wfc: Option<&'a WfcCatalog>, pub settlements: Option<&'a WorldSettlements>, pub seed: u64, }`

- [`place_entities_with_content`](placement.rs) — Coloca entidades sobre `columns`: el pase de biomas primero, luego un edificio en cada lote de poblado (`lots::raise_lots`), el solver wfc después para todo lo que ningún bioma reclama y al final la vegetación de poblado, todos sobre el mismo índice espacial para que nada se solape. Sin catálogo wfc, es el camino del pase de biomas sobre el índice compartido.
  - Firma: `pub fn place_entities_with_content( columns: &[TerrainColumn], catalog: &EntityCatalog, rules: PlacementRules, content: PlacementContent<'_>, ) -> PlacementResult {`

- [`placement_by_hand`](placement.rs) — Valida una instancia anclada en una casilla sobre unas columnas, con lo que ya está puesto: lo que pregunta un editor antes de poner una entidad a mano. Aplica superficies, nivel único bajo la huella y ocupación, pero **no** la separación entre instancias del mismo tipo, que es regla de la colocación generada.
  - Firma: `pub fn placement_by_hand( anchor: WorldCoord, blueprint: &EntityBlueprint, columns: &[TerrainColumn], placed: &[Entity], ) -> Option<Placement> {`
  - Con asentamientos el orden es otro dentro del poblado: el pase de biomas se salta toda columna que cubra un asentamiento (sus bosques son del campo abierto), el solver wfc levanta los edificios con los multiplicadores de la zona, y al final `greenery::plant_greens` siembra la vegetación del poblado sobre lo que acaba de quedar en pie. Fuera de todo poblado nada cambia.
- [`PlacementPass::is_done`](placement.rs) — Si el paso de colocación ha terminado.
  - Firma: `pub fn is_done(&self) -> bool {`
- [`PlacementPass::advance`](placement.rs) — Hace la siguiente unidad de trabajo con las mismas entradas que `new`; devuelve si el paso ha terminado.
  - Firma: `pub fn advance( &mut self, columns: &[TerrainColumn], catalog: &EntityCatalog, rules: PlacementRules, content: PlacementContent<'_>, ) -> bool {`
- [`PlacementPass::finish`](placement.rs) — Las entidades colocadas al terminar el paso.
  - Firma: `pub fn finish(self) -> PlacementResult {`

### `wfc.rs`

#### Funciones y métodos

- [`weight_of`](wfc.rs) — El peso de `blueprint`, o `0.0` cuando el contenido no lo lista (nunca crece).
  - Firma: `pub fn weight_of(&self, blueprint: &str) -> f64 {`

- [`parse_wfc`](wfc.rs) — Parsea y valida el contenido wfc contra el catálogo de entidades que referencia, y contra los biomas (cuando se pasan) para exigir un peso a cada blueprint que ningún bioma reclama.
  - Firma: `pub fn parse_wfc( json: &str, entities: &EntityCatalog, biomes: Option<&crate::biomes::catalog::BiomeCatalog>, ) -> Result<WfcCatalog, WfcError> {`

- [`claimed_by_biomes`](wfc.rs) — Qué blueprints ya reclaman los biomas, en orden de catálogo; el solver omite esos del mosaico.
  - Firma: `pub fn claimed_by_biomes( entities: &EntityCatalog, biomes: Option<&crate::biomes::field::WorldBiomes>, ) -> Vec<bool> {`

- [`solve_chunk`](wfc.rs) — Resuelve el chunk y devuelve las entidades que crece, en orden de columna. El solver es por chunk y no consulta a los vecinos: cada posibilidad se comprueba contra el terreno, así que un chunk sale igual que junto a sus vecinos; la vacancia siempre es posible, de modo que el mosaico nunca entra en contradicción. Al llegar al techo de `maxPerChunk` para un blueprint o familia, sus posibilidades dejan de crecer en el resto del chunk.
  - Firma: `pub fn solve_chunk( columns: &[TerrainColumn], catalog: &EntityCatalog, content: WfcContent<'_>, claimed: &[bool], placed: &mut SpatialIndex<Entity>, ) -> Vec<Entity> {`
  - El peso de un blueprint en una columna es el del catálogo por el multiplicador de la zona que la cubre: un `0` lo saca de las posibilidades de esa columna, de modo que los edificios solo crecen donde su zona los admite.

- [`WfcContent::new`](wfc.rs) — El contenido de un mundo sin asentamientos: los pesos del catálogo, tal y como están escritos.
  - Firma: `pub fn new(wfc: &'a WfcCatalog, seed: u64) -> Self {`

- [`WfcContent::in_settlements`](wfc.rs) — El mismo contenido, con el campo de asentamientos cuyas zonas reescriben los pesos.
  - Firma: `pub fn in_settlements(mut self, settlements: Option<&'a WorldSettlements>) -> Self {`
- [`WfcSolve::is_done`](wfc.rs) — Si la resolución ha terminado.
  - Firma: `pub fn is_done(&self) -> bool {`
- [`WfcSolve::advance`](wfc.rs) — Hace la siguiente unidad de trabajo con las mismas entradas que `new`; devuelve si la resolución ha terminado.
  - Firma: `pub fn advance( &mut self, columns: &[TerrainColumn], catalog: &EntityCatalog, content: WfcContent<'_>, claimed: &[bool], ) -> bool {`
- [`WfcSolve::finish`](wfc.rs) — Las entidades que creció la resolución, en orden de columna, en `placed`.
  - Firma: `pub fn finish( self, columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, ) -> Vec<Entity> {`

#### Constantes

- [`WFC_SCHEMA_VERSION`](wfc.rs) — El esquema de contenido wfc que este validador acepta; la 2 añade `families` y `maxPerChunk`.
  - Declaración: `pub const WFC_SCHEMA_VERSION: u32 = 2;`

#### Tipos

- [`WfcContent`](wfc.rs) — Lo que el solver lee además del terreno: los pesos, las zonas de asentamiento que los multiplican columna a columna y la semilla de sus tiradas.
  - Declaración: `pub struct WfcContent<'a> { pub wfc: &'a WfcCatalog, pub settlements: Option<&'a WorldSettlements>, pub seed: u64, }`

- [`WfcCatalog`](wfc.rs) — El contenido wfc validado: `emptyWeight` (cuánto pesa «aquí no crece nada» frente a un blueprint), los pesos por blueprint, `families` (grupos que comparten techo: `mead_hall` junta `mead_hall_x`/`mead_hall_y`) y `maxPerChunk` (techo por chunk, indexado por id de familia o de blueprint). Los blueprints que ningún bioma reclama deben aparecer en `weights`, o el mundo se quedaría en silencio.
  - Declaración: `pub struct WfcCatalog { pub schema_version: u32, pub empty_weight: f64, pub weights: HashMap<String, f64>, pub families: HashMap<String, Vec<String>>, pub max_per_chunk: HashMap<String, f64>, }`

- [`WfcError`](wfc.rs) — Todo lo que el contenido wfc puede declarar mal: esquema no soportado, JSON ilegible, `emptyWeight` o pesos no positivos, `blueprint` que el catálogo de entidades no tiene, un blueprint sin reclamar que nadie pesa; claves de techo ajenas a todo, techos inferiores a 1, familias vacías con blueprints repetidos entre familias o que chocan con un blueprint.
  - Declaración: `pub enum WfcError { ... }`

### `validation.rs`

#### Funciones y métodos

- [`validate_catalog`](validation.rs) — Valida un catálogo completo: versión de esquema, ids únicos y cada blueprint (incl. `sway`: solo en entidades de una casilla, `cut` en `(0, 1)`, `amplitude` y `period` finitos y no negativos).
  - Firma: `pub fn validate_catalog(catalog: &EntityCatalog) -> Result<(), CatalogError> {`

#### Constantes

- [`CATALOG_SCHEMA_VERSION`](validation.rs) — El esquema de catálogo que este validador acepta.
  - Declaración: `pub const CATALOG_SCHEMA_VERSION: u32 = 1;`


## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `entity.rs`

#### Funciones internas

- [`eq`](entity.rs) — Igualdad por `data.id` (la identidad de instancia).
  - Firma: `fn eq(&self, other: &Self) -> bool {`

- [`hash`](entity.rs) — Hash por `data.id`, coherente con `eq`.
  - Firma: `fn hash<H: std::hash::Hasher>(&self, state: &mut H) {`

### `greenery.rs`

#### Funciones internas

- [`ChunkCells`](greenery.rs) — Las columnas del chunk y la zona que resolvió cada una, consultables por celda; el patio lee de aquí en vez de volver a resolver el poblado por columna.

- [`distance`](greenery.rs) — Distancia a la celda de edificio más cercana, o infinito si no hay ninguna.
  - Firma: `fn distance(&self, at: WorldCoord) -> f64 {`

- [`is_blocked`](greenery.rs) — Si la columna cae en el despeje que se guarda delante de una fachada.
  - Firma: `fn is_blocked(&self, at: WorldCoord) -> bool {`

- [`standing_of`](greenery.rs) — Las celdas que ocupan los edificios del chunk y el despeje delante de cada fachada; como la altura en pantalla baja al crecer `x + y`, la fachada mira hacia las columnas de menor `x` y menor `y`.
  - Firma: `fn standing_of(entities: &[Entity], catalog: &EntityCatalog, front: i32) -> Standing {`

- [`blueprint_of`](greenery.rs) — El blueprint de un id, o `None` si el catálogo no lo tiene.
  - Firma: `fn blueprint_of<'a>(catalog: &'a EntityCatalog, id: &str) -> Option<&'a EntityBlueprint> {`

- [`species_at`](greenery.rs) — El árbol que el bioma de esa columna hace crecer ahí.
  - Firma: `fn species_at( biomes: &WorldBiomes, catalog: &EntityCatalog, streams: &Streams, at: WorldCoord, ) -> Option<String> {`

- [`plant`](greenery.rs) — Planta un blueprint en una columna si cabe, y lo añade al índice espacial.
  - Firma: `fn plant( at: WorldCoord, blueprint: &EntityBlueprint, columns: &CellMap<TerrainColumn>, placed: &mut SpatialIndex<Entity>, ) -> Option<Entity> {`

- [`patio_spots`](greenery.rs) — Las columnas detrás de un edificio, siguiendo su eje, donde puede colgar su patio.
  - Firma: `fn patio_spots(entity: &Entity, blueprint: &EntityBlueprint, reach: i32) -> Vec<WorldCoord> {`

- [`plant_patios`](greenery.rs) — Recorre los edificios en pie en orden de columna y cuelga de cada uno su patio.
  - Firma: `fn plant_patios( entities: &[Entity], catalog: &EntityCatalog, columns: &CellMap<TerrainColumn>, placed: &mut SpatialIndex<Entity>, content: GreensContent<'_>, streams: &Streams, grown: &mut Vec<Entity>, ) {`

- [`grove_blueprint`](greenery.rs) — El bosquete que corresponde a una columna, eligiendo su eje.
  - Firma: `fn grove_blueprint(catalog: &EntityCatalog, at: WorldCoord, streams: &Streams) -> Option<String> {`

- [`area_of`](greenery.rs) — El rectángulo que cubren `columns`, o `None` si no hay ninguna.
  - Firma: `fn area_of(columns: &[TerrainColumn]) -> Option<WorldRect> {`

#### Constantes internas

- [`PATIO_LABEL`](greenery.rs) — Corriente que tira el patio de cada edificio.
  - Declaración: `const PATIO_LABEL: &str = "greens-patio";`

- [`SPECIES_LABEL`](greenery.rs) — Corriente que elige qué especie es cada planta.
  - Declaración: `const SPECIES_LABEL: &str = "greens-species";`

- [`SCATTER_LABEL`](greenery.rs) — Corriente del esparcido azul del suelo libre.
  - Declaración: `const SCATTER_LABEL: &str = "greens-scatter";`

### `lots.rs`

- [`area_of`](lots.rs) — El rectángulo que cubren `columns`, o `None` si no hay ninguna.
- [`LOT_LABEL`](lots.rs) — Corriente que elige el edificio de cada lote.
- [`RETRY_STRIDE`](lots.rs) — Salto entre las filas de la retícula de las que un lote lee sus reintentos.

### `placement.rs`

#### Funciones internas

- [`placement_roll`](placement.rs) — Roll determinista para un blueprint en una columna, usado como su probabilidad de aparición.
  - Firma: `fn placement_roll(id: &str, x: i32, y: i32) -> u64 {`

- [`default`](placement.rs) — Implementación de `Default` para `PlacementRules`: `gap`/`density` por defecto.
  - Firma: `fn default() -> Self {`

- [`find_placement`](placement.rs) — Valida una instancia de `blueprint` anclada en `column`.
  - Firma: `fn find_placement( anchor: WorldCoord, blueprint: &EntityBlueprint, context: &mut PlacementContext, gap: i32, ) -> Option<Placement> {`

#### Constantes internas

- [`DEFAULT_GAP`](placement.rs) — Bloques libres mínimos entre instancias de la misma entidad cuando el catálogo no indica.
  - Declaración: `const DEFAULT_GAP: i32 = 1;`

- [`DEFAULT_DENSITY`](placement.rs) — Columnas por instancia de un blueprint, de media.
  - Declaración: `const DEFAULT_DENSITY: u64 = 400;`

- [`OFFSET`](placement.rs) — Semilla base (FNV-1a) del hash de la tirada de colocación.
  - Declaración: `const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;`

- [`PRIME`](placement.rs) — Primo del hash FNV-1a.
  - Declaración: `const PRIME: u64 = 0x1000_0000_01b3;`

### `validation.rs`

#### Funciones internas

- [`fmt`](validation.rs) — Formato del error para `std::fmt::Display`.
  - Firma: `fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {`

- [`validate_blueprint`](validation.rs) — Valida un único blueprint.
  - Firma: `fn validate_blueprint(blueprint: &EntityBlueprint) -> Result<(), CatalogError> {`

`EntityPlacement` incluye además `excluded_surfaces` (serializado como `excludedSurfaces`): superficies sobre las que el blueprint nunca se coloca, aunque `surfaces` o `additionalSurfaces` las admitan; la hierba y los arbustos excluyen `stairs`. Independiente del blueprint, `TerrainMaterial::bears_entities` es la regla del terreno: las gradas no sostienen ningún objeto, y `find_placement`, el solver wfc y el editor la aplican a cada casilla de la huella. Como los caminos y las gradas se tallan después de colocar, `evict_unsupported` (`eviction.rs`) retira las entidades que quedan sobre una casilla que ya no las sostiene. Y `by_hand` (serializado como `byHand`): solo lo coloca el jugador, así que el pase `decor` nunca lo siembra aunque no tenga colisión (las minas).

### `blueprint.rs`

- [`EntityEffect`](blueprint.rs) — Lo que anima el cliente sobre un plano: llamas (`Torch`, `Brazier`, `Pyre` en lo alto del brasero), farol, velas, humo, hojas, moscas, géiser y el brillo de un cristal (`Crystal`).

#### Funciones y métodos

- [`EntityShape::size`](blueprint.rs) — Casillas que cubre la huella a lo largo de `x` y de `y` de la cuadrícula.
  - Firma: `pub fn size(&self) -> (i32, i32) {`
- [`EntityShape::cell_count`](blueprint.rs) — Casillas de toda la huella.
  - Firma: `pub fn cell_count(&self) -> usize {`
- [`EntityShape::offset_of`](blueprint.rs) — Dónde queda la casilla (`along`, `across`) de la huella respecto al ancla, en casillas de la cuadrícula.
  - Firma: `pub fn offset_of(&self, along: i32, across: i32) -> (i32, i32) {`
- [`EntityShape::slot_of`](blueprint.rs) — Qué entrada de una lista por casilla (`collision`, `surfaces`) corresponde a la casilla dada.
  - Firma: `pub fn slot_of(&self, entries: usize, along: i32, across: i32) -> usize {`
- [`footprint_size`](blueprint.rs) — Casillas a lo largo de `x` y de `y` de una huella de `length` por `width` casillas.
  - Firma: `pub fn footprint_size(length: i32, width: i32, axis: EntityLengthAxis) -> (i32, i32) {`
- [`EntityPlacement::allows_on`](blueprint.rs) — Si la entidad puede estar sobre `material`: el terreno debe admitir entidades.
  - Firma: `pub fn allows_on(&self, material: TerrainMaterial) -> bool {`

### `crash_site.rs`

#### Funciones y métodos

- [`spawn_centre`](crash_site.rs) — La columna junto a la que aparece el jugador en el mundo de `settlements`: el final de un camino.
  - Firma: `pub fn spawn_centre(settlements: Option<&WorldSettlements>) -> WorldCoord {`
- [`raise_crashed_ship`](crash_site.rs) — Pone el naufragio en `columns` si contienen el ancla ideal tras `spawn`, en el primer nivel.
  - Firma: `pub fn raise_crashed_ship( columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, spawn: WorldCoord, ) -> Option<Entity> {`

#### Constantes

- [`SPAWN_CENTRE`](crash_site.rs) — La columna junto a la que aparece el jugador en un mundo sin poblado cerca de su origen.
  - Declaración: `pub const SPAWN_CENTRE: WorldCoord = WorldCoord { x: -120, y: -72 };`
- [`CRASHED_SHIP`](crash_site.rs) — El plano del naufragio.
  - Declaración: `pub const CRASHED_SHIP: &str = "crashed_ship";`

### `eviction.rs`

#### Funciones y métodos

- [`evict_unsupported`](eviction.rs) — Quita de `entities` y `placed` toda entidad cuya huella cubre ahora una columna sin apoyo.
  - Firma: `pub fn evict_unsupported( columns: &[TerrainColumn], entities: &mut Vec<Entity>, placed: &mut SpatialIndex<Entity>, ) -> usize {`

### `signposts.rs`

#### Funciones y métodos

- [`signpost_id`](signposts.rs) — El plano cuya flecha apunta según el paso `toward`.
  - Firma: `pub fn signpost_id(toward: WorldCoord) -> &'static str {`
- [`raise_signposts`](signposts.rs) — Levanta los letreros de `settlements` que caen en `columns`; el que no cabe se omite.
  - Firma: `pub fn raise_signposts( columns: &[TerrainColumn], catalog: &EntityCatalog, placed: &mut SpatialIndex<Entity>, settlements: &WorldSettlements, ) -> Vec<Entity> {`
