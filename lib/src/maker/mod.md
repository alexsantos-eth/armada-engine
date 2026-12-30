# Maker (cliente)

Este dominio de cliente es la **superficie del editor de mundo**: los menús que se pintan sobre la escena, la casilla resaltada bajo el puntero y la sesión que convierte puntero, teclas y pulsaciones en una regla de `iso::maker`. Ninguna decisión de edición vive aquí; todas están en el dominio `maker` del crate `iso`, probadas sin ventana.

Solo existe en la ruta `/maker` (web) o con el argumento `--maker` (nativo): `gui::Route` lo decide una vez por proceso y `game::state` crea la sesión únicamente en ese caso (o cuando una escena trae la cabecera `maker`, para mirar los menús sin nadie delante). El resto del frame es el de siempre — el jugador camina, el reloj avanza y las sombras se hornean —, con una diferencia: en el editor **no hay streaming ni guardado**, así que el único chunk cargado es el que se edita (`MAKER_CHUNK`).

**Toda la interfaz arranca oculta.** Al abrir `/maker` solo se ve el engranaje, arriba a la derecha; no hay HUD, ni panel de datos, ni herramienta en la mano. Pulsar el engranaje (o `Esc`) abre el panel:

- **Herramientas**: las siete herramientas y deshacer, y debajo las elecciones de la que está en mano (superficie, zona de tinte, variante de hierba). Con **Poner**, la fila de la entidad y `Elegir` abren el **selector**.
- **Selector de entidades**: campo de búsqueda, categorías, una cuadrícula paginada de fichas con la **vista previa del sprite**, y la entidad en mano con su tamaño. Se busca por nombre o por categoría (`casas`, `tree 2`). En táctil, pulsar el campo saca un **teclado en pantalla** (en escritorio escribe el teclado de verdad); elegir una entidad cierra el panel para dejar ver el mundo.
- **Mundo**: un campo de **semilla** (número o cualquier palabra, que se convierte en número de forma estable), `Aleatoria`, `Jugar` (cierra el editor y arranca el juego normal en un mundo con esa semilla; vacía, usa una al azar; se guarda como cualquier partida) y `Editar`, que abre **el mundo de la semilla en el editor**: el mundo se transmite como en el juego (`MakerSession::over_world`, cualquier chunk cargado se puede editar, deshacer vuelve al chunk de cada trazo), pero no se carga ni se escribe ninguna partida y el vestido por casilla (tintes, variantes) no sobrevive a la descarga de un chunk.
- **Ajustes**: agrupa lo que ya existía suelto — luz del día (Auto/Alba/Día/Tarde/Noche), terreno visible (`T`), jetpack (`J`) y datos en texto (`H`) — y, en táctil, «Pintar con el dedo» (con él activo el dedo pinta; sin él, camina con el stick).

**Regla de todo el juego: un menú abierto es modal.** Mientras el panel del editor (o la tienda, o el inventario) está abierto, nada fuera de él recibe entrada: ni caminar, saltar o recolectar (el botón de acción incluido), ni la mochila, ni la cámara, ni trazos en el mundo. `Game::menu_open()` es el único sitio que lo decide; los trazos se retoman al cerrar el panel (la pulsación que lo cierra no pinta).

En cuanto se toma una herramienta, el editor muestra una **barra rápida** junto al engranaje con la herramienta (o la entidad, con su vista previa) y `Deshacer`: lo mínimo para trabajar con el panel cerrado.

**Poner funciona como construir en supervivencia** (`placing.rs` sobre [`combat::placing`](../combat/mod.md)). Elegir una entidad cierra el panel y la deja como fantasma en la casilla del jugador, que la lleva al andar; el contorno sale claro si cabe y rojo si no. Salen los mismos botones abajo a la derecha: poner (`E` o Intro), girar (`R`, solo si tiene hermano en el otro eje) y dejarlo (Escape, que suelta la herramienta). Al confirmar, el jugador se aparta y la entidad se monta con sus piezas; si no tiene por dónde salir (sobre el agua, en el aire) se pone en el acto. Manteniendo el botón se van dejando en línea al andar. Es gratis, sin cuenta ni taller cerca, y cada una es un paso de `Deshacer`. El puntero no pone entidades: con esta herramienta en la mano no resalta casillas, y en táctil el dedo camina aunque «Pintar con el dedo» esté activo. Las demás herramientas siguen con el puntero.

**Responsive** (`menu::panel_rect`): una ventana ancha y apaisada acopla el panel a la derecha (340–460 px, alto completo); una vertical, o un móvil, lo levanta como hoja desde abajo y se encoge a su contenido para dejar ver el mundo. Con menos de 560 px de alto el selector se compacta (la categoría pasa a una ficha junto al campo y se quita el detalle). Los objetivos táctiles son de 48 px (40 con poca altura). Se pagina en vez de desplazar, para manejarlo con un pulgar. Los tests recorren cinco tamaños de ventana (móvil vertical y horizontal, tableta, portátil) comprobando que todo cabe, no se solapa y es pulsable.

El reparto es deliberado:

- `menu.rs` es **puro**: el estado (`Menu`), la disposición (`lay_out` devuelve `Widget`s con su rectángulo, aspecto y acción) y el acierto de las pulsaciones (`widget_at`, `covers`, `blocked`). De modo que el frame puede consultar qué se pulsó antes de pintar y pintar después con los mismos widgets. El dibujo está en `ui::menu_draw` y usa solo piezas del kit de UI (`lib/web/ui`).
- `placing.rs` mantiene el fantasma de `Game::combat` igual a la entidad en la mano (`follow_editor`), atiende sus botones y da la copia del chunk para deshacer. Una elección de la lista de construir (al editar un mundo con semilla) no la toca.
- `session.rs` guarda el pincel, el historial, el menú y la casilla bajo el puntero. Un clic o toque sobre un widget nunca llega al mundo; un arrastre aplica un trazo por casilla, y solo con una herramienta tomada. Devuelve un `MakerOutcome`: el chunk cuyo horneado de luz hay que repetir y los ajustes que el menú cambió (el juego es el dueño de la luz, el jetpack, el terreno y el panel de datos).
- Mientras el campo de búsqueda escribe, ninguna otra tecla actúa (ni mueve al jugador).

Las elecciones que ofrece el panel (zonas de tinte, variantes de hierba) se leen de `TerrainLook` en el centro del chunk editado, así que son las paletas con las que ese chunk se pinta de verdad.

La comprobación visual es `scenes/pr-maker-*.json` (la cabecera `maker` de la escena, ver `docs/TESTBED.md`) o a mano: `scripts/run-native.sh run --locked -- --maker`.

Las teclas se leen por acciones de [`controls`](../controls/mod.md) (`controls::pressed`, `controls::down`), nunca por `KeyCode`; las que nombra este documento son las de por defecto.

## Catálogo de API pública

### `mod.rs`

- Reexporta `MakerSession`, `MakerFrame`, `Change` y `Settings`.

### `menu.rs`

- [`Menu`](menu.rs) — Lo que recuerda el menú: abierto, pestaña, vista, búsqueda, si escribe, categoría y página.
- [`Tab`](menu.rs), [`View`](menu.rs) — Las dos pestañas (Herramientas, Ajustes) y lo que muestra el panel bajo ellas (la pestaña o el selector).
- [`Action`](menu.rs) — Lo que pide una pulsación: abrir, cerrar, herramienta, elección, categoría, página, girar, deshacer, teclas y ajustes.
- [`Widget`](menu.rs), [`Look`](menu.rs) — Una pieza del menú (rectángulo, aspecto, texto, acción, si está activa, sprite de vista previa) y cómo se pinta.
- [`Settings`](menu.rs), [`Counts`](menu.rs), [`Content`](menu.rs) — Los ajustes que muestra, cuántas elecciones ofrece el mundo y todo lo que lee la disposición además del menú.
- [`lay_out`](menu.rs) — Dispone el menú para una ventana: solo el engranaje (y la barra rápida) cerrado; el panel con su pestaña o el selector abierto.
- [`panel_rect`](menu.rs), [`gear_rect`](menu.rs) — Dónde va el panel (acoplado a la derecha o como hoja) y el engranaje (esquina superior derecha).
- [`widget_at`](menu.rs), [`covers`](menu.rs), [`blocked`](menu.rs) — El widget bajo un punto, si el puntero está sobre algo del menú y los rectángulos que un toque no puede convertir en caminar.
- [`tool_label`](menu.rs), [`surface_label`](menu.rs) — Los nombres (en el idioma activo) de las herramientas y las superficies.

### `session.rs`

- [`MakerSession`](session.rs) — El chunk editado, el pincel, el historial, el menú y la casilla bajo el puntero.
  - `update(frame, frame_ms) -> MakerOutcome`: dispone el menú, lee teclado y puntero y aplica como máximo un trazo.
  - `draw(manager, projection, skin, atlas)`: pinta la casilla resaltada, el menú y el aviso.
  - `typing()`, `touch_blocks(touch)`, `opened_by(escena, catálogo)`: si el campo tiene el teclado, qué rectángulos reserva el menú a los dedos y el arranque desde una escena.
  - `held_blueprint`, `turn`, `put_down`, `remember`, `refuse_place`: la entidad en la mano, girarla, soltarla, guardar un paso para deshacer y avisar de que no cabe.
- [`MakerFrame`](session.rs) — Los préstamos de un frame: `ChunkManager`, `TerrainLook`, proyección, ajustes del juego y si hay controles táctiles.
- [`MakerOutcome`](session.rs), [`Change`](session.rs) — Lo que el frame pide al juego: volver a hornear un chunk y los ajustes que se cambiaron.

### `placing.rs` (`impl Game`)

- [`update_editor_placing`](placing.rs) — Un fotograma de poner entidades en el editor: el fantasma y sus botones.
- [`turn_plan`](placing.rs), [`plan_turns`](placing.rs) — Pasar al siguiente aspecto de lo que se coloca y si lo tiene.
- [`editor_step`](placing.rs) — El chunk antes de poner la entidad del editor.

## Detalles de implementación

### `session.rs`

- `tool_for_key` (teclas 1–7), `cycled`, `cycled_top`, `HISTORY_STEPS` (40) y `NOTE_MS`.
