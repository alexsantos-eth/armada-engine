# Combate (cliente)

Las hordas y las defensas en pantalla. Las reglas viven en [`iso::combat`](../../crates/iso/src/combat/mod.md); esta carpeta las avanza en el paso fijo, dibuja lo que hay, hace sonar lo que pasa, paga las monedas y abre los dos menús (mejora al subir de nivel y lista de construir, en la mochila).

**En pantalla.** El HUD queda libre: solo una barra fina de experiencia pegada al borde de arriba (en una horda o unos segundos tras recoger chispas) y barras de vida finas sobre quien está herido (jugador, bruto, rey y defensas). Los avisos usan los toasts.

- **Enemigos.** Dos hojas por enemigo (`lib/assets/raider-*/{walk,strike}`), hechas con el cuerpo del jugador (`artifacts/vox/enemies/enemy_model.py`), 16 direcciones. Salen estirándose del suelo, se aplastan un poco con cada golpe y se achatan al caer; atascados en resina se tiñen de ámbar; de noche llevan una luz tenue a los pies para que su arcilla oscura se lea. Pasan por `Game::push_figure`, lo mismo que los animales: sombra, reflejo y sombreado.
- **Lo que vuela.** Piedras y dardos son grumos de arcilla (`lumps.rs`); la roca de la catapulta y los cocos son piezas del mundo (`entity-parts.json`). Las chispas de experiencia son cuentas con destello, con otro tono según lo que valen. La llama estalla en un aro de brasas (`blast.rs`).
- **Menú de mejora** (`menu.rs`). Al subir de nivel el juego se detiene y ofrece tres tarjetas; se elige con un toque, con `1`–`3` o con flechas e `Intro`. No acepta toques los primeros `GUARD_MS` para no elegir sin querer.
- **Construir** (`build.rs`). Tercera pestaña de la mochila (o `B`): una fila por defensa con su coste. Tocarla la coloca en la primera casilla libre por delante; junto a una del mismo tipo la fila la sube de nivel.
- **Parado** cuando hay un menú abierto, en el editor, en la toma de apertura y en las escenas que no piden hordas (`Front::live`; ver el paso `raid` en [TESTBED](../../docs/TESTBED.md)).

## Catálogo de API

### `front.rs`

- [`Front`](front.rs) — El único campo `Game::combat`: catálogo, batalla, animaciones, menú, barras y astillas pendientes.
- [`Chip`](front.rs) — Una ráfaga de astillas pendiente, que `collect_dust` entrega al polvo.

### `session.rs` (`impl Game`)

- [`step_combat`](session.rs) — Avanza la batalla los ticks del paso fijo y responde a cada `CombatEvent`.
- [`update_level_menu`](session.rs) — El menú de mejora en un frame.
- [`build_rows`](session.rs), [`take_build_row`](session.rs), [`put_structure`](session.rs) — La lista de construir, construir o subir de nivel pagando, y colocar sin pagar (escenas).
- [`draw_combat`](session.rs), [`draw_combat_bars`](session.rs) — Pinta los menús y las barras.
- [`swing_of`](session.rs) — El vaivén de una defensa golpeada.

### `scene.rs` (`impl Game`)

- [`collect_combat`](scene.rs) — Encola enemigos, proyectiles, chispas y barras.
- [`structure_swing`](scene.rs) — Lo que `collect_world` desplaza una defensa golpeada.

### `raider_view.rs`

- [`RaiderViews`](raider_view.rs), [`RaiderPose`](raider_view.rs) — Hoja, dirección, pose y aplastamiento de cada enemigo.
- [`strike_pose`](raider_view.rs), [`body_scale`](raider_view.rs) — La columna del golpe y la deformación por estado.

### `lumps.rs`, `blast.rs`, `bars.rs`

- [`lump`](lumps.rs), [`shot_lumps`](lumps.rs), [`collect_spark`](lumps.rs), [`spark_step`](lumps.rs) — Los grumos de los proyectiles y las chispas.
- [`Blasts`](blast.rs) — Los estallidos de la llama.
- [`Bar`](bars.rs), [`xp_rect`](bars.rs) — Dónde van las barras.

### `menu.rs`, `build.rs`

- [`LevelMenu`](menu.rs), [`MenuKey`](menu.rs), [`MenuLayout`](menu.rs), [`Card`](menu.rs), [`card_of`](menu.rs), [`icon_of`](menu.rs) — Estado, disposición y tarjetas del menú de mejora.
- [`BuildRow`](build.rs), [`Price`](build.rs), [`build_row`](build.rs), [`cells_ahead`](build.rs) — Las filas de construir y las casillas donde se intenta.
