# Shop (cliente)

La tienda que abre un comerciante, en el cliente. Las reglas (precios, estante, tratos) viven en [`iso::economy`](../../crates/iso/src/economy/mod.md); esta carpeta las convierte en filas que el jugador elige, recuerda lo que la tienda abierta tiene en pantalla y coloca sus piezas en cada tamaño de pantalla. Las pinta `ui::draw_shop` con el kit ([`ui`](../ui/mod.md)); el pegamento con el juego está en `src/game/shop.rs`. En «Mejorar» cada fila lleva sus materiales (`needs`, de tipo `Price`) y se pintan con el mismo componente que construir y los niveles: icono y «tengo/necesito» (la fila solo se apaga, sin texto rojo). Todo lo de aquí es puro y se prueba; los textos van sin tildes (la fuente por defecto de Macroquad no las dibuja).

**Cómo se juega.** Sobre cada puesto de mercado (`market_stall`) en pantalla flota un icono sin texto (una moneda en un disco crema sobre el mercado, un martillo sobre la herrería; `mark.rs`) que sube y baja, pero solo mientras el jugador está al alcance de ese puesto (y entonces late). Con el puesto al alcance el botón de acción pasa a «Comerciar» y la acción de recolectar (`E` en PC, tocar el botón redondo en móvil) abre la tienda; el jugador queda quieto mientras está abierta y se cierra sola si deja de haber un comerciante al alcance.

- Dos tipos de comerciante (`iso::economy::MerchantKind`). El **mercado** (`market_stall`, `lumber_yard`, `quarry_yard`, `herbalist` y `foundry`) solo vende y compra materiales: pestañas **Vender** y **Comprar** (los materiales de su surtido, `Shop::shelf`, al precio marcado). Los **talleres** (`smithy`, `sawmill` y `net_loft`, zona `workshops` del poblado) son donde se compran y se mejoran las herramientas; cada uno trata solo algunas familias (`economy.json` `focus`: la herrería picos y mazos, el aserradero hachas, el taller de redes redes) y todos ofrecen lo básico. Dos pestañas: «Herramientas» (el estante del día) y «Mejorar» (`Tab::Upgrade`): una fila por herramienta que lleva y que el taller puede convertir en la siguiente de su familia, con los materiales y las monedas; se apaga con el motivo en rojo si falta algo, y al tratarla cambia la vieja por la nueva (`RowAction::Upgrade`). Las pestañas de un taller ocupan el sitio de las de un mercado: `Shop::resolve` traduce lo que pulsa el jugador.
- Las herramientas básicas (`EconomyCatalog::is_basic`) dejan el estante cuando el jugador ya tiene una.
- Pestañas **Vender** (lo que lleva y las aldeas pagan, una fila por item sumando slots: elegirla vende todas las unidades) y **Comprar** (materiales en el mercado; en la herrería, el estante del día de herramientas, barato primero; una fila apagada, con su estilo disabled, es la que no se puede comprar: si no alcanzan las monedas, no dice nada; una herramienta se puede comprar otra vez y la fila dice cuántas tienes).
- Teclado: flechas o `W`/`S` suben y bajan, flechas o `A`/`D` cambian de pestaña, `Intro` o `Espacio` tratan la fila, `Esc` cierra. Puntero y táctil: tocar una pestaña la abre, tocar una fila la elige y tocar la elegida la trata (dos toques, para no vender sin querer), tocar la X o fuera del panel cierra.
- Cada trato suena (`ItemCollect`), vibra y deja un **toast** arriba con el icono del item o la herramienta, lo ocurrido y las monedas que se movieron («Vendiste Madera +28», «Compraste Trampa de bejuco -36»); intentar comprar lo que ya se tiene saca un toast rojo, y lo que no alcanza no dice nada. La cartera (una etiqueta rectangular redondeada con la moneda y la cuenta, sin palabras) se ve en la esquina cuando tiene monedas. Con la tienda abierta el mundo de fondo se desenfoca (`rendering::backdrop`).

La tienda abierta no se guarda: solo la cartera (`systems.economy`) y lo que cambió en el inventario.

## Catálogo de API pública

### `session.rs`

- [`Shop`](session.rs) — Una tienda abierta: pestaña, fila bajo el cursor y último mensaje. `open`, `press`, `clamp`, `say` y `advance`.
- [`Tab`](session.rs), [`ShopKey`](session.rs), [`ShopEvent`](session.rs) — Las pestañas, las teclas que entiende (venga del teclado, del puntero o de una escena) y lo que piden al juego.

### `rows.rs`

- [`rows`](rows.rs) — Las filas de una pestaña a partir de lo que lleva el jugador, su cartera y el mercado.
  - Firma: `pub(crate) fn rows(tab: Tab, stock: &ShopStock<'_>) -> Vec<ShopRow> {`
- [`trade`](rows.rs) — Hace el trato de una fila y dice qué pasó con las palabras de la tienda.
  - Firma: `pub(crate) fn trade( row: &ShopRow, carried: &mut Carried, wallet: &mut Wallet, market: &Market, economy: &EconomyCatalog, items: &ItemCatalog, ) -> Result<String, &'static str> {`
- La fila de una herramienta (`tool_detail`) dice su nivel, cuántas lleva y su perk (`shop.perk.*`): «Nivel 2 - Golpe en área».
- [`ShopRow`](rows.rs), [`RowAction`](rows.rs), [`ShopStock`](rows.rs) — Una línea de la tienda, lo que hace y de dónde se lee todo.

### `mark.rs`

- [`MarketMark`](mark.rs) — Un mercado en pantalla: dónde reposa su icono, su lado y si el jugador lo tiene al alcance.
- [`mark_pose`](mark.rs) — La pose del icono en un instante: sube y baja (`BOB_MS`), con fase propia por mercado, y late si está al alcance.
- [`hand_piece`](mark.rs), `SHIP_PIECE` — La pieza de lo recolectable a mano: la nave del minimapa (`ship_mark`) sobre el naufragio y la mano (`harvest_mark`) en el resto; la guía usa la misma nave.
- [`mark_side`](mark.rs), [`mark_rect`](mark.rs) — El lado según el ancho de casilla y el cuadrado que recibe el toque.

### `layout.rs`

- [`ShopLayout::new`](layout.rs) — Panel centrado, pestañas, botón de cierre, filas visibles (hasta 6, altas para un nombre y dos líneas debajo, con desplazamiento que sigue al cursor) y pie.
  - Firma: `pub(crate) fn new(width: f32, height: f32, count: usize, cursor: usize) -> Self {`
- [`ShopLayout::hit`](layout.rs) — Sobre qué está un punto (`Hit`): pestaña, fila, cierre, panel o fuera.
