# Economy

Este dominio es la economía básica del GDD (Fase 2): las monedas del jugador, lo que las aldeas pagan por lo que se recolecta y lo que cobran por las herramientas, y qué entidades comercian. Es el contenido de `data/economy.json` (`schemaVersion` 1), validado contra los items y las entidades al cargar: un item o una herramienta que no están declarados, un precio de 0, un comerciante que no existe o es un personaje (`npc`), un precio repetido, un `planetSpread` mayor de 90 o un catálogo vacío son errores de carga.

- **Moneda (`Wallet`).** La lleva el jugador, no el planeta: sobrevive al viaje. Se guarda como su propia parte versionada `systems.economy` (`ECONOMY_PART`), al lado de `world`, `inventory` y `drops`; un guardado sin la parte arranca con 0 monedas.
- **Precios (`Market`).** El planeta mueve todos los precios un porcentaje fijo (`100 ± planetSpread`, sacado de la semilla con `derive_seed`): el mismo item vale más o menos según el mundo, tanto al vender como al comprar. Los precios van en monedas enteras y nunca bajan de una.
- **Estante diario.** De las herramientas que declara `goods`, cada día del reloj del mundo (`clock_time(tick).day`) el mercado pone `catalogSize` de cada familia (`ToolKind`) sobre el estante, elegidas ordenándolas por `derive_seed(semilla del día, herramienta)`. Es función de la semilla y del día, nunca de un flujo con estado, así que dos clientes ven el mismo estante. Se muestra de la más barata a la más cara.
- **Lo básico (`basics`).** Las herramientas con que se empieza (`flint_axe`, `stone_pickaxe`, `fiber_net`) están todos los días en todos los talleres, además de las `catalogSize` del día (`EconomyCatalog::is_basic`). El jugador aterriza sin nada: las piezas de su nave, o lo que recoja a mano, pagan las dos en cualquier planeta (lo comprueba un test).
- **Comerciantes.** Dos tipos (`MerchantKind`): `merchants` lista los mercados (el `market_stall` y las cuatro tiendas de materiales: `lumber_yard`, `quarry_yard`, `herbalist` y `foundry`, zona `market`), que compran lo recolectado y venden materiales; `smiths` lista los talleres de herramientas (hoy `smithy`, `sawmill` y `net_loft`, zona `workshops`), que solo venden y mejoran herramientas. Un blueprint no puede estar en las dos listas.
- **Enfoque de los talleres (`focus`).** Cada taller puede tratar solo algunas familias de herramientas: la herrería picos y mazos, el aserradero hachas, el taller de redes redes (`EconomyCatalog::workshop_focus`; vacío = todas). Su estante son las ofertas de esas familias más lo básico, y solo mejora herramientas de ellas. Un `focus` de algo que no está en `smiths` es error de carga (`FocusOutsideWorkshops`).
- **Mejorar (`upgrade_tool`).** Una herramienta con `upgrade` en `items.json` (`to`, `coins`, `needs`) se convierte en la siguiente de su familia: gasta las monedas y los materiales, quita una unidad de la vieja y da la nueva (`MissingMaterials`, `TooPoor`, `NotOffered`).
- **Surtido por tienda (`shelves`).** Un mercado puede tener su propio surtido: la maderería madera, tablones y cuerda, la cantera piedra, ladrillo y mineral, el herbolario plantas y huesos, la fundición hierro, brasas y gemas (`EconomyCatalog::shelf`). El que no lo tiene vende `stock`. Todos compran lo mismo. Un surtido de algo que no está en `merchants` (`ShelfOutsideMarkets`) o vacío (`EmptyShelf`) es error de carga.
- **Materiales de tienda.** `plank`, `brick`, `rope` e `iron_bar` no salen de ninguna entidad: se compran, y los piden la cantera, la fundición y las herramientas de hierro.
- **Materiales a la venta.** `stock` son los items que vende un mercado sin surtido propio, siempre disponibles, a su precio de compra del planeta multiplicado por `buyMarkup` (porcentaje, mínimo 100): `Market::buy_price`. El estante diario de herramientas es de la herrería. `pick_merchant` elige el más cercano a menos de `TRADE_REACH` columnas y `TRADE_LEVEL_REACH` bloques de los pies; en un empate gana el id menor.
- **Comercio.** Vender (`sell_item`) saca del inventario hasta lo pedido (lo que lleve, si lleva menos) y paga el precio del mercado; comprar una herramienta (`buy_tool`, en la herrería) cobra el precio del estante y la da al cinturón; comprar un material (`buy_item`, en el mercado) cobra una unidad y la guarda en la mochila (`NotForSale`, `NoRoom`). No se vende lo que las aldeas no compran, ni se compra lo que no está hoy en el estante o sin monedas suficientes (una herramienta se puede comprar otra vez: el cinturón la cuenta) (`TradeError`).

El dominio no dibuja nada ni conoce teclas: la tienda vive en el cliente (`src/shop`).

## Formato de `economy.json`

```json
{
  "schemaVersion": 1,
  "currency": "Monedas",
  "merchants": ["market_stall"],
  "smiths": ["smithy", "sawmill"],
  "focus": { "smithy": ["pickaxe", "hammer"], "sawmill": ["axe"] },
  "stock": ["wood", "stone"],
  "shelves": { "market_stall": ["wood"] },
  "buyMarkup": 200,
  "planetSpread": 20,
  "catalogSize": 3,
  "basics": ["flint_axe", "stone_pickaxe", "fiber_net"],
  "prices": [{ "item": "wood", "coins": 2 }],
  "goods": [{ "tool": "bone_axe", "coins": 30 }]
}
```

- `prices`: monedas base por unidad vendida; cada item del catálogo debe tener la suya (lo comprueba un test del contenido real). `goods`: herramientas a la venta con su precio base; ninguna es de las iniciales.
- Los textos van sin tildes: la fuente por defecto de Macroquad no las dibuja.

## Catálogo de API pública

### `catalog.rs`

- [`parse_economy`](catalog.rs) — Parsea y valida la economía contra los items y las entidades que nombra.
  - Firma: `pub fn parse_economy( json: &str, items: &ItemCatalog, entities: &EntityCatalog, ) -> Result<EconomyCatalog, EconomyError> {`
- [`EconomyCatalog`](catalog.rs) — El contenido validado: `currency`, `is_merchant`, `base_price`, `goods` y `catalog_size`.
- [`EconomyError`](catalog.rs) — Todo lo que el contenido puede declarar mal.
- [`Good`](catalog.rs) — Una herramienta a la venta, su precio base y su familia.
- [`EconomyCatalog::workshop_focus`](catalog.rs) — Las familias de herramientas de un taller; vacío si trata todas.
  - Firma: `pub fn workshop_focus(&self, blueprint: &str) -> &[ToolKind] {`
- [`upgrade_tool`](trade.rs) — Convierte una herramienta llevada en la siguiente de su familia y devuelve su id.
  - Firma: `pub fn upgrade_tool( toolbelt: &mut Toolbelt, inventory: &mut Inventory, wallet: &mut Wallet, items: &ItemCatalog, tool: &str, ) -> Result<String, TradeError> {`
- [`Market::open`](catalog.rs) — El mercado de la semilla en un día: porcentaje del planeta y estante.
  - Firma: `pub fn open(economy: &EconomyCatalog, seed: u64, day: u64) -> Self {`
- [`Market::sell_price`](catalog.rs) — Las monedas que da una unidad de un item, si las aldeas lo compran.
  - Firma: `pub fn sell_price(&self, economy: &EconomyCatalog, item: &str) -> Option<u32> {`
- [`Market::offers`](catalog.rs), [`Market::offer`](catalog.rs), [`Market::percent`](catalog.rs), [`Market::day`](catalog.rs) — El estante (barato primero), una oferta por herramienta, el porcentaje del planeta y el día.
- [`Offer`](catalog.rs), [`Market`](catalog.rs) — Una herramienta del estante con su precio y el mercado.
- [`ECONOMY_SCHEMA_VERSION`](catalog.rs), [`MAX_PLANET_SPREAD`](catalog.rs) — La versión del esquema y la mayor variación de precios entre planetas (90 %).

#### Funciones y métodos

- [`EconomyCatalog::currency`](catalog.rs) — Cómo se llama el dinero, en plural, tal como lo escribe la tienda.
  - Firma: `pub fn currency(&self) -> &str {`
- [`EconomyCatalog::is_merchant`](catalog.rs) — Si una entidad de este plano comercia.
  - Firma: `pub fn is_merchant(&self, blueprint: &str) -> bool {`
- [`EconomyCatalog::merchant_kind`](catalog.rs) — Qué comercia una entidad de este plano, si comercia: materiales en un mercado, herramientas en una herrería.
  - Firma: `pub fn merchant_kind(&self, blueprint: &str) -> Option<MerchantKind> {`
- [`EconomyCatalog::stock`](catalog.rs) — Los materiales que vende un mercado, en el orden del archivo.
  - Firma: `pub fn stock(&self) -> &[String] {`
- [`EconomyCatalog::shelf`](catalog.rs) — Los materiales que vende el mercado de un plano: su surtido, o el común si no tiene.
  - Firma: `pub fn shelf(&self, blueprint: &str) -> &[String] {`
- [`EconomyCatalog::is_stocked`](catalog.rs) — Si algún mercado vende el item.
  - Firma: `pub fn is_stocked(&self, item: &str) -> bool {`
- [`EconomyCatalog::base_price`](catalog.rs) — Las monedas base que vale una unidad de `item`, si los poblados la compran.
  - Firma: `pub fn base_price(&self, item: &str) -> Option<u32> {`
- [`EconomyCatalog::goods`](catalog.rs) — Las herramientas que pueden tener los comerciantes, en el orden del archivo.
  - Firma: `pub fn goods(&self) -> &[Good] {`
- [`EconomyCatalog::catalog_size`](catalog.rs) — Cuántas herramientas ofrece un comerciante a la vez.
  - Firma: `pub const fn catalog_size(&self) -> usize {`
- [`Market::buy_price`](catalog.rs) — Las monedas que cuesta una unidad de `item` en un mercado, si la tiene: el precio que pagan los poblados, con recargo.
  - Firma: `pub fn buy_price(&self, economy: &EconomyCatalog, item: &str) -> Option<u32> {`

### `goal.rs`

- [`next_goal`](goal.rs) — La herramienta más barata del herrero que el jugador aún no lleva, a su precio en este planeta; `None` si las tiene todas.
  - Firma: `pub fn next_goal(economy: &EconomyCatalog, market: &Market, carried: &Carried) -> Option<Goal> {`
- [`sale_worth`](goal.rs) — Las monedas que daría vender toda la mochila en un mercado; la guía lo usa para saber si ya juntó lo de un hacha.
  - Firma: `pub fn sale_worth(economy: &EconomyCatalog, market: &Market, inventory: &Inventory) -> u64 {`
- [`Goal`](goal.rs) — La próxima mejora por la que ahorrar: herramienta y monedas; `share` dice qué fracción del precio cubre una cartera.
  - Declaración: `pub struct Goal { pub tool: String, pub coins: u32 }`
- [`Market::good_price`](catalog.rs) — Lo que cuesta una herramienta en este planeta, esté o no en el estante de hoy.
  - Firma: `pub fn good_price(&self, economy: &EconomyCatalog, tool: &str) -> Option<u32> {`

### `trade.rs`

- [`Wallet`](trade.rs) — Las monedas del jugador: `with`, `coins`, `earn` (satura) y `spend` (solo si alcanza).
- [`sell_item`](trade.rs) — Vende hasta `amount` unidades de un item y devuelve las monedas ganadas.
  - Firma: `pub fn sell_item( inventory: &mut Inventory, wallet: &mut Wallet, market: &Market, economy: &EconomyCatalog, item: &str, amount: u32, ) -> Result<u64, TradeError> {`
- [`buy_tool`](trade.rs) — Compra una herramienta del estante y devuelve su precio.
  - Firma: `pub fn buy_tool( toolbelt: &mut Toolbelt, wallet: &mut Wallet, market: &Market, items: &ItemCatalog, tool: &str, ) -> Result<u32, TradeError> {`
- [`buy_item`](trade.rs) — Compra una unidad de un material del mercado y devuelve su precio.
- [`TradeError`](trade.rs) — Por qué no hubo trato: `NothingToSell`, `NotOffered`, `TooPoor`.

#### Funciones y métodos

- [`Wallet::with`](trade.rs) — Una cartera con `coins` monedas.
  - Firma: `pub const fn with(coins: u64) -> Self {`
- [`Wallet::coins`](trade.rs) — Las monedas que tiene.
  - Firma: `pub const fn coins(&self) -> u64 {`
- [`Wallet::earn`](trade.rs) — Suma monedas, sin pasar del mayor número posible.
  - Firma: `pub fn earn(&mut self, coins: u64) {`
- [`Wallet::spend`](trade.rs) — Quita `coins` monedas si hay tantas.
  - Firma: `pub fn spend(&mut self, coins: u64) -> bool {`

### `merchant.rs`

- [`pick_merchant`](merchant.rs) — El comerciante más cercano a los pies dentro del alcance.
- [`within_reach`](merchant.rs) — A cuántas columnas de los pies está una entidad si se puede hacer algo en ella desde ahí; lo usan los comercios y la nave.
  - Firma: `pub fn pick_merchant<'a>( feet: Feet, entities: impl IntoIterator<Item = &'a Entity>, economy: &EconomyCatalog, ) -> Option<Merchant> {`
- [`Merchant`](merchant.rs) — Un comerciante al alcance: id, ancla, blueprint y distancia.
- [`TRADE_REACH`](merchant.rs), [`TRADE_LEVEL_REACH`](merchant.rs) — 3 columnas y 2 bloques.

### `part.rs`

- [`with_wallet`](part.rs) — `systems` con la parte de la cartera escrita; las demás quedan como estaban.
  - Firma: `pub fn with_wallet(mut systems: serde_json::Value, wallet: &Wallet) -> serde_json::Value {`
- [`saved_wallet`](part.rs) — La cartera que registra el guardado, o `None` si es anterior a la parte o de otra versión.
  - Firma: `pub fn saved_wallet(systems: &serde_json::Value) -> Option<Wallet> {`
- [`ECONOMY_PART`](part.rs), [`ECONOMY_PART_VERSION`](part.rs) — La clave de la parte y su versión.
