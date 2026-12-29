# Guía en pantalla

Enseña los primeros pasos de [`iso::guide`](../../crates/iso/src/guide/mod.md) sin tapar el mundo: una nota pequeña al pie (`draw_guide`, en [`src/ui`](../ui/mod.md)) y una marca que señala a dónde ir.

- **Los hechos** (`guide_facts`) salen de la cartera, de si lleva brújula y reloj, las herramientas, la mochila, las defensas, la horda que toca y si ya se vieron los botones de la nave (`OwnedHands::ship_seen`). `update_guide` los pasa a la guía en cada fotograma sin menú; al cambiar de paso suena y la nota vuelve a subir.
- **La marca.** Los pasos de la nave, la tienda y la herrería llevan a algo del mundo (`goal_of`). Si está en pantalla, su icono flota siempre encima (`guides_to`); si no, `collect_guide_mark` lo pone en el borde, en su dirección (`edge_point`). Se busca entre los chunks cargados cada `LOOK_MS`.
- **No estorba.** La nota se esconde con un menú abierto, al colocar una construcción y durante una horda. Su X la quita para siempre (`close_guide`).
- **Quién la ve.** `opening`: solo quien aterriza por primera vez; una partida anterior a la guía, el editor y las escenas abren sin ella.

## Catálogo

- [`GuideView`](view.rs), [`opening`](view.rs) — La guía con lo que solo necesita la pantalla y con cuál se abre una partida.
- [`Goal`](view.rs), [`goal_of`](view.rs), [`edge_point`](view.rs) — A qué lleva un paso y dónde va su marca.
- [`update_guide`](view.rs), [`guide_chip`](view.rs), [`guide_close`](view.rs), [`close_guide`](view.rs), [`guides_to`](view.rs), [`collect_guide_mark`](view.rs) — Lo que hace en un fotograma (`impl Game`). Al completarla, el aviso «guía completa» aparta el resto de la interfaz mientras se ve.
