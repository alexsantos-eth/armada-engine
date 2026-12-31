# Combate (cliente)

Las hordas y las defensas en pantalla. Las reglas viven en [`iso::combat`](../../crates/iso/src/combat/mod.md); esta carpeta las avanza en el paso fijo, dibuja lo que hay, hace sonar lo que pasa, paga las monedas y abre los menús (mejora al subir de nivel, lista de construir en la mochila y niveles de lo construido).

**En pantalla.** El HUD queda libre: solo una barra fina de experiencia pegada al borde de arriba (en una horda o unos segundos tras recoger chispas) y barras de vida finas sobre quien está herido (jugador, bruto, rey y defensas). Los avisos usan los toasts.

- **Enemigos.** Tres hojas por enemigo (`lib/assets/raider-*/{walk,strike,fall}`), hechas con el cuerpo del jugador (`artifacts/vox/enemies/enemy_model.py`), 16 direcciones. Salen estirándose del suelo, se encogen con cada golpe, caen de espaldas por el aire y estallan en grumos de su color; quien lleva un estado muestra una sola bolita junto a la vida (`ail_burn`, `ail_venom`, `ail_daze`), sin llamas encima, y se tiñe un poco si arde o está envenenado; atascados en resina se tiñen de ámbar; de noche llevan una luz tenue a los pies para que su arcilla oscura se lea. Pasan por `Game::push_figure`, lo mismo que los animales: sombra, reflejo y sombreado.
- **Lo que siente el jugador** (`feeling.rs`). Sus estados llegan a la cámara por el shader de presentación ([`ailment_lens.rs`](../rendering/ailment_lens.rs)): entran y salen poco a poco, sin sacudida. Lleva la misma bolita junto a su vida.
- **Lo que vuela.** Piedras al rojo con estela y dardos son grumos de arcilla pequeños (`lumps.rs`); la roca de la catapulta es una pieza del mundo (`entity-parts.json`); las bolas de fuego que giran son una bolita con su cola de llamas (`collect_fireball`). Las chispas de experiencia son cuentas con destello que saltan y dejan un eco al volar, con otro tono según lo que valen.
- **Efectos** (`fx.rs`). Tres cosas y nada más: motas (grumos que arden o nubes de polvo), destellos (una luz que se apaga, con un brillo corto en cruz) y aros. Las explosiones dejan humo oscuro (`plume`) que sale al apagarse el fuego, sube y se abre. Cada suceso es una receta: `muzzle`, `trail`, `hit`, `scorch`, `explode`, `burst`, `dust`, `nova`, `pulse`, `glint`, `bolt` (un rayo quebrado entre dos puntos), `lightning`, `breath` (el cono del brasero), `hard` (un golpe del ojo certero) y `boon`. Los destellos fuertes alumbran el suelo (`lamps`, hasta `LAMPS_MAX`) y tiñen las caras que los miran, los de la tormenta de azul (`Flash::cold`); en el suelo, junto a otras lámparas, gana la mayor: nunca se suman. El aliento de la torre de fuego alumbra dos veces: en la boca y donde va la llama (`BREATH_LIGHT`). Sin destello blanco de pantalla ni sacudida de cámara. **Orden de dibujo** (`key_of`): lo que vuela a ras de un suelo llano nunca queda bajo los bloques de delante a su misma altura; cada mota y cada tramo del aro lleva su propia clave, adelantada lo que mide, y solo la tapa lo que de verdad es más alto.
- **El cuerpo del jugador** (`toss.rs`). Una hoja para lanzar (`throw`, quieto; `throw_walk`, de cintura para arriba mientras anda) y otra para el hechizo (`cast`): la palma adelante al mandar la llama, al levantar una defensa y con la onda de una mejora. El brazo se carga antes de cada piedra; mientras recolecta no lanza. Andando, el torso gira como mucho `TWIST` direcciones respecto a las piernas.
- **La llama** viaja de verdad: `wisp_hunt` dice a `effects::Wisp` dónde está peleando y se crece al golpear.
- **Defensas** (`stance.rs`). Se montan con sus propias piezas (`harvest::Assembly`), rebotan al acabar, retroceden y se inclinan al disparar, tiemblan al recibir y al caer estallan en sus piezas con una explosión.
- **Torres que apuntan** (`turret.rs`). La torre de dardos, la catapulta, el brasero y la aguja de ámbar se dibujan en dos sprites: el cuerpo quieto y su máquina, que gira hacia el enemigo al que va a disparar (`Structure::aim`) por el camino corto y en 16 direcciones, tensada o recién soltada. El retroceso lo lleva la máquina; el cuerpo solo un poco (`BODY_KICK`). El sprite entero (`lib/assets/defence/`) queda para el icono, las piezas y la sombra. El arte sale de `artifacts/vox/clay/vox_turrets.py`.
- **Minas** (`stance.rs`). Gastada, la mina se dibuja aplastada contra el suelo y rebota cuando vuelve a estar cargada; al estallar usa la explosión de la catapulta.
- **Ayudantes** (`helper_view.rs`). Se animan con el mismo `PlayerAnimation` y `BodyMotion` del jugador, con sus propias hojas (`lib/assets/helper-*/{walk,idle,jump,climb,swim,strike}`, de `artifacts/vox/enemies/helper_model.py`): andan, reposan, saltan, trepan, nadan y hacen su oficio. Las hojas que no son andar ni oficio traen 8 direcciones (`row_of`). Son más pequeños que el jugador (`HELPER_SIZE`), aparecen y se van con una nube de polvo, y también pasan por `push_figure`. La piedra del hondero no mueve el brazo del jugador.
- **Botín y potenciadores.** Lo que suelta un enemigo sale volando de él y queda como un drop más (`leave_loot`); la fruta, el imán y la bomba flotan sobre su luz y parpadean antes de irse (`collect_boons`). El «Rastro de chispas» es una estela: mientras el jugador anda durante la horda, `shed_sparks` deja chispas por todo el tramo recorrido desde el fotograma anterior y a lo ancho y alto de su cuerpo (`Fx::wake`); casi no se mueven, centellean, se enfrían de dorado a rojo y se apagan en uno o dos segundos. Van por columna recorrida, más con cada rango; `rest_wake` la corta al pararse.
- **Lo que ya está construido** (`owned.rs`, `levels.rs`). Al pararse `SETTLES_MS` junto a algo que levantó el jugador, o a la nave, salen dos botones encima (si hay a mano una defensa con niveles y un muro, gana la defensa aunque el muro esté más cerca, para que sus mejoras no queden tapadas) (`collect_owned`, siempre dentro de la pantalla y sin tapar las esquinas): **ver mejoras** (`raise`, tecla `R`), solo si tiene más de un nivel y con una bolita cuando ya alcanza para el siguiente, y **destruir** (`raze`, tecla `X`). Ver mejoras abre un diálogo con una columna por nivel: su dibujo, qué da y sus materiales; el botón de abajo sube al siguiente. Destruir lo deshace en sus piezas igual que un recolectado (los mismos escombros y sonido, sin fuego, humo ni chispas), que llevan los materiales (`game::frame::fell`, tres cuartos de lo gastado); lo que ninguna pieza representa salta al suelo (`leave_loot`). Lo que ya estaba en el mundo no lleva botones: se tala, se pica o se recoge como siempre, y nada construido se recolecta manteniendo el botón de acción.
- **Menú de mejora** (`menu.rs`). Al subir de nivel el juego se detiene y ofrece tres tarjetas; se elige con un toque, con `1`–`3` o con flechas e `Intro`. No acepta toques los primeros `GUARD_MS` para no elegir sin querer.
- **Construir** (`build.rs`). Tercera pestaña de la mochila (o `B`). Primero salen los estantes: las defensas y los grupos de [`iso::building`](../../crates/iso/src/building/mod.md); al abrir uno (`Shelf`), sus filas en páginas de `BUILD_ROWS`, con «Volver» y flechas al pie. Una fila enseña su coste y cuántos estilos tiene; la descripción solo sale si cabe junto a los materiales (si no, se oculta); si falta un edificio cerca, lo dice y no se puede elegir. Tocarla cierra la mochila y empieza a colocarla. Una fila siempre construye otra, haya lo que haya al lado; mejorar se hace desde los botones de cada construcción. Sus piezas vuelan y se arman (`assemble_structure`). Con el mazo de albañil en el cinturón los precios bajan a tres cuartos.
- **La nave** (`ship.rs`). Lleva los mismos dos botones, estrellada o reparada. **Destruirla** pide un segundo toque (`SURE_MS`), porque no hay otra: deja alerones y propulsores para vender, más tres cuartos de lo gastado en ella (`scrap_of`). **Mejorarla** desde los restos cambia `crashed_ship` por `ship_1` en el mismo sitio y la registra como defensa (`raise_wreck`); si una horda la tumba vuelve a quedar la nave estrellada (`leave_wreck`), que se puede reparar otra vez.
- **Lo que se construye** (`plan.rs`). `Plan` es una defensa, una entrada de la lista con su estilo o una entidad suelta del editor (`Free`). De él salen el coste, la entidad, dónde se ancla según su tamaño, si cabe y si está cerca lo que pide; `put_plan` lo levanta, con sus piezas volando, o cambia el suelo.
- **Cercas y puertas** (`fencing.rs`). En cada paso `dress_fences` cambia la entidad de la cerca cuyos vecinos cambiaron y abre la puerta cuando el jugador está a menos de `OPENS` columnas; se cierra más lejos (`SHUTS`) para que no parpadee.
- **Elegir el sitio** (`placing.rs`). La construcción va como un fantasma **en la casilla del jugador**, con él en medio, y lo sigue (`follow_placing`, `collect_ghost`); no cambia de casilla hasta que él se aleja `ANCHOR_HOLDS` del borde de la suya, así que no tiembla en las orillas ni depende de hacia dónde mira. El contorno sale claro si cabe y rojo si no. Lo que ya estorba en sus casillas (`Placing::blockers`, de `iso::building::in_the_way`) se tiñe de rojo (`BLOCKER_TINT`) mientras no quepa, para ver qué hay que quitar. Al confirmar (`confirm_placing`), el jugador camina solo hasta la casilla libre más cercana (`iso::building::way_out`) y la construcción se levanta y se cobra en cuanto deja libre su sitio (`Leaving`, `raise_placing`); si mueve el stick va por donde quiera, y si en `LEAVES_MS` no pudo salir se le avisa y sigue eligiendo. Botones del kit en la esquina de abajo a la derecha: construir (`place`, también `E` o Intro), dejarlo (`cancel`, Escape) y, si hay varios estilos, cambiar de estilo (`swap`, `R`). **Tras construir se sigue en el modo** con la misma pieza mientras alcance el material: el botón lleva la cuenta de cuántas quedan (`plans_left`) y al llegar a cero se sale solo. Con las cercas, los muros y los suelos (`Plan::runs_on`), mantener el botón los va poniendo al andar, sin confirmar cada uno: el suelo bajo sus pies y lo demás en cada casilla que se deja atrás. Mientras tanto no se recolecta y el botón de acción se esconde.
- **En el editor** `/maker`, poner una entidad usa este mismo modo con `Plan::Free`: gratis, sin taller y con cualquier entidad del catálogo (ver [maker](../maker/mod.md)). Las hordas siguen apagadas; solo se dibujan el polvo (`fx`) y el gesto del jugador.
- **Avisar de lo que se puede construir** (`news.rs`). Cada `LOOKS_EVERY_MS`, `update_news` mira qué alcanza a construir (`buildable`: defensas y entradas cuyo coste lleva y cuyo taller está cerca). Lo que no se podía y ahora sí es **nuevo**: la mochila se sacude (`SHAKE_MS`, y descansa `SHAKE_REST_MS`) y lleva una bolita con cuántas cosas nuevas hay, igual que su pestaña, hasta que se abre la lista. Si deja de alcanzar se olvida, y avisa otra vez cuando vuelva a poderse. Dentro de la lista la bolita de cada fila dice cuántas se pueden hacer, y la de cada estante cuántas de sus cosas (`BuildRow::count`).
- **Parado** cuando hay un menú abierto, en el editor, en la toma de apertura y en las escenas que no piden hordas (`Front::live`; ver el paso `raid` en [TESTBED](../../docs/TESTBED.md)).

Las teclas se leen por acciones de [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), nunca por `KeyCode`; las que nombra este documento son las de por defecto.

## Catálogo de API

### `front.rs`

- [`Front`](front.rs) — El único campo `Game::combat`: catálogo, batalla, animaciones, efectos (`fx`), gesto del jugador (`toss`), menú, barras y astillas pendientes.
- [`Feeling`](feeling.rs) — Cuánto se nota cada estado del jugador en la cámara: `advance` y `lens`.
- [`Chip`](front.rs) — Una ráfaga de astillas pendiente, que `collect_dust` entrega al polvo.

### `session.rs` (`impl Game`)

- [`step_combat`](session.rs) — Avanza la batalla los ticks del paso fijo (dándole el `Sky` del reloj para que las hordas salgan al cambiar de fase) y responde a cada `CombatEvent`.
- [`update_level_menu`](session.rs) — El menú de mejora en un frame.
- [`build_rows`](session.rs), [`press_builds`](session.rs), [`put_structure`](session.rs) — La lista de construir, lo que hace un toque en ella y colocar una defensa sin pagar (escenas).
- [`draw_place_buttons`](session.rs) — El contorno y los botones de lo que se coloca.
- [`draw_combat`](session.rs), [`draw_combat_bars`](session.rs) — Pinta los menús y las barras; las barras se apartan con un menú abierto o con cualquier toast a la vista.

### `scene.rs` (`impl Game`)

- [`collect_combat`](scene.rs) — Encola enemigos, proyectiles, chispas y barras.
- [`turret_layers`](scene.rs) — El cuerpo y la máquina de una torre que apunta, ya colocados.
- [`structure_stance`](scene.rs), [`is_going_up`](scene.rs) — Cómo se planta una defensa este fotograma y si aún se está montando (entonces no se dibuja entera).
- [`fight_lamps`](scene.rs), [`wisp_hunt`](scene.rs) — Las luces del combate (destellos, piedras en el aire y bolas de fuego; los dardos no brillan, solo su disparo) y dónde pelea la llama. Van aparte de los fuegos del mundo, con su propio tope (`FIGHT_LAMPS`), para no apagar ninguno.

### `gait.rs`, `helper_view.rs`

- [`Gait`](gait.rs) — Cómo gira y anda en pantalla cualquier figura de la pelea: `step`, `facing` y `stride`.
- [`HelperViews`](helper_view.rs), [`HelperPose`](helper_view.rs), [`work_pose`](helper_view.rs), [`row_of`](helper_view.rs) — Hoja, dirección y pose de cada ayudante.

### `raider_view.rs`

- [`RaiderViews`](raider_view.rs), [`RaiderPose`](raider_view.rs) — Hoja, dirección, pose y aplastamiento de cada enemigo.
- [`RaiderSheet`](raider_view.rs) — Andar, golpear o caer.
- [`strike_pose`](raider_view.rs), [`fall_pose`](raider_view.rs), [`body_scale`](raider_view.rs) — La columna del golpe y de la caída, y la deformación por estado.

### `fx.rs`, `toss.rs`, `stance.rs`, `turret.rs`

- [`Fx`](fx.rs) — Todo lo que brilla, salta o echa polvo en una pelea; `advance`, `collect`, `lamps` y las recetas.
- [`Glow`](fx.rs), [`FIRE`](fx.rs), [`TEAL`](fx.rs), [`GOLD`](fx.rs), [`RESIN`](fx.rs), [`over`](fx.rs), [`key_of`](fx.rs), [`push_ember`](fx.rs) — Las parejas de color, un punto sobre el suelo y una brasa suelta.
- [`Toss`](toss.rs), [`Gesture`](toss.rs), [`TossPose`](toss.rs) — El gesto del jugador: `throw`, `cast`, `wind`, `advance` y `pose`.
- [`Stance`](stance.rs), [`stance_of`](stance.rs), [`posed`](stance.rs) — El desplazamiento y la deformación de una defensa y el sprite ya colocado.
- [`Turrets`](turret.rs), [`TurretArt`](turret.rs), [`aims`](turret.rs) — Hacia dónde mira cada torre que apunta, sus dos sprites y qué defensas lo hacen.

### `lumps.rs`, `bars.rs`

- [`Lump`](lumps.rs), [`lump`](lumps.rs), [`dart_lumps`](lumps.rs), [`collect_shot`](lumps.rs), [`collect_spark`](lumps.rs), [`spark_step`](lumps.rs) — Los grumos de los proyectiles y las chispas.
- [`Bar`](bars.rs), [`xp_rect`](bars.rs) — Dónde van las barras y la bolita de lo que aqueja a la figura (`bead`).

### `menu.rs`, `build.rs`

- [`LevelMenu`](menu.rs), [`MenuKey`](menu.rs), [`MenuLayout`](menu.rs), [`Card`](menu.rs), [`card_of`](menu.rs), [`icon_of`](menu.rs) — Estado, disposición y tarjetas del menú de mejora.

### `owned.rs`, `levels.rs`, `ship.rs`

- [`Owned`](owned.rs), [`OwnedHands`](owned.rs), [`OwnedLayout`](owned.rs), [`OwnedPress`](owned.rs) — Lo construido que está al alcance, lo que el jugador hace con ello, dónde van sus botones y qué pide un toque. Con la guía en marcha, las torres no enseñan destruir (`razes`).
- [`update_owned`](owned.rs), [`collect_owned`](owned.rs), [`owned_press`](owned.rs), [`press_owned`](owned.rs) — El fotograma del diálogo, dónde salen los botones, qué se tocó y lo que hace.
- [`LevelCard`](levels.rs), [`LevelState`](levels.rs), [`LevelsLayout`](levels.rs), [`level_cards`](levels.rs) — Las columnas del diálogo: qué enseña cada nivel, si ya se tiene, y sus rectángulos.
- [`scrap_of`](ship.rs), [`raise_wreck`](ship.rs), [`leave_wreck`](ship.rs) — Lo propio de la nave.

### `build.rs`, `plan.rs`, `placing.rs`, `news.rs`

- [`BuildRow`](build.rs), [`RowTake`](build.rs), [`Price`](build.rs) (con lo que lleva el jugador, `tally`: «tengo/necesito»), [`build_row`](build.rs), [`entry_row`](build.rs), [`shelf_rows`](build.rs) (deja fuera lo que la guía aún no enseña) — Las filas de construir y lo que hace cada una (`RowTake::Craft` fabrica un aparato al momento, devuelve la lista a las categorías y cierra la mochila; `icon` es su dibujo de ítem).
- [`Shelf`](build.rs), [`BuildPress`](build.rs), [`BuildFoot`](build.rs) — El estante abierto y su página, un toque en la lista y lo que enseña su pie.
- [`Plan`](plan.rs) — Lo que se va a construir; en `Game`, `plan_cost`, `plan_blueprint`, `plan_anchor`, `plan_allowed`, `plan_fits` y `put_plan`.
- [`swings_open`](fencing.rs), [`dress_fences`](fencing.rs) — Cuándo se abre una puerta y el repaso de cercas y puertas.
- [`Placing`](placing.rs), [`Leaving`](placing.rs), [`Exit`](placing.rs), [`PlaceLayout`](placing.rs), [`PlacePress`](placing.rs) — La construcción que espera sitio, cómo el jugador se aparta de ella y sus botones.
- [`BuildNews`](news.rs), [`SHAKE_MS`](news.rs) — Lo que se puede construir, lo que aún no se ha visto y cuánto lleva sacudiéndose la mochila.
