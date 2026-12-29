# Drops

Este dominio guarda los items que hay en el suelo. Al derribar algo, su rendimiento no va directo al inventario: las piezas de la entidad que lo representan se quedan flotando alrededor de donde estaba y el jugador las recoge al pasar por encima. Lo que no cabe en el inventario se queda en el suelo hasta que haya sitio.

- **Qué cae** (`pieces.rs`, `Drops::spawn_pieces`): las propias piezas del kit de la entidad (`entity-parts.json`), no un montón genérico. Cada item de `items.json` declara en `pieces` los nombres de pieza que lo representan (`wood`: `trunk`, `log`, `branch`…) y el `parts.json` de cada modelo marca con `collect` cuáles de sus piezas se recogen (por defecto las que algún item declara; `put(..., collect=False)` en `vox_models.py` la deja de adorno, como los hongos pequeños de `mushrooms`, donde solo se recogen las setas grandes); `plan_pieces` elige, por item, entre las piezas recolectables, hasta `min(unidades, piezas de ese tipo, MAX_PIECE_DROPS)` piezas con un flujo sembrado, y **cada pieza vale una unidad**: una entidad con dos troncos da como mucho dos. Esas piezas no se desvanecen con el resto de la explosión: se quedan flotando donde caen (`rest_of`, a como mucho `PIECE_SCATTER` columnas) con su sprite (`Drop::piece`) y se recogen igual. Lo que ninguna pieza recolectable representa no cae: un test (`items_catalog_test`) exige que toda entidad recolectable tenga una pieza `collect` por cada item que da. Ya no hay montones genéricos con el icono del item.
- **Recogerlo** (`Drops::collect`, en el paso fijo): un montón recién caído espera `PICKUP_DELAY_TICKS`; después, si los pies están a `PICKUP_REACH` columnas y `PICKUP_LEVEL_REACH` bloques, entra al inventario todo lo que cabe y el resto se queda (`Collected::refused`).
- **Items sueltos** (`forage.rs`): además de lo que se tala, hay cosas tiradas por el terreno. Al abrir el mundo aparecen unas cuantas alrededor y, al explorar, sale una nueva cada `LOOSE_EVERY` columnas andadas, fuera de la pantalla (`LOOSE_RING`), hasta `LOOSE_MAX`; quedarse quieto no trae ninguna, y las que quedan a más de `LOOSE_LOST` se olvidan. Qué puede salir lo dice `loose` de cada item en `items.json` (superficies y peso). Se dibujan con la pieza que `looks` de `entity-parts.json` les da y se recogen como cualquier otra (`Drop::loose`).
- **Botín**: `Drops::leave` deja un item por su cuenta, sin que venga de una entidad; lo usan los items sueltos y los enemigos.
- **Guardado**: su propia parte versionada en `systems.drops` (`DROPS_PART`, `DROPS_PART_VERSION`), con el siguiente id para que nunca se repita. Al reabrir se dejan fuera los items que el catálogo ya no declara y los montones sin pieza de guardados anteriores.

Los items del suelo no viven en los chunks ni en el catálogo de entidades: no se generan, no colisionan y no proyectan sombra horneada. El cliente los dibuja (`src/harvest/drop_view.rs`).

## Catálogo de API pública

### `ground.rs`

#### Funciones y métodos

- [`Drops::list`](ground.rs) — Los montones, del más viejo al más nuevo.
  - Firma: `pub fn list(&self) -> &[Drop] {`
- [`Drops::collect`](ground.rs) — Deja pasar `ticks` y recoge en el inventario los montones al alcance de los pies que ya no esperan, tanto de cada uno como quepa.
  - Firma: `pub fn collect( &mut self, feet: Feet, inventory: &mut Inventory, items: &ItemCatalog, ticks: u32, ) -> Collected {`
- [`Drops::collect_magnetic`](ground.rs) — Como `collect`, con el imán alcanzando `magnet` veces su distancia habitual; el imán no arrastra lo que ningún slot admite, así que con la mochila llena el ítem se queda donde está.
  - Firma: `pub fn collect_magnetic( &mut self, feet: Feet, inventory: &mut Inventory, items: &ItemCatalog, ticks: u32, magnet: f64, ) -> Collected {`

- [`with_drops`](ground.rs) — `systems` con la parte de los montones escrita; las demás partes quedan como estaban.
  - Firma: `pub fn with_drops(mut systems: serde_json::Value, drops: &Drops) -> serde_json::Value {`
- [`saved_drops`](ground.rs) — Los montones que registra el guardado, o `None` si es anterior a la parte o de otra versión.
  - Firma: `pub fn saved_drops(systems: &serde_json::Value, items: &ItemCatalog) -> Option<Drops> {`
- [`Drops::spawn_pieces`](ground.rs) — Deja flotando cada pieza elegida por `plan`, donde su pieza de `parts` queda en reposo al terminar la explosión.
  - Firma: `pub fn spawn_pieces( &mut self, felled: Felled<'_>, parts: &EntityParts, seed: u64, picks: &[PiecePick], ground: &dyn Fn(i32, i32) -> Option<Floor>, ) {`
- [`inked_sprite`](ground.rs) — El gemelo con contorno del sprite de una pieza: `debris/p_<hash>` → `debris/i_<hash>`.
  - Firma: `pub fn inked_sprite(sprite: &str) -> String {`

#### Constantes

  - Declaración: `pub const DROP_SCATTER: f64 = 0.35;`
- [`PICKUP_REACH`](ground.rs) — Distancia máxima de los pies a un montón para recogerlo.
  - Declaración: `pub const PICKUP_REACH: f64 = 0.55;`
- [`PICKUP_DELAY_TICKS`](ground.rs) — Ticks que un montón nuevo espera en el suelo antes de poder recogerse: lo justo para verlo caer.
  - Declaración: `pub const PICKUP_DELAY_TICKS: u32 = 10;`
- [`PICKUP_LEVEL_REACH`](ground.rs) — Bloques máximos entre un montón y los pies para recogerlo.
  - Declaración: `pub const PICKUP_LEVEL_REACH: f64 = 1.5;`
- [`DROPS_PART`](ground.rs) / [`DROPS_PART_VERSION`](ground.rs) — Clave y versión de la parte de los montones dentro de `systems`.
- [`PIECE_SCATTER`](ground.rs) — Lo más lejos, en columnas, que queda una pieza flotante del centro de aquello de lo que salió.
  - Declaración: `pub const PIECE_SCATTER: f64 = 1.3;`
- [`MAGNET_REACH`](ground.rs) — Columnas desde los pies del jugador dentro de las cuales un montón que ya no espera es atraído.
  - Declaración: `pub const MAGNET_REACH: f64 = 1.6;`
- [`MAGNET_PULL`](ground.rs) — Columnas por tick que avanza un montón en el borde del imán; crece hasta [`MAGNET_PEAK`] junto a los pies.
  - Declaración: `pub const MAGNET_PULL: f64 = 0.04;`
- [`MAGNET_PEAK`](ground.rs) — Columnas por tick que avanza un montón justo junto a los pies.
  - Declaración: `pub const MAGNET_PEAK: f64 = 0.22;`

#### Tipos

- [`Drop`](ground.rs) — Un objeto en el suelo o un montón de un guardado anterior: id, item, cantidad, dónde está, en qué bloque, de dónde salió y cuántos ticks le quedan de espera.
- [`Felled`](ground.rs) — Lo derribado, tal como lo necesita la caída: id de instancia, ancla y bloque.
- [`StackGain`](ground.rs) — El slot de destino, el ítem y las unidades depositadas durante la recogida de un montón.
- [`Collected`](ground.rs) — Los totales recogidos por tipo de objeto, los depósitos por slot y si algo al alcance quedó fuera.
- [`Drops`](ground.rs) — Todos los montones del suelo.

- [`Left`](ground.rs), [`Drops::leave`](ground.rs) — Un item que se deja en el suelo por su cuenta.
- [`Drops::loose`](ground.rs), [`Drops::forget_loose`](ground.rs) — Los items sueltos y olvidar los que quedaron lejos.

### `forage.rs`

- [`Forage`](forage.rs) — Va dejando items sueltos según se anda: `new` con la semilla del mundo, `step` en el paso fijo.
- [`Spot`](forage.rs) — Lo que una columna libre ofrece: superficie y altura.
- [`LOOSE_MAX`](forage.rs), [`LOOSE_RING`](forage.rs), [`LOOSE_LOST`](forage.rs), [`LOOSE_EVERY`](forage.rs) — Cuántos, a qué distancia y cada cuánto.

### `pieces.rs`

#### Funciones y métodos

- [`PiecePlan::parts`](pieces.rs) — Los índices de las piezas elegidas.
  - Firma: `pub fn parts(&self) -> Vec<usize> {`
- [`plan_pieces`](pieces.rs) — Elige, por cada ítem de `yields`, hasta tantas piezas de `parts` como unidades tenga.
  - Firma: `pub fn plan_pieces( parts: &EntityParts, yields: &[HarvestYield], items: &ItemCatalog, seed: u64, ) -> PiecePlan {`

- [`PiecePlan::load`](pieces.rs) — Reparte todas las unidades de `yields` entre las piezas elegidas y dice lo que ninguna puede llevar.

#### Constantes

- [`MAX_PIECE_DROPS`](pieces.rs) — Lo máximo de piezas que deja flotando una tala.
  - Declaración: `pub const MAX_PIECE_DROPS: usize = 8;`
