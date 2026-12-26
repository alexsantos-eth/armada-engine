# AI

Este dominio dice cómo es cada animal: su lógica (`NpcLogic`), cómo anda (`NpcGait`), cuánto mide, qué aspecto puede tener y dónde nace. El deambular que los mueve y el conjunto de los vivos viven en el dominio `npc`, que lee de aquí.

Todo es dato determinista: no hay estado ni aleatoriedad propia. Quién nace en un chunk sale de la semilla, del chunk y de su suelo, igual que en `npc`. Añadir un animal es añadir un módulo con su `Animal` en `basic.rs` y su variante en `NpcKind`.

## Catálogo de API pública

### `kind.rs`

- [`NpcLogic`](kind.rs) — La lógica de un animal: cangrejo, conejo, gallina o ciervo.
- [`NpcGait`](kind.rs) — Cómo anda: paso, correa, descanso, paseo, y si trepa, cae, va de lado, da media vuelta, salta o huye.
- [`NpcFlee`](kind.rs) — Cuándo y cómo huye de un jugador cercano: radio, paso, casillas, si basta con que el jugador camine (`alert`) cuánto se eleva al huir (`lift`), cuántos ticks se queda mirando antes de salir (`delay`) y si se pierde de vista al terminar (`vanish`).
- [`NpcHop`](kind.rs) — El salto mayor: probabilidad, altura y pasos entre saltos.
- [`NpcLookRule`](kind.rs) — Los tintes y el rango de tamaño entre los que sale el aspecto de un personaje.
- [`NpcKind`](kind.rs) — Cada animal del juego, con sus métodos:
  - [`NpcKind::of_entity`](kind.rs) — El animal que nombra el id de una entidad, si lo hay.
  - [`NpcKind::logic`](kind.rs), [`NpcKind::animal`](kind.rs), [`NpcKind::gait`](kind.rs), [`NpcKind::body_size`](kind.rs), [`NpcKind::look_rule`](kind.rs) — Su lógica, sus reglas de nacimiento, su andar, su tamaño de cuerpo y su regla de aspecto.

### `basic.rs`

- [`Animal`](basic.rs) — Todo lo que distingue a un animal de la lógica `basic` de otro: id de nacimiento, dónde nace, cuánto bosque necesita.
- [`WOODS_REACH`](basic.rs) — Radio, en casillas, en que se cuentan árboles para los animales de bosque.
- Módulos [`crab`](basic.rs), [`rabbit`](basic.rs), [`chicken`](basic.rs), [`bird`](basic.rs) y [`deer`](basic.rs) — Las constantes de cada animal: paso, descanso, paseo, salto, huida y cantidad por chunk.
- [`spawn`](basic.rs) — Los animales de un `kind` que nacen en un chunk, sobre su suelo y, si son de poblado, dentro de uno.
