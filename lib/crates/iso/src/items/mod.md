# Items

Este dominio declara lo que el jugador puede cargar (items), las herramientas que recolectan y las reglas que dicen qué entidad del mundo da qué al recolectarla. Es el contenido de `data/items.json` (`schemaVersion` 1), validado contra el catálogo de entidades al cargar: un blueprint que el catálogo no tiene, un blueprint en dos reglas, un personaje (`npc`) como objetivo o un item que no está declarado son errores de carga.

Las herramientas siguen la tabla de niveles del GDD (`TOOL_SPEED_TENTHS`: x1, x2, x3.5, x6, x10, x18, x35, x60, x100, x500). Una regla con `tool` pide una herramienta de ese tipo de nivel `tier` o mayor; una regla sin `tool` se recolecta a mano (nivel 0, velocidad x1). La velocidad se expresa en décimas enteras para que la simulación siga siendo determinista sin flotantes.

El dominio no guarda nada ni conoce el inventario: es catálogo puro. El inventario vive en `iso::inventory` y la recolección en `iso::harvest`.

## Formato de `items.json`

```json
{
  "schemaVersion": 1,
  "items": [{ "id": "wood", "name": "Madera", "stack": 50, "rarity": "common" }],
  "tools": [{ "id": "flint_axe", "name": "Hacha de pedernal", "kind": "axe", "tier": 1 }],
  "startingTools": ["flint_axe"],
  "harvest": [
    { "blueprints": ["tree"], "tool": "axe", "tier": 1, "ticks": 40,
      "yields": [{ "item": "wood", "amount": 3 }] }
  ]
}
```

- `stack`: unidades máximas por slot (≥ 1). `rarity`: `common`, `uncommon`, `rare`, `epic` o `legendary`. `pieces`: los nombres de pieza del kit (`iso::debris`) que representan al item cuando lo que lo da se rompe: esas piezas quedan flotando como los items que se recogen. `color` (opcional): seis dígitos hex, el color de las astillas que suelta un golpe sobre lo que lo da (`ItemDef::color`).
- `loose` (de un item, opcional): `surfaces` y `weight`, para que aparezca suelto por el terreno (`iso::drops::Forage`).
- `kind`: `axe`, `pickaxe`, `net` o `hammer` (el mazo desguaza trofeos y ruinas). `upgrade` (opcional): `to` (la siguiente herramienta de su familia, de más nivel), `coins` y `needs` (materiales); un taller la forja con `iso::economy::upgrade_tool` (`ToolUpgrade`, error `InvalidUpgrade`). Casi toda entidad con piezas recolectables tiene una regla: cada item de una regla debe tener una pieza `collect` en la entidad (lo comprueba un test), y lo que el jugador puede construir nunca da más de lo que cuesta. `tier`: `1..=10`. `perk` (opcional): `area` (tala con el objetivo a sus vecinos de la misma familia), `double` (duplica lo que da cada recolección de su familia) `magnet` (el imán de los montones alcanza el doble) o `thrift` (construir y subir de nivel cuesta tres cuartos). Surte efecto con solo llevar la herramienta; el detalle está en `iso::harvest::perks`.
- `ticks`: trabajo a mano, en ticks fijos (20 por segundo); una herramienta de nivel `n` lo divide por su multiplicador.
- Los nombres no llevan tildes: la fuente por defecto de Macroquad no las dibuja.

## Catálogo de API pública

### `catalog.rs`

#### Funciones y métodos

- [`tool_speed_tenths`](catalog.rs) — Velocidad de recolección de un nivel, en décimas de la velocidad a mano; el nivel 0 es la mano y un nivel mayor que 10 vale como 10.
  - Firma: `pub fn tool_speed_tenths(tier: u8) -> u32 {`
- [`parse_items`](catalog.rs) — Parsea y valida el contenido de items contra el catálogo de entidades que nombran sus reglas.
  - Firma: `pub fn parse_items(json: &str, entities: &EntityCatalog) -> Result<ItemCatalog, ItemsError> {`
- [`ItemCatalog::item`](catalog.rs) — El item con ese id.
  - Firma: `pub fn item(&self, id: &str) -> Option<&ItemDef> {`
- [`ItemCatalog::item_ids`](catalog.rs) — Los ids de todos los items, ordenados (el cliente carga un icono por cada uno para el HUD nativo).
  - Firma: `pub fn item_ids(&self) -> Vec<&str> {`
- [`ItemCatalog::tool`](catalog.rs) — La herramienta con ese id.
  - Firma: `pub fn tool(&self, id: &str) -> Option<&ToolDef> {`
- [`ItemCatalog::starting_tools`](catalog.rs) — Las herramientas con que aterriza un jugador nuevo, en orden de archivo. Hoy ninguna: la lista está vacía y las primeras se compran en la herrería.
  - Firma: `pub fn starting_tools(&self) -> &[String] {`
- [`ItemCatalog::harvest_rule`](catalog.rs) — Cómo se recolecta una entidad de ese blueprint, si se puede.
  - Firma: `pub fn harvest_rule(&self, blueprint: &str) -> Option<&HarvestRule> {`
- [`ItemCatalog::dismantles`](catalog.rs) — Declara qué devuelve un blueprint que construye el jugador cuando lo destruye (`HarvestRule::built`); nadie lo recolecta, y sustituye a la regla que tuviera.
- [`ItemDef::color`](catalog.rs) — El color de sus astillas como `0xRRGGBB`, si declara uno.
  - Firma: `pub fn color(&self) -> Option<u32> {`
- [`ItemRarity::slot_piece`](catalog.rs) — El nombre de la pieza del hueco del kit: `slot` para común, `slot_<nombre>` para el resto.
  - Firma: `pub fn slot_piece(self) -> &'static str {`
- [`ItemRarity::label_key`](catalog.rs) — La clave i18n de su nombre (`rarity.common`…), que la tarjeta de la mochila traduce.
  - Firma: `pub fn label_key(self) -> &'static str {`
- [`ItemRarity::spark_tones`](catalog.rs) — Los tres tonos de las chispas que lanza al recogerse (cara alta, izquierda, derecha), en versión viva.
  - Firma: `pub fn spark_tones(self) -> [u32; 3] {`
- [`ItemRarity::chime_intervals`](catalog.rs) — Los semitonos sobre la nota del tintineo de recogida de las notas que gana, tocadas como arpegio a continuación.
  - Firma: `pub fn chime_intervals(self) -> &'static [i32] {`
- [`ItemDef::label`](catalog.rs) — Su nombre en el idioma actual; el `name` del catálogo si ninguna traducción lo tiene.
  - Firma: `pub fn label(&self) -> String {`
- [`ToolDef::label`](catalog.rs) — Su nombre en el idioma actual; el `name` del catálogo si ninguna traducción lo tiene.
  - Firma: `pub fn label(&self) -> String {`
- [`ItemCatalog::tool_ids`](catalog.rs) — El id de todas las herramientas, ordenados.
  - Firma: `pub fn tool_ids(&self) -> Vec<&str> {`
- [`ItemCatalog::first_tool`](catalog.rs) — La herramienta más simple de una familia: la de menor nivel (la primera por id entre iguales).
  - Firma: `pub fn first_tool(&self, kind: ToolKind) -> Option<&ToolDef> {`

#### Constantes

- [`ITEMS_SCHEMA_VERSION`](catalog.rs) — El esquema de `items.json` que acepta el parser.
  - Declaración: `pub const ITEMS_SCHEMA_VERSION: u32 = 1;`
- [`MAX_TOOL_TIER`](catalog.rs) — El último nivel de la progresión de herramientas.
  - Declaración: `pub const MAX_TOOL_TIER: u8 = 10;`
- [`TOOL_SPEED_TENTHS`](catalog.rs) — Velocidad de cada nivel en décimas de la velocidad a mano (índice 0 = nivel 1), según la tabla del GDD.
  - Declaración: `pub const TOOL_SPEED_TENTHS: [u32; MAX_TOOL_TIER as usize] = [10, 20, 35, 60, 100, 180, 350, 600, 1000, 5000];`

#### Tipos

- [`ItemRarity`](catalog.rs) — Rareza de un item (`Common`, `Uncommon`, `Rare`, `Epic`, `Legendary`); decide su banda de precio y el color de su casilla (`slot_piece`).
  - Declaración: `pub enum ItemRarity { Common, Uncommon, Rare, Epic, Legendary }`
- [`ToolUpgrade`](catalog.rs) — Lo que pide un taller para convertir una herramienta en la siguiente: `to`, `coins` y `needs`.
  - Declaración: `pub struct ToolUpgrade { pub to: String, pub coins: u32, pub needs: Vec<HarvestYield> }`
- [`ToolPerk`](catalog.rs) — Lo que hace una herramienta además de recolectar más rápido: `Area`, `Double`, `Magnet` o `Thrift`; `key` da la palabra de su traducción.
  - Declaración: `pub enum ToolPerk { Area, Double, Magnet, Thrift }`
- [`ToolDef::perk_label`](catalog.rs) — Su perk en el idioma actual, si lo tiene.
  - Firma: `pub fn perk_label(&self) -> Option<String> {`

- [`ToolKind`](catalog.rs) — Familia de una herramienta; una regla pide una.
  - Declaración: `pub enum ToolKind { Axe, Pickaxe, Net, Hammer, Gadget }`
- [`ItemDef`](catalog.rs) — Un item cargable: id, nombre visible, tope por slot y rareza.
  - Declaración: `pub struct ItemDef { pub id: String, pub name: String, pub stack: u32, pub rarity: ItemRarity }`
- [`ToolDef`](catalog.rs) — Una herramienta: equipo aparte de los slots.
  - Declaración: `pub struct ToolDef { pub id: String, pub name: String, pub kind: ToolKind, pub tier: u8, pub perk: Option<ToolPerk> }`
- [`HarvestYield`](catalog.rs) — Unidades de un item que da una recolección.
  - Declaración: `pub struct HarvestYield { pub item: String, pub amount: u32 }`
- [`HarvestRule`](catalog.rs) — Cómo se recolecta una entidad: herramienta (o `None`, a mano), nivel mínimo, trabajo en ticks a mano y lo que da y si lleva el icono de la mano (`marked`) o solo dice lo que devuelve algo del jugador, que nadie recolecta (`built`: lo construido y la nave estrellada).
  - Declaración: `pub struct HarvestRule { pub tool: Option<ToolKind>, pub tier: u8, pub ticks: u32, pub yields: Vec<HarvestYield> }`
- [`ItemCatalog`](catalog.rs) — El contenido validado; las búsquedas son por id, nunca por orden de `HashMap`.
  - Declaración: `pub struct ItemCatalog { ... }`
- [`ItemsError`](catalog.rs) — Todo lo que el contenido puede declarar mal: JSON ilegible, esquema no soportado, ids vacíos o repetidos, `stack` 0, nivel fuera de tabla (o una regla a mano con nivel), herramienta inicial no declarada, blueprint desconocido, repetido o que es un personaje, item desconocido, rendimiento vacío o 0, trabajo 0, color que no son seis dígitos hex.
  - Declaración: `pub enum ItemsError { ... }`
