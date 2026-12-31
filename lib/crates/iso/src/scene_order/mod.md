# Scene order

Este dominio calcula claves estables de profundidad, capas y presupuestos de streaming. Define el orden lógico con el que los elementos isométricos deben presentarse, independiente de cómo un backend concrete el dibujo.

También decide la oclusión del jugador (`iso_engine_core::scene_order`): qué sprites lo tapan —se dibujan después y su arte, medido con una `CoverMask`, cae sobre su caja— y cuánto se aclara cada uno mientras dura (`OcclusionFades`, 200 ms de ida y de vuelta). Son reglas puras sobre rectángulos de pantalla y claves; el cliente pone los rectángulos y dibuja el resultado.

Las claves deben ser comparables, reproducibles y suficientes para evitar ambigüedades entre elementos solapados. Los presupuestos expresan decisiones de datos y no ajustes específicos de rendimiento de GPU.

No ordena comandos de una biblioteca gráfica ni gestiona buffers. El renderer consume las claves ya calculadas.


**Motor.** La clave de profundidad, los presupuestos de streaming y la oclusión del jugador (`CoverMask`, `OcclusionFades`) viven en el motor isométrico, `iso_engine_core::scene_order` ([mod.md](../../../../../engine/crates/iso-engine-core/src/scene_order/mod.md), en inglés), y este módulo los reexporta: el juego los usa igual que antes, como `iso::scene_order`. Aquí solo queda lo propio de Armada.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `frame_selection.rs`

#### Funciones y métodos

- [`select_player_frame`](frame_selection.rs) — Elige la hoja y la columna con prioridad de nadar, trepar, el mortal, saltar, recolectar, idle y caminar. Recolectando, [`GatherInput`](frame_selection.rs) da la hoja del golpe (`PlayerSheet::Gather`) en la columna de la parte del golpe hecha (`swing`, de 0 a 1). En el agua manda [`SwimInput`](frame_selection.rs): la hoja de nado, con la columna de flotar, la del crol o la de bucear. En el aire, [`FlipInput`](frame_selection.rs) manda sobre las poses de salto: la hoja del mortal, en la columna que marca la parte del giro hecha.
  - Firma: `pub fn select_player_frame(input: PlayerFrameInput) -> PlayerFrame {`

### `poses.rs`

#### Funciones y métodos

- [`jump_pose`](poses.rs) — Pose de salto para `phase` según la tabla `poses` (o `None` si no hay).
  - Firma: `pub fn jump_pose(phase: JumpPhase, poses: JumpPoses) -> Option<i32> {`

- [`climb_pose`](poses.rs) — Secciones de igual longitud de un ascenso, limitadas a sus columnas primera y última.
  - Firma: `pub fn climb_pose(progress: f64, frames: i32) -> i32 {`

- [`idle_pose`](poses.rs) — Columna de reposo tras milisegundos reales transcurridos, en bucle una vez por periodo.
  - Firma: `pub fn idle_pose(ms: f64, frames: i32, period: f64) -> i32 {`

- [`walk_pose`](poses.rs) — Columna de caminar por distancia, incluido el pedaleo hacia atrás; cero es estar de pie.
  - Firma: `pub fn walk_pose(distance: f64, frames: i32, stride: f64) -> i32 {`

- [`swim_pose`](poses.rs) — Columna de nado por distancia nadada: un ciclo del crol cada `stride` columnas, repartido entre las columnas que hay desde flotar (la primera) hasta bucear (la última).
  - Firma: `pub fn swim_pose(distance: f64, columns: i32, stride: f64) -> i32 {`

- [`swim_dive_pose`](poses.rs) — La columna con la que se dibuja a quien está bajo la superficie: la última de la hoja.
  - Firma: `pub fn swim_dive_pose(columns: i32) -> i32 {`

- [`flip_pose`](poses.rs) — Columna del mortal por la parte del giro hecha, de `0.0` a `1.0`: las columnas de la hoja son los pasos iguales de una vuelta entera.
  - Firma: `pub fn flip_pose(turned: f64, columns: i32) -> i32 {`

#### Constantes

- [`SWIM_FLOAT_POSE`](poses.rs) — La columna de la hoja de nado en la que la figura se mantiene a flote: la primera.
  - Declaración: `pub const SWIM_FLOAT_POSE: i32 = 0;`
