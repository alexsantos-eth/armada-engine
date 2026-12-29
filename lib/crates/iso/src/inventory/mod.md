# Inventory

Este dominio modela lo que el jugador lleva encima: una fila fija de slots (`Inventory`), cada uno con una pila de un solo item, y un cinturón de herramientas (`Toolbelt`) aparte de los slots. La separación sigue al GDD: al morir se pierden los recursos de los slots y se conservan las herramientas.

`Carried` agrupa las dos cosas y es lo que se guarda: su parte en `systems.inventory` del guardado (`INVENTORY_PART`, versión `INVENTORY_PART_VERSION`), al lado de la parte `world` de la semilla. El estado no vive como campos de `World`: cada sistema escribe y lee su parte versionada. Al reabrir, un item o herramienta que el catálogo ya no declara se descarta y se informa; una pila por encima del tope de su item se recorta.

El inventario no decide qué se recolecta ni cuándo: eso es `iso::harvest`. Las pilas se rellenan antes de abrir slots vacíos y se vacían desde el último slot.

## Catálogo de API pública

### `slots.rs`

#### Funciones y métodos

- [`Inventory::new`](slots.rs) — Un inventario vacío de `capacity` slots.
  - Firma: `pub fn new(capacity: usize) -> Self {`
- [`Inventory::restore`](slots.rs) — Reconstruye un inventario guardado: pierde las pilas fuera de la capacidad, vacía (y devuelve) las de items que el catálogo no tiene y recorta las que exceden su tope.
  - Firma: `pub fn restore( capacity: usize, saved: Vec<Option<ItemStack>>, items: &ItemCatalog, ) -> (Self, Vec<String>) {`
- [`Inventory::capacity`](slots.rs) — Número de slots.
  - Firma: `pub fn capacity(&self) -> usize {`
- [`Inventory::slots`](slots.rs) — Los slots en orden.
  - Firma: `pub fn slots(&self) -> &[Option<ItemStack>] {`
- [`Inventory::count`](slots.rs) — Unidades de un item sumando todos los slots.
  - Firma: `pub fn count(&self, item: &str) -> u32 {`
- [`Inventory::add`](slots.rs) — Guarda hasta `amount` unidades (primero completa pilas, luego abre slots) y devuelve lo que no cupo; un item que el catálogo no tiene nunca cabe.
  - Firma: `pub fn add(&mut self, item: &str, amount: u32, items: &ItemCatalog) -> u32 {`
- [`Inventory::add_with_slots`](slots.rs) — Variante interna que informa el índice y las unidades depositadas en cada slot.
- [`Inventory::fits`](slots.rs) — Si todos los rendimientos caben a la vez.
  - Firma: `pub fn fits(&self, yields: &[HarvestYield], items: &ItemCatalog) -> bool {`
- [`Inventory::take`](slots.rs) — Saca unidades desde el último slot; si no hay suficientes no saca nada.
  - Firma: `pub fn take(&mut self, item: &str, amount: u32) -> bool {`

#### Constantes

- [`STARTING_SLOTS`](slots.rs) — Slots con que aterriza el jugador, antes de que un traje sume bolsillos.
  - Declaración: `pub const STARTING_SLOTS: usize = 12;`

#### Tipos

- [`ItemStack`](slots.rs) — Unidades de un item en un slot.
  - Declaración: `pub struct ItemStack { pub item: String, pub count: u32 }`
- [`Inventory`](slots.rs) — Fila fija de slots; un slot vacío es `None`.
  - Declaración: `pub struct Inventory { ... }`

### `toolbelt.rs`

#### Funciones y métodos

- [`Toolbelt::starting`](toolbelt.rs) — Las herramientas iniciales del catálogo (`startingTools`).
  - Firma: `pub fn starting(items: &ItemCatalog) -> Self {`
- [`Toolbelt::restore`](toolbelt.rs) — Reconstruye un cinturón guardado y devuelve las herramientas que el catálogo ya no declara.
  - Firma: `pub fn restore(saved: Vec<String>, items: &ItemCatalog) -> (Self, Vec<String>) {`
- [`Toolbelt::tools`](toolbelt.rs) — Los ids de las herramientas que lleva, en el orden en que las ganó.
  - Firma: `pub fn tools(&self) -> &[String] {`
- [`Toolbelt::take`](toolbelt.rs) — Quita una unidad de la herramienta y dice si la había (al mejorarla).
  - Firma: `pub fn take(&mut self, id: &str) -> bool {`
- [`Toolbelt::give`](toolbelt.rs) — Añade una herramienta y dice si era nueva y está declarada.
  - Firma: `pub fn give(&mut self, id: &str, items: &ItemCatalog) -> bool {`
- [`Toolbelt::best`](toolbelt.rs) — La mejor herramienta que lleva de un tipo (nivel más alto; entre iguales, la primera que ganó): la que el jugador empuña.
  - Firma: `pub fn best<'a>(&self, kind: ToolKind, items: &'a ItemCatalog) -> Option<&'a ToolDef> {`
- [`Toolbelt::best_tier`](toolbelt.rs) — El nivel más alto que lleva de un tipo.
  - Firma: `pub fn best_tier(&self, kind: ToolKind, items: &ItemCatalog) -> Option<u8> {`
- [`Toolbelt::has_perk`](toolbelt.rs) — Si lleva una herramienta con ese perk (de una familia, o de cualquiera con `None`).
  - Firma: `pub fn has_perk(&self, perk: ToolPerk, kind: Option<ToolKind>, items: &ItemCatalog) -> bool {`

- [`Toolbelt::count`](toolbelt.rs) — Cuántas unidades de la herramienta `id` se llevan.
  - Firma: `pub fn count(&self, id: &str) -> u32 {`
- [`Toolbelt::owned`](toolbelt.rs) — Las herramientas distintas que se llevan con cuántas de cada una, en el orden en que se ganó cada una.
  - Firma: `pub fn owned(&self) -> Vec<(&str, u32)> {`

#### Tipos

- [`Toolbelt`](toolbelt.rs) — Las herramientas que lleva el jugador; nunca se pierden al morir.
  - Declaración: `pub struct Toolbelt { ... }`

### `part.rs`

#### Funciones y métodos

- [`Carried::starting`](part.rs) — Lo que trae un jugador nuevo: slots vacíos y las herramientas iniciales.
  - Firma: `pub fn starting(capacity: usize, items: &ItemCatalog) -> Self {`
- [`with_carried`](part.rs) — `systems` con la parte del inventario escrita; las demás partes quedan como estaban.
  - Firma: `pub fn with_carried(mut systems: serde_json::Value, carried: &Carried) -> serde_json::Value {`
- [`saved_carried`](part.rs) — Lo que registra el guardado, o `None` si es anterior a la parte o de otra versión.
  - Firma: `pub fn saved_carried( systems: &serde_json::Value, capacity: usize, items: &ItemCatalog, ) -> Option<RestoredCarried> {`

#### Constantes

- [`INVENTORY_PART`](part.rs) — La clave de la parte dentro de `systems`.
  - Declaración: `pub const INVENTORY_PART: &str = "inventory";`
- [`INVENTORY_PART_VERSION`](part.rs) — La versión de la parte que escribe y lee este motor.
  - Declaración: `pub const INVENTORY_PART_VERSION: u32 = 1;`

#### Tipos

- [`Carried`](part.rs) — Todo lo que lleva el jugador: inventario y cinturón.
  - Declaración: `pub struct Carried { pub inventory: Inventory, pub toolbelt: Toolbelt }`
- [`RestoredCarried`](part.rs) — Lo leído de un guardado y los ids que tuvo que dejar fuera.
  - Declaración: `pub struct RestoredCarried { pub carried: Carried, pub dropped: Vec<String> }`
