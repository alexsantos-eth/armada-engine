# Water

Este dominio de cliente construye las vistas de reflejos de agua a partir de la geometría calculada por `iso::water`. Gestiona las capas, recursos y transformaciones visuales necesarios para presentar las superficies acuáticas.

El agua nunca es un espejo: cada pieza se encola como un barrido de copias (`iso::water::blur_taps`) con la clave de dibujo de su casilla, la propia a opacidad plena y las de debajo cada vez más tenues sobre ella; el radio lo da la profundidad a la que cuelga esa pieza (`piece_depth`, `blur_radius`), así que una pieza pegada a la línea de agua gasta una o dos copias y el extremo hundido hasta `BLUR_TAPS`. El orden de encolado importa: `draw_sorted` ordena de forma estable, así que las copias se componen en el orden en que se añaden.

La superficie del agua la pinta el shader de la escena (`scene_material::WATER`): cada casilla de agua es un cuadrilátero propio (`DrawKind::Water`; las vecinas comparten esquinas idénticas y no queda costura, y el sprite del bloque solo se dibuja cuando se ven sus laterales sobre un vecino más bajo) cuyas esquinas llevan su posición en el mundo y su distancia a la orilla (`iso::water::ShoreField`, calculada por fotograma en `WaterField`, con la tierra y lo que se alza en el agua como orilla). Con eso el shader dibuja el degradado turquesa → azul profundo, la red cáustica animada tipo Voronoi, y la espuma con burbujas pegada a la orilla y alrededor de lo que está en el agua. Quien nada agita el agua: `wake::Wake` guarda su punto y la estela que deja (hasta `WAKE_POINTS`), el shader los recibe en el uniform `Wake` y curva la red del Voronoi en anillos alrededor de cada uno y reúne ahí espuma que se encoge al desvanecerse la estela; y las casillas de agua de su nivel o más bajas se dibujan antes que el nadador (`keep_swimmer_over_water`) para que su cuerpo hundido no quede cortado, y su dibujo se parte en dos (`submerged_halves`): la parte de arriba tal cual y la de abajo muy oscura, como cubierta por el agua, con la línea de corte ondulándose en franjas finas (`wavy_bands`); al hundirse del todo (`iso::player::swim::submersion`) la línea sube por el cuerpo hasta cubrirlo entero, con el tono `SUNK_TINT`. Los reflejos se agitan de lado con el oleaje (`WOBBLE` en `normal.y` del vértice) y, donde nada el jugador, con los mismos anillos de la estela: el shader lee cada píxel del reflejo como un punto del agua (uniform `Plane`, `set_water_plane`) y desplaza la textura con `wake_push`. El mundo tiene un único nivel de agua (`iso::terrain::WATER_LEVEL`).

Debe consumir la geometría de dominio sin recalcular sus reglas de recorte. Los detalles del backend, como render targets o materiales, se encapsulan para que no afecten al núcleo.

No determina dónde existe agua ni qué puede reflejarse. Esas decisiones se obtienen del mundo y del dominio `iso::water`.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `reflection_view.rs`

#### Tipos

- [`WaterCell`](reflection_view.rs) — El agua de una casilla, vista por lo que se refleja en ella.
  - Firma: `pub struct WaterCell { pub level: f64, pub elevation: f64, }`
- [`Reflected`](reflection_view.rs) — Qué está mostrando el agua. `Standing` voltea un sprite de pie; `AsDrawn` lo coloca tal como está dibujado (el sprite de reflejo del terreno, pensado para colgar de la línea de agua).
  - Firma: `pub enum Reflected { Standing, AsDrawn, }`

- [`WaterCell::shore`](reflection_view.rs) — Distancia a la orilla, en casillas, de cada esquina de la casilla de agua, desde la más cercana a la cámara y en sentido horario.

- [`ReflectionSprite`](reflection_view.rs) — El sprite que se está reflejando y el terreno sobre el que está: el slot del atlas del que sale el dibujo, el sitio del artwork en pantalla y dónde están sus pies, en bloques sobre el suelo — `lift` incluido para un salto, cuyo arco también muestra el agua.
  - Firma: `pub struct ReflectionSprite { pub texture: usize, pub frame: SpriteFrame, pub layout: SpriteLayout, pub feet: ScreenPoint, pub elevation: f64, pub lift: f64, }`

#### Funciones y métodos

- [`collect_reflection`](reflection_view.rs) — Encola lo que el agua muestra de `sprite`, cortado a las casillas de agua que cubre.
  - Firma: `pub fn collect_reflection( sprite: ReflectionSprite, reflected: Reflected, projection: ProjectionConfig, water_at: impl Fn(i32, i32) -> Option<WaterCell>, out: &mut Vec<SpriteDraw>, ) {`
- [`reflection_may_show`](reflection_view.rs) — Pone en cola lo que el agua muestra de `sprite`.
  - Firma: `pub fn reflection_may_show( layout: SpriteLayout, feet_y: f64, box_height: f64, screen: (f32, f32), ) -> bool {`

#### Constantes

- [`REFLECTION_ALPHA`](reflection_view.rs) — Opacidad con la que se dibuja lo que el agua refleja.
  - Declaración: `pub const REFLECTION_ALPHA: f32 = 1.0;`

- [`REFLECTION_TINT`](reflection_view.rs) — Lo por lo que el agua multiplica el dibujo.
  - Declaración: `pub const REFLECTION_TINT: Color = Color::new( 0xc4 as f32 / 255.0, 0xdb as f32 / 255.0, 0xe4 as f32 / 255.0, REFLECTION_ALPHA, );`

- [`REFLECTION_LAYER`](reflection_view.rs) — Los reflejos se dibujan en la capa de las sombras horneadas sobre el suelo.
  - Declaración: `pub const REFLECTION_LAYER: i32 = crate::lighting::shadow_view::GROUND_SHADOW_LAYER;`

- [`MAX_REFLECTION_DROP`](reflection_view.rs) — Hasta cuántas casillas en cada sentido se abre la ventana que busca el agua que cubre el reflejo, en bloques.
  - Declaración: `pub const MAX_REFLECTION_DROP: f64 = 4.0;`

## Detalles de implementación

### `reflection_view.rs`

#### Funciones internas

- [`smeared_tint`](reflection_view.rs) — El tinte del agua para una copia del barrido: su opacidad sobre lo ya dibujado.
  - Firma: `fn smeared_tint(alpha: f64) -> Color {`

### `wake.rs`

#### Funciones y métodos

- [`Wake::advance`](wake.rs) — Avanza la estela `frame_ms`; `swimmer` es donde nada el jugador (celdas del mundo), si nada.
  - Firma: `pub fn advance(&mut self, frame_ms: f32, swimmer: Option<(f32, f32)>) {`
- [`Wake::points`](wake.rs) — Los puntos para el shader, `(x, y, strength, age)` cada uno, con la edad desde `0`.
  - Firma: `pub fn points(&self) -> [[f32; 4]; WAKE_POINTS] {`

#### Constantes

- [`WAKE_POINTS`](wake.rs) — Puntos de estela que toma el shader del agua: el propio nadador y el rastro tras él.
  - Declaración: `pub const WAKE_POINTS: usize = 6;`
