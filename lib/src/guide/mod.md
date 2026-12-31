# Guía en pantalla

Enseña los primeros pasos de [`iso::guide`](../../crates/iso/src/guide/mod.md) sin tapar el mundo: una nota pequeña al pie (`draw_guide`, en [`src/ui`](../ui/mod.md)) y una marca que señala a dónde ir.

- **Los hechos** (`guide_facts`) salen de la cartera, de si lleva reloj, pico, brújula y la piedra, los troncos y la hierba que ésta cuesta (`quarried`, `lumbered`, `grassed`) y lo que cuesta el reloj (`clock_lumbered`, `clock_grassed`), las herramientas, la mochila, las defensas, la horda que toca y si ya se vieron los botones de la nave (`OwnedHands::ship_seen`). `update_guide` los pasa a la guía en cada fotograma sin menú; al cambiar de paso suena y la nota vuelve a subir.
- **La marca.** Los pasos de la nave, la tienda y la herrería llevan a algo del mundo (`goal_of`). Si está en pantalla, su icono flota siempre encima (`guides_to`); si no, `collect_guide_mark` lo pone en el borde, en su dirección (`edge_point`). Se busca entre los chunks cargados cada `LOOK_MS`.
- **Los pasos de la brújula y del reloj guían con clics** (`gadget_click`): el guante señala, uno tras otro, la mochila, la pestaña Construir, la categoría Aparatos y la brújula (o Volver y la página si hace falta), y la nota repite el clic aunque la mochila esté abierta (`guide_clicks`). Antes de la brújula, y antes del reloj (`ClockWood`, `ClockFiber`), la guía pide los troncos (`Wood`) y la hierba (`Fiber`) que cuesta, tras la piedra. Al fabricar un aparato la lista vuelve a las categorías y la mochila se cierra. Al llegar al paso de la horda con la defensa lista se llama a `Raids::summon`.
- **La torre de dardos** se guía igual (`GuideStep::Build`: mochila, Construir, Defensas, torre). **El reloj no aparece** en la lista de construir hasta que la guía llega a él (`guide_hides`, `hide_gadget_about`), aunque ya lleve los materiales. **El último paso** (`OpenClock`) señala el botón del reloj hasta abrir el dial y otra vez hasta cerrarlo; solo entonces acaba la guía.
- **Recoger antes de vender** (`Collect`): mientras dura, ni salen los iconos de tienda ni se abren los puestos. En `Sell` solo se ve y se abre el mercado, y en `Tool` solo la herrería (`guide_allows`: `update_shop` no ve a los demás y `scene.rs` no pinta su marca). Acaba cuando lo que lleva, vendido, y sus monedas pagan un hacha (`sale_worth`); entonces `Sell` sí señala el puesto.
- **Las mejoras se explican solas:** el diálogo de subir de nivel lleva una nota (`explains_upgrades`, texto de `Lesson::Upgrades`) hasta que se elige la primera mejora.
- **No estorba.** La nota se esconde con un menú abierto, al colocar una construcción y durante una horda. Su X la quita para siempre (`close_guide`).
- **Quién la ve.** `opening`: solo quien aterriza por primera vez; una partida anterior a la guía, el editor y las escenas abren sin ella.

## Las lecciones

Las **lecciones** ([`iso::guide::Lesson`](../../crates/iso/src/guide/mod.md)) enseñan los controles sobre el juego en vivo, sin abrir ninguna pantalla. Con controles táctiles, un guante de arcilla hace el gesto en su sitio; en escritorio se ven las teclas y el ratón pulsándose, y el guante hace clic en lo que tiene botón. La nota lo dice con palabras.

- **Se aprenden haciéndolas.** `update_coach` mira cada fotograma qué hace el jugador (`does`), también lo que aún no se le ha enseñado: quien ya sabe algo no lo ve nunca. Andar, correr y mirar piden mantener el gesto un momento (`practice`).
- **Cada una a su tiempo** (`teachable`). Recolectar sale junto a algo que se recolecta, vender junto a un mercader, colocar cuando cabe lo que se construye, ver mejoras con sus botones a la vista, y mapa y reloj cuando se llevan. Mientras hay una lección, los pasos de la guía esperan.
- **La X** salta solo la lección a la vista. Las partidas viejas también las reciben. Lo aprendido vale para los dos modos: quien ya aprendió con el dedo no lo repite con teclas.

### El guante

- **Toca el botón de verdad** (`gesture_of`): los rectángulos son los del HUD, la mochila y los edificios, no copias. En escritorio solo sale para lo que se hace con clic: mapa, reloj, mochila, su pestaña de construir, colocar, mejoras y el botón de acción (que mantiene pulsado, `Keep`, al recolectar).
- **Se aparta** (`glove_show`) en cuanto el dedo del jugador toma el stick, salvo en los saltos, donde solo queda la mano que toca, al otro lado de la pantalla. La mano es izquierda o derecha y viene de abajo o de arriba según quepa.

### Las teclas (escritorio)

- **Son las del jugador.** Lo impreso sale de [`controls::label`](../controls/mod.md), también en el texto (`%{key}` en `guide.keys.*`): si cambia una tecla en la configuración, la guía enseña la nueva. Una acción sin tecla no se enseña.
- **Se pulsan solas** (`keys_show`) hasta que el jugador pulsa una de ellas; entonces siguen a las suyas. La pulsada se hunde y se pone dorada.
- **Dónde.** Sobre la nota, al pie. Mirar enseña un ratón que arrastra con el botón derecho y gira la rueda.
- **Construir** se enseña también con la mochila cerrada, porque su tecla la abre ya en esa pestaña. La nota solo sube al colocar si taparía los botones de la esquina (`lesson_lift`).

## Catálogo

- [`GuideView`](view.rs), [`opening`](view.rs) — La guía con lo que solo necesita la pantalla y con cuál se abre una partida.
- [`Goal`](view.rs), [`goal_of`](view.rs), [`edge_point`](view.rs) — A qué lleva un paso y dónde va su marca.
- [`Coach`](coach.rs) — La lección a la vista y lo que se ha practicado de cada una.
- [`update_coach`](coach.rs), [`lesson_shown`](coach.rs), [`skip_lesson`](coach.rs), [`teach`](coach.rs), [`glove`](coach.rs) — Las lecciones en un fotograma, saltar una, enseñar una sola (escenas) y lo que pinta el guante (`impl Game`).
- [`Gesture`](glove.rs), [`Stage`](glove.rs), [`glove_show`](glove.rs) — La coreografía pura de cada gesto; devuelve [`GloveShow`](glove.rs) con sus [`Hand`](glove.rs), [`TouchRing`](glove.rs) y el stick.
- [`keys`](coach.rs), [`lesson_text`](coach.rs), [`lesson_lift`](coach.rs) — Lo que se pinta del teclado y el ratón, las palabras de una lección y cuánto sube su nota (`impl Game`).
- [`keys_show`](keys.rs), [`action_of`](keys.rs), [`has_keys`](keys.rs) — La coreografía pura de las teclas; devuelve [`KeysShow`](keys.rs) con sus [`Cap`](keys.rs) y la cara del ratón ([`MouseFace`](keys.rs)).
- [`update_guide`](view.rs), [`guide_chip`](view.rs), [`guide_close`](view.rs), [`close_guide`](view.rs), [`guides_to`](view.rs), [`collect_guide_mark`](view.rs) — Lo que hace en un fotograma (`impl Game`). Al completarla, `update_guide` devuelve al menú principal con «Continuar» (`ModeChoice::paused`, ver [`game`](../game/mod.md)) y el aviso «guía completa» es un toast más, y todo toast aparta el resto de la interfaz mientras se ve.

**Flecha de la nave:** su marca en el borde nunca baja de `EDGE_BOTTOM`, para que la nota del pie no la tape; y el diálogo de niveles de la nave (o de lo construido) abierto en cualquier paso recibe el guante de salir (`upgrade_click`) pasado `LEAVE_MS`. `view.rs` señala la nave con `shop::SHIP_PIECE` (`ship_mark`), el mismo icono que el minimapa.

- **Mejorar torres** (`Upgrade`, tras `Build`): el guante señala el botón de mejorar sobre la torre y luego la X de sus niveles (`upgrade_click`); acaba al cerrar el diálogo. Mientras dura la guía lo construido no muestra destruir (`guide_locks_raze`) y la nave nunca lo muestra. En `OpenClock` solo se guía a abrir el reloj; el paso acaba al cerrarlo el jugador.
- **Salir de una tienda** (`close_shop`): ver la regla de abajo.
- **Salir de la mochila**: con la mochila abierta en un paso que no guía por clics, el guante señala su X (`close_pack`).
- Las señales para salir de un menú (`close_shop`, `close_pack`, `close_levels`) salen cuando el menú lleva abierto `LEAVE_MS` (1,5 s) para que el jugador lo vea; si el menú ya llevaba más tiempo, salen en cuanto se cumple la condición.
- **Solo lo del paso**: en los pasos por clics la lista de construir muestra únicamente la categoría y la fila que pide el paso (`guide_focus`); en las tiendas se oculta la pestaña que no toca (`guide_hidden_tab`: Comprar en la venta, Mejorar en el hacha y el pico) y el paso del hacha o del pico solo ofrece esa herramienta (`guide_shows_row`). La X de la tienda sale al no quedar nada que vender (`shop_done`).
- **La tienda no se cierra con algo por hacer** (`shop_ask`, `guide_locks_shop`): en la venta mientras no alcance para el hacha, y en el hacha o el pico mientras se pueda comprar, cerrar no hace nada y el guante señala la fila a tocar (`sell_row`, `buy_axe`, `buy_pickaxe`). En cuanto se cumple (rico, hacha o pico comprados, nada que vender) el guante de la X sale al instante (`close_shop_done`); en cualquier otro caso espera `LEAVE_MS`.
- **La meta de venta es el hacha** (`guide_goal`): mientras el jugador no lleva hacha, `rich` y `gathered` miden el precio del hacha más barata (no el de la herramienta más barata, que podía ser la red).
