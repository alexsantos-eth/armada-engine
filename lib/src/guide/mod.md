# Guía en pantalla

Enseña los primeros pasos de [`iso::guide`](../../crates/iso/src/guide/mod.md) sin tapar el mundo: una nota pequeña al pie (`draw_guide`, en [`src/ui`](../ui/mod.md)) y una marca que señala a dónde ir.

- **Los hechos** (`guide_facts`) salen de la cartera, de si lleva brújula y reloj, las herramientas, la mochila, las defensas, la horda que toca y si ya se vieron los botones de la nave (`OwnedHands::ship_seen`). `update_guide` los pasa a la guía en cada fotograma sin menú; al cambiar de paso suena y la nota vuelve a subir.
- **La marca.** Los pasos de la nave, la tienda y la herrería llevan a algo del mundo (`goal_of`). Si está en pantalla, su icono flota siempre encima (`guides_to`); si no, `collect_guide_mark` lo pone en el borde, en su dirección (`edge_point`). Se busca entre los chunks cargados cada `LOOK_MS`.
- **No estorba.** La nota se esconde con un menú abierto, al colocar una construcción y durante una horda. Su X la quita para siempre (`close_guide`).
- **Quién la ve.** `opening`: solo quien aterriza por primera vez; una partida anterior a la guía, el editor y las escenas abren sin ella.

## El guante

Las **lecciones** ([`iso::guide::Lesson`](../../crates/iso/src/guide/mod.md)) enseñan los controles táctiles sobre el juego en vivo, sin abrir ninguna pantalla: un guante de arcilla hace el gesto en su sitio y la nota lo dice con palabras. Solo salen con controles táctiles.

- **Se aprenden haciéndolas.** `update_coach` mira cada fotograma qué hace el jugador (`does`), también lo que aún no se le ha enseñado: quien ya sabe algo no lo ve nunca. Andar, correr y mirar piden mantener el gesto un momento (`practice`).
- **Cada una a su tiempo** (`teachable`). Recolectar sale junto a algo que se recolecta, vender junto a un mercader, colocar cuando cabe lo que se construye, ver mejoras con sus botones a la vista, y mapa y reloj cuando se llevan. Mientras hay una lección, los pasos de la guía esperan.
- **Toca el botón de verdad** (`gesture_of`): los rectángulos son los del HUD, la mochila y los edificios, no copias.
- **Se aparta** (`glove_show`) en cuanto el dedo del jugador toma el stick, salvo en los saltos, donde solo queda la mano que toca, al otro lado de la pantalla. La mano es izquierda o derecha y viene de abajo o de arriba según quepa.
- **La X** salta solo la lección a la vista. Las partidas viejas también las reciben.

## Catálogo

- [`GuideView`](view.rs), [`opening`](view.rs) — La guía con lo que solo necesita la pantalla y con cuál se abre una partida.
- [`Goal`](view.rs), [`goal_of`](view.rs), [`edge_point`](view.rs) — A qué lleva un paso y dónde va su marca.
- [`Coach`](coach.rs) — La lección a la vista y lo que se ha practicado de cada una.
- [`update_coach`](coach.rs), [`lesson_shown`](coach.rs), [`skip_lesson`](coach.rs), [`teach`](coach.rs), [`glove`](coach.rs) — Las lecciones en un fotograma, saltar una, enseñar una sola (escenas) y lo que pinta el guante (`impl Game`).
- [`Gesture`](glove.rs), [`Stage`](glove.rs), [`glove_show`](glove.rs) — La coreografía pura de cada gesto; devuelve [`GloveShow`](glove.rs) con sus [`Hand`](glove.rs), [`TouchRing`](glove.rs) y el stick.
- [`update_guide`](view.rs), [`guide_chip`](view.rs), [`guide_close`](view.rs), [`close_guide`](view.rs), [`guides_to`](view.rs), [`collect_guide_mark`](view.rs) — Lo que hace en un fotograma (`impl Game`). Al completarla, el aviso «guía completa» aparta el resto de la interfaz mientras se ve.
