# NPC

Este dominio contiene a los personajes no jugadores: quién nace en cada chunk (según las reglas del dominio `ai`), el deambular que los mueve y el conjunto de los que están vivos. Reutiliza el suelo del jugador (`iso::player::PlayerGround`) para preguntar por columnas y ocupantes, de modo que un personaje ve el mismo mundo que el jugador.

Un personaje va de casilla en casilla (las gradas y el escalar son para una lógica cuyo `NpcGait::climbs` sea cierto), y cómo llega a la siguiente lo decide el suelo (`plan_npc_step`):

- **Camina** por suelo seco de su mismo nivel, en las ocho direcciones, sin cortar una esquina cerrada.
- **Sube y baja gradas**: solo por el eje del tramo, y lo cruza entero hasta la casilla de más allá (un paso de dos casillas), con los mismos peldaños y saltitos que el jugador (`get_stairs_rise`, `get_stairs_hop`). Nunca se queda parado en una grada.
- **Escala** un bloque exactamente un nivel más alto, de frente: camina hasta la pared, se iza con la curva del jugador (`get_climb_rise`/`get_climb_advance`, `PLAYER_CLIMB_TICKS`) y sigue andando hasta el centro.
- **Cae** a un suelo exactamente un nivel más bajo, de frente: camina hasta pasar el borde (`NPC_DROP_EDGE`) y cae con la gravedad del jugador.

No nada; un desnivel de dos bloques o más, el agua y lo sólido le cierran el paso, y nunca se aleja más de `NpcGait::leash` columnas de la casilla en la que nació. La IA es un deambular: descansa un rato, elige una vecina abierta (las ocho, empezando por una al azar), pasea unas casillas en esa dirección y vuelve a descansar. Cuánto, a qué paso y si salta, huye o va de lado lo fija el `NpcGait` de su lógica (dominio `ai`). Nadie entra en la casilla del jugador ni en una que otro personaje ocupa, cruza o a la que va.

Todo es determinista: quién nace sale de la semilla, del chunk y de su suelo (`derive_seed` + `lattice_at`), y cada personaje decide con su propio flujo (`DustRandom` sembrado con su id, que es la clave de su casilla de origen). Avanzan solo en el paso fijo. **No se guardan**: al volver un chunk, sus personajes nacen otra vez en casa.

Cada personaje tiene además un **aspecto** (`npc_look(logic, id)`): un tinte de la paleta de su lógica y un tamaño dentro de su rango. Sale de su id con un flujo aparte del que usa para deambular, así que no se guarda nada y vuelve con el mismo aspecto.

Cada entidad del catálogo decide su lógica con `"npc": "basic"` en `entities.json` (`NpcLogic`); sin esa clave no tiene comportamiento NPC y el WFC y la colocación la ignoran. Cada lógica (`ai`) pone su paso (`NpcGait`), su cuerpo (`NpcLogic::body_size`), su aspecto (`NpcLogic::look_rule`) y su regla de nacimiento; la maquinaria de pasos de `wander.rs` es común.

La lógica **`basic`** (`ai/basic.rs`) es la del cangrejo y la de futuros animales sencillos: nace en la arena seca de la playa (`basic::spawn`, hasta `PER_CHUNK` por chunk, con un flujo propio, y su id lleva `ID_BIT`), corretea con correa corta, **no escala ni toma gradas** (solo pisa suelo de su nivel o uno más bajo; cae como cualquiera), da la vuelta si a mitad de paseo se topa con un bloque más alto, el agua o su correa, y camina de lado: mira a través de su camino (`facing_for`), del lado al que ya miraba, o hacia la cámara si los dos lados empatan. Los aldeanos se retiraron por ahora.

Qué animal es lo decide el `id` de la entidad (`NpcKind::of_entity`): `crab`, `rabbit` y `chicken` (la gallina blanca y la parda de los poblados: pasean por calles y huertos, se paran a picotear y huyen del jugador que corre a su lado) son los que existen, y cada una trae su paso, cuerpo, aspecto y regla de nacimiento (`basic::Animal`). El **conejo** (`basic::rabbit`) nace en la hierba (hasta 2 por chunk), deambula con correa de 5 casillas, mira hacia donde va y, como el cangrejo, no escala ni toma gradas; a diferencia de él **tampoco baja de un bloque** (`NpcGait::drops` falso), así que cualquier desnivel le cierra el paso. Da saltos pequeños: en cada paso sobre suelo llano, con probabilidad `NpcHop::chance`, `step_npc` lo marca como salto (`NpcStep::hop`) y sus pies suben `NpcHop::per_step` parábolas de `NpcHop::height` bloques (cada saltito recorre una parte de la casilla; `Npc::hopping`, `NpcMotion::Hopping`). Es solo para lucir: aterriza en la casilla a la que iba, al mismo nivel, y colisión y planificación no lo ven. La vista elige las fases del salto (`hop_phase`) de la hoja `jump`.

El **pájaro** (`basic::bird`, `"bird"`) nace en la hierba (hasta 3 por chunk), picotea y da pasitos con correa de 6 casillas y, a diferencia de la gallina, huye de cualquiera que se acerque a una casilla, también caminando (`NpcFlee::alert`, `Npcs::set_watcher`), pero antes **se queda mirando** `NpcFlee::delay` ticks (`Npc::startle`), así que se le ve de cerca. Huye **volando**: al arrancar la huida `Npc::flying` queda activo y sus pies suben hasta `NpcFlee::lift` bloques con una rampa suave (sube en la primera casilla y, si no es `vanish`, baja en la última), de modo que no toca el suelo entre las casillas de la huida; cada casilla es un aleteo de la hoja `jump` (`Npc::hopping` devuelve el avance por casilla mientras vuela). Vuela sobre el mismo camino que habría andado: sigue sin cambiar de nivel. Con `NpcFlee::vanish` mantiene el rumbo con el que despegó (no se desvía ni da la vuelta; si algo le cierra el paso, desaparece ahí), despega despacio (su paso y su altura crecen durante las primeras casillas) y no baja ni se detiene (`NpcFlee::lift` es lo que sube por casilla y sigue subiendo hasta salir de vista): al acabar la huida `Npc::gone` queda activo y la manada lo retira (`Npcs::step`); vuelve solo si su chunk se recarga.

Cada personaje tiene un **cuerpo** (`Npc::body`): un cuadrado centrado en sus pies de este tick, que lo sigue en cada paso, escalada y caída, con el lado y la altura de su clase (`NpcLogic::body_size`: una concha baja y ancha para `basic`) escalados por su aspecto. El jugador no choca con ellos ni rebota: los atraviesa y es el personaje quien cede. `Npcs::set_presser` da la posición y el nivel de los pies del jugador, y el personaje cuyo cuerpo toca (`NpcBody::pressed_by`, con `PLAYER_RADIUS`) y no está a mitad de paso da un paso de una casilla en la dirección contraria (`Npc::shove`, `away_step`). Los lados de los cuerpos siguen el tamaño real de cada animal. Entre ellos se apartan por las casillas que reclaman.

No dibuja nada ni conoce sprites: la vista vive en el cliente (`src/npc`).

## Catálogo de API pública

### `wander.rs`

#### Funciones y métodos

- [`Npc::new`](wander.rs) — Un personaje nacido en `home`, a `elevation`, con un primer descanso sacado de su propio flujo para que los vecinos no arranquen a la vez.

- [`Npc::pose`](wander.rs) — Dónde tiene los pies ahora: punto de la rejilla, nivel del suelo o del peldaño que pisa y cuánto está su cuerpo por encima.

- [`Npc::position`](wander.rs) — Dónde está sobre el suelo, en las coordenadas del jugador.

- [`Npc::render_pose`](wander.rs) — Dónde se dibuja a `alpha` del camino entre el tick anterior y este; al pasar un borde el suelo cambia de golpe y los pies no.

- [`Npc::target`](wander.rs) — La casilla a la que va, si hay un paso en curso.

- [`Npc::claims`](wander.rs) — Si ocupa `cell`: está en ella, va hacia ella o la está cruzando (la grada de un tramo).

- [`Npc::climbing`](wander.rs) — Cuánto lleva del izado sobre un reborde, o `None` si no está en una pared.

- [`Npc::motion`](wander.rs) — Qué hace este tick: `Idle`, `Walking`, `Climbing` o `Falling`.

- [`NpcStep::span`](wander.rs) — Casillas que cubre el paso: dos por un tramo de gradas, una en los demás.

- [`get_npc_climb`](wander.rs) — Una escalada a `progress` de su paso entero: parte de la casilla avanzada, parte del bloque subida y, mientras está en la pared, cuánto lleva del izado.

- [`get_npc_fall`](wander.rs) — Bloques que ha caído un cuerpo `ticks` ticks después de pasar un borde, uno como mucho.

- [`can_npc_stand`](wander.rs) — Si un personaje puede estar en `cell`: suelo seco, que no sea grada, sin nada sólido; con `level`, exactamente a ese nivel.

- [`plan_npc_step`](wander.rs) — El paso que `npc` daría hacia `heading` (caminar, gradas, escalar o caer), o `None` si ese lado está cerrado.

- [`step_npc`](wander.rs) — Un tick de `npc`: descansa, arranca un paseo o continúa el paso en curso.
- [`Npc::with_gait`](wander.rs) — El mismo personaje moviéndose con `gait` en lugar de la de su lógica.
  - Firma: `pub fn with_gait(mut self, gait: NpcGait) -> Self {`
- [`Npc::speed`](wander.rs) — Columnas que avanza por tick ahora: el paso de su andar, o el de la huida mientras está asustado.
  - Firma: `pub fn speed(&self) -> f64 {`
- [`Npc::hopping`](wander.rs) — Cuánto lleva del salto en el aire (`0` despega, `1` aterriza), o `None` cuando no salta.
  - Firma: `pub fn hopping(&self) -> Option<f64> {`
- [`facing_for`](wander.rs) — Hacia dónde mira un personaje de `gait` mientras se dirige a `heading`, habiendo mirado a `before`.
  - Firma: `pub fn facing_for(gait: NpcGait, heading: (i32, i32), before: GridPoint) -> GridPoint {`

#### Constantes

- [`NPC_SPEED`](wander.rs) — Velocidad de paseo, en columnas por segundo de simulación: más lenta que el caminar del jugador.
  - Declaración: `pub const NPC_SPEED: f64 = 1.2;`

- [`NPC_STEP`](wander.rs) — Columnas que avanza por tick.
  - Declaración: `pub const NPC_STEP: f64 = NPC_SPEED / TICKS_PER_SECOND as f64;`




- [`NPC_BLOCKED_REST_TICKS`](wander.rs) — El descanso de quien no tiene salida, antes de volver a intentarlo.
  - Declaración: `pub const NPC_BLOCKED_REST_TICKS: i32 = 20;`

- [`NPC_CLIMB_APPROACH`](wander.rs) — Parte de la casilla que camina hasta la pared antes de izarse.
  - Declaración: `pub const NPC_CLIMB_APPROACH: f64 = 0.3;`

- [`NPC_CLIMB_SETTLE`](wander.rs) — Parte de la casilla que camina hasta el centro después del izado.
  - Declaración: `pub const NPC_CLIMB_SETTLE: f64 = 0.25;`

- [`NPC_DROP_EDGE`](wander.rs) — Parte del paso en la que quien baja de un bloque deja el borde y cae.
  - Declaración: `pub const NPC_DROP_EDGE: f64 = 0.6;`

#### Tipos

- [`NpcMotion`](wander.rs) — Lo que hace un personaje, para quien lo dibuja.

- [`NpcMove`](wander.rs) — Cómo llega un paso a la casilla siguiente: `Walk`, `Stairs`, `Climb` o `Drop`.

- [`NpcStep`](wander.rs) — Un paso en curso: hacia dónde, de qué tipo y cuántos niveles gana.

- [`NpcPose`](wander.rs) — Dónde están los pies: punto, nivel del suelo bajo ellos y altura del cuerpo sobre él.

- [`Npc`](wander.rs) — Un personaje: su casa, la casilla que pisa, su nivel, el paso en curso, hacia dónde mira, cuánto le queda de descanso y cuántos pasos lleva asentados (`footfalls`, que el cliente oye como pisadas).

### `body.rs`

#### Funciones y métodos

- [`Npc::body`](body.rs) — Su cuerpo este tick: un cuadrado centrado en sus pies, escalado por su aspecto, que lo sigue en cada paso, escalada y caída.


- [`NpcBody::covers`](body.rs) — Si su cuadrado entra en `cell`.


- [`Npcs::set_presser`](crowd.rs) — Dónde está el cuerpo del jugador, para que los personajes a los que toca cedan el paso.
- [`NpcBody::pressed_by`](body.rs) — Si un cuerpo del jugador en `point` con los pies en `feet` lo presiona: sus cuadrados se solapan.
  - Firma: `pub fn pressed_by(&self, point: GridPoint, feet: f64) -> bool {`

#### Constantes


#### Tipos

- [`NpcBody`](body.rs) — Dónde está el cuerpo de un personaje ahora y cuánto mide.

### `spawn.rs`

#### Funciones y métodos

- [`spawn_npcs`](spawn.rs) — Los personajes que nacen en `chunk`: para cada `NpcLogic` que declara el catálogo (`"npc"` en `entities.json`), los que da su regla de nacimiento. Misma semilla, chunk, suelo y catálogo dan siempre los mismos.
  - Firma: `pub fn spawn_npcs<G: PlayerGround>( seed: u64, chunk: ChunkCoord, ground: &G, in_village: impl Fn(i32, i32) -> bool, ) -> Vec<Npc> {`
- [`logics_in`](spawn.rs) — Las lógicas de NPC que usa `catalog`, una vez cada una, en el orden en que aparecen.
  - Firma: `pub fn logics_in(catalog: &EntityCatalog) -> Vec<NpcLogic> {`
- [`kinds_in`](spawn.rs) — Los animales que declara `catalog`: toda entidad con lógica `npc` cuyo id nombra uno que el juego conoce.
  - Firma: `pub fn kinds_in(catalog: &EntityCatalog) -> Vec<NpcKind> {`
- [`spawn_npcs_in`](spawn.rs) — [`spawn_npcs`] para un mundo con poblados: `in_village` dice si una columna está dentro de uno.
  - Firma: `pub fn spawn_npcs_in<G: PlayerGround>( seed: u64, chunk: ChunkCoord, ground: &G, catalog: &EntityCatalog, in_village: &dyn Fn(i32, i32) -> bool, ) -> Vec<Npc> {`

#### Constantes





### `crowd.rs`

#### Funciones y métodos

- [`Npcs::sync`](crowd.rs) — Ajusta el conjunto a los chunks vivos: se van los de un chunk que salió y `spawn` da los de uno que llegó. Devuelve si cambió alguien.
  - Firma: `pub fn sync( &mut self, live: &[ChunkCoord], mut spawn: impl FnMut(ChunkCoord) -> Vec<Npc>, ) -> bool {`

- [`Npcs::step`](crowd.rs) — Avanza a todos `ticks` ticks, en orden de id; nadie entra en la casilla de `player` ni en la de otro.
  - Firma: `pub fn step<G: PlayerGround>(&mut self, ground: &G, player: WorldCoord, ticks: u32) {`

- [`Npcs::iter`](crowd.rs) — Todos, en orden de id.
  - Firma: `pub fn iter(&self) -> impl Iterator<Item = &Npc> {`

- [`Npcs::len`](crowd.rs) — Cuántos personajes hay vivos.
  - Firma: `pub fn len(&self) -> usize {`

- [`Npcs::is_empty`](crowd.rs) — Si no hay nadie vivo.
  - Firma: `pub fn is_empty(&self) -> bool {`
- [`Npcs::set_watcher`](crowd.rs) — Dice a la manada dónde está el jugador, ande como ande: los animales alerta cercanos echan a volar.
  - Firma: `pub fn set_watcher(&mut self, watcher: Option<WorldCoord>) {`

- [`Npcs::set_threat`](crowd.rs) — Dice a la manada dónde está un jugador que corre (`None` cuando nadie corre).
  - Firma: `pub fn set_threat(&mut self, threat: Option<WorldCoord>) {`

#### Tipos

- [`Npcs`](crowd.rs) — Los personajes de los chunks vivos, en orden de id. No se guardan.

### `look.rs`

#### Funciones y métodos

- [`npc_look`](look.rs) — El aspecto del personaje `id`: siempre el mismo para el mismo personaje.
  - Firma: `pub fn npc_look(id: u64) -> NpcLook {`

#### Constantes



#### Tipos

- [`NpcLook`](look.rs) — Cómo se ve un personaje: su tinte y su tamaño.
