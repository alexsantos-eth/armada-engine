# Combate

El combate del juego: hordas de enemigos de arcilla que salen del suelo alrededor del jugador (survivor) y las defensas que construye (tower defense). Todo son reglas puras y deterministas por tick; el cliente ([`src/combat`](../../../../src/combat/mod.md)) solo las dibuja, las hace sonar y paga lo que dan. Los números viven en [`data/combat.json`](../../../../data/combat.json).

**Cómo se juega.**

- **Hordas** (`waves.rs`). Hay una calma (75 s la primera, 60 s de día, 35 s de noche), un aviso 8 s antes y la horda. Cada una trae más enemigos (`crowd_of`, un 35 % más de noche), más duros (`toughness_of`), que pegan más (`fury_of`) y andan más rápido (`tempo_of`). Cada quinta trae al rey. No hay más de `ALIVE_MAX` en pie a la vez; el resto espera turno. Al superarla da monedas (el doble con una baliza cerca) y las chispas vuelan al jugador.
- **Enemigos** (`raider.rs`). `grunt` (normal), `runner` (rápido y débil, desde la 2), `brute` (lento y duro, desde la 3) y `king`. Salen entre 7 y 10 columnas del jugador donde haya camino, persiguen, golpean con un amague que se puede esquivar (`STRIKE_LANDS`) y al caer dejan una chispa de experiencia.
- **Camino** (`field.rs`). `ArenaMap` lee el terreno alrededor del jugador y `FlowField` lo inunda desde las presas (jugador, torres, baliza): todos los enemigos bajan por el mismo campo, así que cien cuestan lo mismo que uno. No cruzan agua ni saltan más de un nivel.
- **El jugador** (`hero.rs`). Ataca solo: piedras al más cercano y, según las mejoras, cocos que giran y estallidos de la llama. Cada nivel ofrece tres mejoras al azar (sembrado) de nueve, con cinco rangos. Se cura solo tras un rato sin golpes o junto a una baliza.
- **Defensas** (`structures.rs`). Torre de dardos (rápida, un blanco), catapulta (lenta, en área) y tótem de resina (frena), con tres niveles; la baliza cura, dobla el botín y es donde se despierta. Se reparan solas entre hordas.
- **Caer** no quita nada: la horda se retira, se repite tras una pausa y el jugador despierta en su baliza más cercana (o donde cayó).

**Dificultad.** Ajustada con partidas simuladas de 14 hordas: quieto y sin torres se cae entre la 3 y la 5; con un campamento de nivel 1 se aguanta hasta la 7–9; con uno de nivel 3, las 14.

**Guardado.** Su parte versionada en `systems.combat` (`COMBAT_PART`): la horda que toca, el nivel, la experiencia, los rangos y cada estructura con su vida. Los niveles sin gastar se deducen al cargar. Los enemigos no se guardan: al volver, la horda empieza de nuevo.

## Catálogo de API pública

### `arena.rs`

- [`Combat`](arena.rs) — La batalla entera. `step` avanza un tick alrededor de `HeroAt`; `take_events` entrega lo ocurrido; `offer`/`choose` son la elección de mejora; `build`, `raise`, `nearest_of`, `structure_at` y `retain_structures` son las defensas; `orbit` dice dónde está cada coco.
- [`CombatEvent`](arena.rs) — Lo que pasó en un tick, para el sonido, las astillas y las monedas.
- [`ARENA_RADIUS`](arena.rs), [`RISE_RING`](arena.rs), [`TRAIL_LOST`](arena.rs), [`ORBIT_RADIUS`](arena.rs) — Las distancias de la batalla.

### `catalog.rs`

- [`parse_combat`](catalog.rs) — Lee y valida `data/combat.json` contra los items y los blueprints.
- [`CombatCatalog`](catalog.rs) — `raider`, `structure`, `level` y `of_blueprint`.
- [`RaiderKind`](catalog.rs), [`StructureKind`](catalog.rs), [`Cost`](catalog.rs), [`affords`](catalog.rs), [`pay`](catalog.rs) — Qué hay, qué cuesta y cómo se paga.

### `field.rs`

- [`ArenaGround`](field.rs) — Lo que el combate pregunta al mundo: el nivel de una casilla y qué casillas están ocupadas.
- [`ArenaMap`](field.rs), [`FlowField`](field.rs) — El terreno leído y el campo de flujo hacia las presas.

### `hero.rs`

- [`Hero`](hero.rs) — Vida, nivel, experiencia y rangos. `restored`, `learn`, `offer`, `pick`, `wound`, `mend` y los multiplicadores (`might`, `haste`, `reach`, `magnet`, `masonry`).
- [`Upgrade`](hero.rs), [`xp_for`](hero.rs) — Las nueve mejoras y lo que cuesta cada nivel.

### `raider.rs`

- [`Raider`](raider.rs), [`RaiderAct`](raider.rs) — Un enemigo y lo que hace: sale, persigue, golpea o cae.

### `waves.rs`

- [`Raids`](waves.rs), [`RaidPhase`](waves.rs), [`RaidCue`](waves.rs) — El reloj de las hordas; `before` lo pone antes de una y `hurry` la adelanta.
- [`lineup`](waves.rs) — Quién viene en cada horda.

### `shots.rs`, `sparks.rs`, `structures.rs`, `part.rs`

- [`Shot`](shots.rs), [`Launch`](shots.rs) — Lo que vuela, que sigue a su blanco.
- [`Sparks`](sparks.rs) — Las chispas de experiencia, con imán; llenas, las nuevas se funden con la más cercana.
- [`Structure`](structures.rs) — Una defensa en pie: nivel, vida, recarga.
- [`with_combat`](part.rs), [`saved_combat`](part.rs) — La parte del guardado.
