# Combate

El combate del juego: hordas de enemigos de arcilla que salen del suelo alrededor del jugador (survivor) y las defensas que construye (tower defense). Todo son reglas puras y deterministas por tick; el cliente ([`src/combat`](../../../../src/combat/mod.md)) solo las dibuja, las hace sonar y paga lo que dan. Los números viven en [`data/combat.json`](../../../../data/combat.json).

**Cómo se juega.**

- **Hordas** (`waves.rs`). Solo hay horda justo al cambiar de fase del día (`Sky::shift`): el aviso suena `WARNING_TICKS` (12 s) antes del cambio y la horda sale al llegar; la primera espera `FIRST_CALM` (75 s). Cada una trae más enemigos (`crowd_of`, un 35 % más de noche), más duros (`toughness_of`), que pegan más (`fury_of`) y andan más rápido (`tempo_of`). Cada quinta trae al rey. No hay más de `ALIVE_MAX` en pie a la vez; el resto espera turno. Al superarla da monedas (el doble con una baliza cerca) y las chispas vuelan al jugador.
- **La primera horda espera.** `Raids::hold` mantiene la calma mientras el jugador nuevo aprende ([`iso::guide`](../guide/mod.md)); al soltarla quedan `HELD_CALM` ticks y la horda espera al siguiente cambio de fase. Quien llega al paso de la horda con su defensa lista no espera al reloj: `Raids::summon` avisa en el acto y la horda empieza al acabar `WARNING_TICKS`.
- **Enemigos** (`raider.rs`). `grunt` (normal), `runner` (rápido y débil, desde la 2), `brute` (lento y duro, desde la 3) y `king`. Salen entre 7 y 10 columnas del jugador donde haya camino, persiguen, golpean con un amague que se puede esquivar (`STRIKE_LANDS`). Un golpe los encoge (`HURT_TICKS`); el último los tumba de espaldas en la dirección del golpe (`FALL_THROW`, `FALL_TICKS`) y su experiencia salta en hasta siete chispas que caen alrededor antes de poder recogerse (`HANG_TICKS`). Mareados no golpean.
- **Estados** (`ailments.rs`). Los mismos tres para enemigos y jugador (`Ailments`): **quemadura** (muerde seguido y dura poco; el agua la apaga), **veneno** (muerde despacio y mucho rato, frena y no deja cerrar las heridas) y **mareo** (tuerce cada paso; al jugador le retrasa los golpes y al enemigo no lo deja golpear). Se muestra uno solo: mareo, veneno, quemadura. Tras un mareo hay un respiro (`DAZE_STEADY`) y al rey le dura un tercio. Al jugador nunca lo matan: lo dejan en 1 de vida.
  - *Quién los causa al jugador* (`ail` en `combat.json`): el rápido quema, el bruto envenena y el rey marea.
  - *Quién los causa a los enemigos*: la llama, las bolas de fuego, el rastro de chispas y el brasero queman; «Savia amarga» y los dardos de nivel 2 y 3 envenenan; «Aturdir» y la aguja de ámbar de nivel 2 y 3 marean.
  - *Qué los cura*: la fruta y la luz de la baliza.
- **Camino** (`field.rs`). `ArenaMap` lee el terreno alrededor del jugador y `FlowField` lo inunda desde las presas (jugador, torres, baliza): todos los enemigos bajan por el mismo campo, así que cien cuestan lo mismo que uno. No cruzan agua ni saltan más de un nivel.
- **El jugador** (`hero.rs`). Ataca solo (`blows.rs`): piedras al más cercano y, según las mejoras, bolas de fuego que giran y queman. `winds_up` avisa de hacia dónde va la próxima piedra para que el brazo se cargue. Mientras recolecta (`HeroAt::busy`) no lanza; la llama y las bolas de fuego siguen solas. Elegir una mejora suelta una onda (`NOVA_RADIUS`) que empuja a los de cerca. Cada nivel ofrece tres mejoras al azar (sembrado) de quince, con cinco rangos. Se cura solo tras un rato sin golpes o junto a una baliza. «Ojo certero» hace que a veces un golpe suyo pegue mucho más (`LandedHard`) y «Espinas» devuelve el golpe a quien le pega.
- **Lo que hace solo** (`powers.rs`). «Tormenta» deja caer un rayo sobre uno de los cercanos, que salpica a los de al lado (`STORM_RADIUS`); «Rastro de chispas» quema a quien va detrás: cada pocos pasos queda un tramo (`Ember`) que dura lo que sus chispas en el aire, menos de segundo y medio, y no se dibuja; quien lo cruza arde.
- **La llama del jugador** (`wisp.rs`). Pelea desde el principio: se carga (`POISE_TICKS`), salta sobre un enemigo, estalla, lo prende y vuelve, o encadena más saltos según el rango de «Llama viva». Cada estado es un `WispAct`; el cliente solo la dibuja donde dice `shown`.
- **Lo que vuela** (`shots.rs`). Piedras, dardos y rocas van en arco y despacio, para que se vean venir (`ShotKind::speed`, `lob`). Siguen a su blanco; si cae antes, la piedra pega a quien ocupe su sitio (`GRAZE_RADIUS`). Nadie dispara a un enemigo que ya tiene encima un tiro que lo tumba (`unspoken`).
- **Defensas** (`structures.rs`; lo que hace cada una, en `defences.rs`). Con tres niveles: torre de dardos (rápida, un blanco), barricada (la muralla: atrae a los enemigos y los pincha cuando la golpean), catapulta (lenta, en área), brasero (un cono de fuego de cerca que los deja ardiendo), tótem de resina (frena) y aguja de ámbar (un rayo que salta de uno a otro, cada vez con menos daño). La baliza cura, dobla el botín y es donde se despierta. Se reparan solas entre hordas. Al construir se montan pieza a pieza (`BUILD_TICKS`, `RAISE_TICKS` al subir de nivel) y no trabajan hasta acabar; al disparar retroceden (`RECOIL_TICKS`). Las que disparan (dardos, catapulta, brasero y aguja) miran siempre (`aim`) al enemigo que toca, también mientras recargan y desde `LOOKOUT` casillas más allá de su alcance.
- **Cercas, muros y puertas** (`fences.rs`). Cierran un perímetro (`StructureKind::bars`): cierran su casilla en el mapa por el que andan los enemigos, así que estos las rodean si hay hueco y solo las rompen cuando su camino pasa por ellas (`breaks_through`, `BAR_LURE`). Una cerca se une sola a sus vecinas: `stand_on` mira los cuatro lados y `stood_blueprint` da la entidad que toca (`fence_1_5` une dos lados). `JOINS` va en el orden en que gira el modelo (su +x es -y aquí). La puerta sigue la línea de la cerca, es de piedra si toca un muro y tiene su versión abierta; quién la abre es cosa del cliente, y para los enemigos siempre está cerrada.
- **La nave** (`StructureKind::Ship`). La nave estrellada del jugador, reparada donde cayó; no sale en la lista de construir (`goes_anywhere`). Es un refugio como la baliza (`shelters`): cura, quita estados, dobla las monedas de la horda y es donde se despierta tras caer. Desde el nivel 2 dispara dardos y en el 3 envenena. Ocupa 2×2 (`side`): `Structure::at` es su centro, `cells` sus casillas y `near` el punto suyo más cercano a quien viene por ella.
- **Minas**. Se pisan: ni cierran el paso ni atraen a nadie (`StructureKind::tempts`). Cargadas, estallan bajo el primer enemigo que las pisa, golpean a todos los de alrededor (`splash`) y se vuelven a cargar solas (`cooldown`). La de nivel 2 deja ardiendo y la de nivel 3 además marea.
- **Ayudantes** (`helpers.rs`). Viven en la cabaña (`StructureKind::Camp`), uno más por nivel: el **hondero** lanza piedras a los enemigos, la **curandera** cierra heridas y quita estados al jugador (`mend`), y el **albañil** va hasta la defensa agrietada más cercana y la repara, también durante la horda. Su cuerpo es un `PlayerState` que mueve `step_player`: anda, trepa, salta, nada y choca igual que el jugador, con los demás y con él (`HelperGround`). No van pegados a él: se quedan donde están hasta que se aleja más de `FAR` columnas, tardan en darse cuenta (`REACTS`, más cada uno que el anterior), van a `PACE` de su paso por el camino que hay (`FlowField`), rodean a quien tienen delante (`skirt`) o esperan detrás (`waits`), saltan si se atascan y se paran a `STOPS`; muy perdidos, reaparecen a unas columnas de él (`LOST`). Los enemigos no los ven ni les hacen daño, no pasan de `HELPERS_MAX` y no se guardan: salen de las cabañas en pie.
- **Destruir lo propio**. El jugador puede quitar cualquier defensa con el botón que lleva encima: recupera tres cuartos de todo lo gastado en sus niveles (`refund`), en el suelo.
- **Botín** (`loot` de cada enemigo en `combat.json`). Al caer puede soltar materiales que no salen de ninguna entidad (cuerno, brasa, corazón de musgo, gema real) con los que se construyen los niveles altos; el evento `Loot` dice qué y dónde, y el cliente lo deja en el suelo.
- **Potenciadores** (`boons.rs`). Con la probabilidad `boon`, también deja algo que actúa al tocarlo: la fruta cura heridas y estados, el imán llama a todas las chispas y la bomba golpea a todos los que hay a la vista. Se quedan `BOON_TICKS` y se desvanecen.
- **Caer** no quita nada: la horda se retira, se repite tras una pausa y el jugador despierta en su baliza más cercana (o donde cayó).

**Dificultad.** Ajustada con partidas simuladas de 14 hordas: quieto y sin torres se cae entre la 3 y la 5; con un campamento de nivel 1 se aguanta hasta la 7–9; con uno de nivel 3, las 14.

**Guardado.** Su parte versionada en `systems.combat` (`COMBAT_PART`): la horda que toca, el nivel, la experiencia, los rangos y cada estructura con su vida. Los niveles sin gastar se deducen al cargar. Los enemigos no se guardan: al volver, la horda empieza de nuevo.

## Catálogo de API pública

### `ailments.rs`

- [`Ailment`](ailments.rs), [`AILMENTS`](ailments.rs) — Los tres estados.
- [`Ailments`](ailments.rs) — Los que lleva alguien: `catch`, `has`, `shown`, `strength`, `step` (lo que muerden en un tick), `sway`, `cure` y `clear`.

### `arena.rs`

- [`Combat`](arena.rs) — La batalla entera. `step` avanza un tick alrededor de `HeroAt`; `take_events` entrega lo ocurrido; `offer`/`choose` son la elección de mejora; `build`, `raise`, `structure_at` y `retain_structures` son las defensas; `orbit` dice dónde está cada coco.
- [`CombatEvent`](arena.rs) — Lo que pasó en un tick, con dónde y hacia dónde, para el sonido, los efectos y las monedas.
- [`Blow`](arena.rs) — Con qué se dio un golpe (piedra, dardo, roca, bola de fuego, llama, resina, onda, aliento de fuego, rayo, espinas, bomba, mina); `is_the_players` dice si cuenta su ojo certero.
- [`ARENA_RADIUS`](arena.rs), [`RISE_RING`](arena.rs), [`TRAIL_LOST`](arena.rs) — Las distancias de la batalla.

### `blows.rs` (`impl Combat`)

- [`orbit`](blows.rs), [`winds_up`](blows.rs) — Dónde está cada bola de fuego y hacia dónde se carga el brazo.
- [`HERO_HAND`](blows.rs), [`TOWER_TOP`](blows.rs), [`ORBIT_RADIUS`](blows.rs), [`NOVA_RADIUS`](blows.rs) — De dónde sale cada golpe y hasta dónde llega.

### `boons.rs`, `powers.rs`, `defences.rs` (`impl Combat`)

- [`Boon`](boons.rs), [`BoonKind`](boons.rs), [`BOONS`](boons.rs), [`leave_boon`](boons.rs), [`boons`](boons.rs), [`BOMB_RADIUS`](boons.rs) — Los potenciadores del suelo y con qué frecuencia sale cada uno.
- [`Ember`](powers.rs), [`embers`](powers.rs), [`EMBERS_MAX`](powers.rs), [`STORM_RADIUS`](powers.rs) — El rastro de chispas y la tormenta.
- [`SPIRE_TOP`](defences.rs), [`BOLT_LEAP`](defences.rs) — De dónde sale el rayo de la aguja y cuánto salta.

### `wisp.rs`

- [`WispFighter`](wisp.rs), [`WispAct`](wisp.rs), [`WispSkill`](wisp.rs), [`WispCue`](wisp.rs) — La llama que pelea: qué hace, con qué fuerza y lo que avisa. `recall` la manda a casa.

### `catalog.rs`

- [`parse_combat`](catalog.rs) — Lee y valida `data/combat.json` contra los items y los blueprints.
- [`CombatCatalog`](catalog.rs) — `raider`, `structure`, `level`, `of_blueprint`, `refund` (lo que devuelve destruirla; [`refund_of`](catalog.rs) para cualquier coste) y `teach_dismantling` (se lo enseña al catálogo de items).
- [`RaiderKind`](catalog.rs), [`StructureKind`](catalog.rs), [`Cost`](catalog.rs), [`affords`](catalog.rs), [`times_affordable`](catalog.rs), [`pay`](catalog.rs), [`price_of`](catalog.rs) — Qué hay, qué cuesta (tres cuartos con el mazo de albañil en mano) y cómo se paga.
- [`HelperKind`](catalog.rs), [`HELPER_KINDS`](catalog.rs) — Los oficios de los ayudantes, en el orden en que llegan.
- [`Affliction`](catalog.rs) — El estado que puede dejar el golpe de un enemigo: cuál, con qué probabilidad, cuánto muerde y cuánto dura.
- [`Loot`](catalog.rs) — Lo que puede soltar un enemigo: item, cantidad y probabilidad.

### `fences.rs`

- [`Stand`](fences.rs), [`Combat::stand_on`](fences.rs) — Qué lados une una cerca, si toca un muro y si está abierta.
- [`stood_blueprint`](fences.rs), [`stood_blueprints`](fences.rs), [`stands_as`](fences.rs) — La entidad con que se planta, todas las posibles y si una es de ese tipo.
- [`JOINS`](fences.rs) — Los cuatro lados, un bit cada uno.

### `field.rs`

- [`ArenaGround`](field.rs) — Lo que el combate pregunta al mundo: el nivel de una casilla, qué casillas están ocupadas y, para quien anda como el jugador, la columna (`column_under`) y los cuerpos (`bodies_on`) de una casilla.
- [`ArenaMap`](field.rs), [`FlowField`](field.rs) — El terreno leído (`slide` da el paso de quien anda por él) y el campo de flujo hacia las presas.

### `helpers.rs`

- [`Helper`](helpers.rs), [`HelperAct`](helpers.rs) — Un ayudante: quién es, de qué cabaña, su cuerpo (`body`, con `at` y `level`) y qué hace. `helpers` los lista.
- [`HELPERS_MAX`](helpers.rs), [`WORK_TICKS`](helpers.rs), [`WORK_LANDS`](helpers.rs) — Cuántos caben y lo que dura cada trabajo.

### `hero.rs`

- [`Hero`](hero.rs) — Vida, nivel, experiencia y rangos. `restored`, `learn`, `offer`, `pick`, `wound`, `mend` y los multiplicadores (`might`, `haste`, `reach`, `magnet`, `masonry`, `eye`, `thorns`, `toxin`, `stun`). `ails` son sus estados y `stride` lo que hacen con sus pasos.
- [`Upgrade`](hero.rs), [`xp_for`](hero.rs) — Las quince mejoras y lo que cuesta cada nivel.

### `raider.rs`

- [`Raider`](raider.rs), [`RaiderAct`](raider.rs) — Un enemigo y lo que hace: sale, persigue, golpea o cae.

### `waves.rs`

- [`Raids`](waves.rs), [`RaidPhase`](waves.rs), [`RaidCue`](waves.rs) — El reloj de las hordas; `before` lo pone antes de una, `hurry` la adelanta y `summon` la anuncia ya y la lanza tras el aviso.
- [`lineup`](waves.rs) — Quién viene en cada horda.

### `shots.rs`, `sparks.rs`, `structures.rs`, `part.rs`

- [`Shot`](shots.rs), [`Launch`](shots.rs) — Lo que vuela, que sigue a su blanco.
- [`Sparks`](sparks.rs) — Las chispas de experiencia, con imán; llenas, las nuevas se funden con la más cercana.
- [`Structure`](structures.rs) — Una defensa en pie: nivel, vida, recarga, montaje (`works`) retroceso (`kick`) y hacia dónde mira (`face`).
- [`with_combat`](part.rs), [`saved_combat`](part.rs) — La parte del guardado.
