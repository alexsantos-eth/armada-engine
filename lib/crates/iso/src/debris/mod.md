# Debris

Este dominio sabe de qué piezas está armada cada entidad y cómo salen despedidas cuando se recolecta. Toda entidad nace de las piezas del kit voxel (`artifacts/vox/clay/vox_prefabs.py`); el pipeline guarda cómo en un JSON por modelo y renderiza cada pieza con Blender y el juego lo usa para que, al caer lo recolectado, sus piezas exploten en vez de desaparecer sin más.

- **Las piezas** (`parts.rs`): `content/json/entity-parts.json` (de `vox_parts_pack.py`) trae, por sprite de entidad, las piezas en el orden en que se armó: el nombre en el kit, el vóxel donde está plantada (`at`, sobre su punto más bajo) y el sprite con que se dibuja (`debris/p_<hash>`, renderizado con Blender y el mismo acabado clay por `artifacts/vox/clay/vox_debris.py`, con el origen de la pieza en el pie de la casilla ancla). Una pieza más ancha que la casilla se renderiza movida (`shift`, en vóxeles) y la vista la devuelve a su sitio. Solo están las entidades con regla de recolección. Los vóxeles son los del pipeline: 128 por casilla (`VOXELS_PER_TILE`) y 85 por bloque de alto (`VOXELS_PER_BLOCK`); el archivo trae su unidad y `parse_parts` lo rechaza si no coincide. El eje del modelo va al revés que el de la rejilla (su x corre abajo a la derecha): `model_to_grid` lo cambia.
- **La explosión** (`blast.rs`): `blast` lanza cada pieza desde el medio del volumen de la entidad hacia donde estaba, con un giro y una velocidad que salen de un flujo sembrado (`DustRandom`), más alto cuanto más alta estaba. `pose_at` es una función cerrada del tiempo desde la explosión, sin estado: un arco, un único rebote (`DEBRIS_BOUNCE`), reposo y, desde `DEBRIS_FADE_AT_MS`, se encoge hasta `DEBRIS_MIN_SCALE` y se desvanece; a los `DEBRIS_MS` ya no hay nada. La misma semilla rompe la entidad siempre igual. Una pieza que empieza enterrada (la placa de una mina) y a la que el impulso no le alcanza para asomar no rebota: `flights` nunca saca la raíz de un negativo.
- **La construcción** (`build.rs`): el experimento inverso. `build_pose_at` corre la explosión hacia atrás: cada pieza sale de donde acabaría tendida (`rest_of`), vuela en arco y se asienta donde estaba plantada, creciendo de `DEBRIS_MIN_SCALE` a su tamaño y opacándose. Las piezas esperan `BUILD_DELAY_PER_BLOCK_MS` por bloque de altura, así que el árbol sube del tronco a la copa; `build_ms` dice cuándo aterriza la última. Es una función cerrada del tiempo, sin estado y sin terreno (la vista pone la base de la entidad como suelo).
- **Cómo se ve un item suelto** (`looks` del mismo archivo): cada item, y cada potenciador de las hordas, con el sprite de la pieza que lo representa en el suelo cuando no sale de ninguna entidad (`PartsCatalog::look`).
- **La caída** (`fall.rs`): `Body` es una pieza que obedece al terreno, avanzada a pasos fijos (`FALL_STEP`): gravedad, rebote en lo alto de la columna que pisa (un nivel inferior, la arena), una columna más alta la devuelve, y el agua se la queda y flota (`afloat`). `settle` la deja asentarse; `Drops::spawn_pieces` lo usa para que los drops caigan al nivel de abajo o al agua, y la vista (`debris_view.rs`) hace avanzar los cuerpos de la explosión sobre el terreno real.

La vista (`src/harvest/debris_view.rs`) pone el sprite de cada pieza en pantalla y lleva los relojes; nada de esto se guarda ni toca la simulación.

## Catálogo de API pública

### `parts.rs`

#### Funciones y métodos

- [`parse_parts`](parts.rs) — Lee `content/json/entity-parts.json`.
  - Firma: `pub fn parse_parts(json: &str) -> Result<PartsCatalog, PartsError> {`
- [`parts_key`](parts.rs) — La clave por la que se encuentra un sprite: su ruta sin el `/assets/` delante ni la extensión detrás.
  - Firma: `pub fn parts_key(sprite: &str) -> &str {`
- [`PartsCatalog::of_sprite`](parts.rs) — Las piezas de la entidad que se dibuja con `sprite`, si tiene.
  - Firma: `pub fn of_sprite(&self, sprite: &str) -> Option<&EntityParts> {`
- [`model_to_grid`](parts.rs) — Dónde cae en el suelo un punto del modelo, en columnas desde el centro del ancla; la x y la y del modelo se cambian y se invierten.
  - Firma: `pub fn model_to_grid(x: f64, y: f64) -> GridPoint {`
- [`PartsCatalog::len`](parts.rs) — Cuántas entidades conoce el catálogo.
  - Firma: `pub fn len(&self) -> usize {`
- [`PartsCatalog::is_empty`](parts.rs) — Si el catálogo no conoce ninguna entidad.
  - Firma: `pub fn is_empty(&self) -> bool {`
- [`footprint_offset`](parts.rs) — Cuánto se aleja el volumen de la entidad del centro de su casilla ancla, en columnas: una huella corre hacia +x.
  - Firma: `pub fn footprint_offset(tiles: [u32; 3]) -> GridPoint {`
- [`shift_to_grid`](parts.rs) — Las columnas que el sprite de una pieza ancha se renderizó fuera de su pie: se apoya en el lienzo de 2x2.
  - Firma: `pub fn shift_to_grid(shift: [f64; 2]) -> GridPoint {`

#### Constantes

- [`VOXELS_PER_TILE`](parts.rs) — Vóxeles a lo ancho de una casilla.
  - Declaración: `pub const VOXELS_PER_TILE: f64 = 128.0;`
- [`VOXELS_PER_BLOCK`](parts.rs) — Vóxeles en un bloque de alto.
  - Declaración: `pub const VOXELS_PER_BLOCK: f64 = 85.0;`

#### Tipos

- [`Part`](parts.rs) — Una pieza del kit puesta en una entidad: su nombre, dónde está plantada, su sprite y cuánto se movió al renderizarlo.
  - Declaración: `pub struct Part { pub piece: String, pub at: [f64; 3], pub sprite: String, pub shift: [f64; 2] }`
- [`EntityParts`](parts.rs) — Una entidad como las piezas de que se hizo, en el orden en que se armó.
  - Declaración: `pub struct EntityParts { pub tiles: [u32; 3], pub parts: Vec<Part> }`
- [`PartsCatalog`](parts.rs) — Las piezas de cada entidad que puede estallar, buscadas por su sprite.
  - Declaración: `pub struct PartsCatalog { .. }`
- [`PartsError`](parts.rs) — Por qué no se leyeron las piezas: JSON que no es o unidades distintas a las del motor.
  - Declaración: `pub enum PartsError { Json(..), Units }`

### `blast.rs`

#### Funciones y métodos

- [`blast`](blast.rs) — Lanza cada pieza desde el medio de la entidad, repartidas por el flujo de `seed`.
  - Firma: `pub fn blast(parts: &EntityParts, seed: u64) -> Vec<Fragment> {`
- [`pose_at`](blast.rs) — Cómo se ve un fragmento `ms` después de la explosión; `None` cuando ya no está.
  - Firma: `pub fn pose_at(fragment: &Fragment, ms: f64) -> Option<Pose> {`
- [`rest_of`](blast.rs) — Dónde acaba tendido `fragment`, en columnas desde el centro del ancla: donde termina su rebote.
  - Firma: `pub fn rest_of(fragment: &Fragment) -> [f64; 2] {`
- [`look_at`](blast.rs) — La parte de su tamaño a la que se dibuja una pieza y su opacidad `ms` después de la explosión; `None` cuando ya no está.
  - Firma: `pub fn look_at(ms: f64) -> Option<(f64, f64)> {`

#### Constantes

- [`DEBRIS_MS`](blast.rs) — Milisegundos reales desde la explosión hasta que no queda ninguna pieza.
  - Declaración: `pub const DEBRIS_MS: f64 = 1900.0;`
- [`DEBRIS_FADE_AT_MS`](blast.rs) — Milisegundos desde los que las piezas se encogen y se desvanecen.
  - Declaración: `pub const DEBRIS_FADE_AT_MS: f64 = 1300.0;`
- [`DEBRIS_MIN_SCALE`](blast.rs) — Lo menos que se encoge una pieza, como parte de su tamaño.
  - Declaración: `pub const DEBRIS_MIN_SCALE: f64 = 0.55;`
- [`DEBRIS_GRAVITY`](blast.rs) — Bloques por segundo al cuadrado con que caen.
  - Declaración: `pub const DEBRIS_GRAVITY: f64 = 22.0;`
- [`DEBRIS_BOUNCE`](blast.rs) — Parte de la velocidad que conserva al tocar el suelo.
  - Declaración: `pub const DEBRIS_BOUNCE: f64 = 0.3;`
- [`DEBRIS_SLIDE`](blast.rs) — Parte de la velocidad lateral que conserva en ese rebote.
  - Declaración: `pub const DEBRIS_SLIDE: f64 = 0.4;`
- [`DEBRIS_SPEED`](blast.rs) — Columnas por segundo a las que salen, la más lenta y la más rápida.
  - Declaración: `pub const DEBRIS_SPEED: (f64, f64) = (0.8, 2.2);`
- [`DEBRIS_THROW`](blast.rs) — Bloques por segundo con que suben, la más baja y la más alta.
  - Declaración: `pub const DEBRIS_THROW: (f64, f64) = (2.4, 4.4);`
- [`DEBRIS_THROW_PER_BLOCK`](blast.rs) — Bloques por segundo que suma cada bloque de altura a que estaba la pieza.
  - Declaración: `pub const DEBRIS_THROW_PER_BLOCK: f64 = 0.35;`

#### Tipos

- [`Fragment`](blast.rs) — Una pieza en vuelo: dónde estaba y cómo salió lanzada.
  - Declaración: `pub struct Fragment { pub part: usize, pub start: [f64; 3], pub velocity: [f64; 3] }`
- [`Pose`](blast.rs) — Dónde está un fragmento y cómo se ve.
  - Declaración: `pub struct Pose { pub at: [f64; 3], pub scale: f64, pub alpha: f64 }`

**Entidades largas.** Una huella de varias casillas corre hacia +x y +y desde su ancla, así que el modelo se dibuja desde la esquina lejana: `footprint_offset(tiles)` suma `tiles - 1` columnas al punto de partida de cada pieza (`blast`), y una entidad de 1×1 queda igual.

### `build.rs`

#### Funciones y métodos

- [`build_ms`](build.rs) — Milisegundos desde que la primera pieza sale del suelo hasta que la última se asienta.
  - Firma: `pub fn build_ms(fragments: &[Fragment]) -> f64 {`
- [`build_pose_at`](build.rs) — Cómo se ve `fragment` a `ms` de empezar la construcción: la explosión al revés; `None` si aún espera.
  - Firma: `pub fn build_pose_at(fragment: &Fragment, ms: f64) -> Option<Pose> {`

#### Constantes

- [`BUILD_DELAY_PER_BLOCK_MS`](build.rs) — Milisegundos que espera una pieza por cada bloque de altura.
  - Declaración: `pub const BUILD_DELAY_PER_BLOCK_MS: f64 = 320.0;`
- [`BUILD_FADE_IN`](build.rs) — Parte de su vuelo que tarda una pieza en recuperar tamaño y opacidad.
  - Declaración: `pub const BUILD_FADE_IN: f64 = 0.35;`

### `fall.rs`

#### Funciones y métodos

- [`Body::thrown`](fall.rs) — El cuerpo de `fragment` lanzado desde la casilla centrada en `origin`, cuya entidad estaba sobre el bloque `base`.
  - Firma: `pub fn thrown(fragment: &Fragment, origin: [f64; 2], base: f64) -> Self {`
- [`Body::step`](fall.rs) — Avanza la caída un [`FALL_STEP`] sobre `ground`, que dice qué hay en cada columna.
  - Firma: `pub fn step(&mut self, ground: &dyn Fn(i32, i32) -> Option<Floor>) {`
- [`settle`](fall.rs) — Deja volar `fragment` desde la casilla centrada en `origin` (su entidad sobre el bloque `base`) hasta que se asienta.
  - Firma: `pub fn settle( fragment: &Fragment, origin: [f64; 2], base: f64, ground: &dyn Fn(i32, i32) -> Option<Floor>, ) -> Body {`

#### Constantes

- [`FALL_STEP`](fall.rs) — Segundos de un paso de la caída.
  - Declaración: `pub const FALL_STEP: f64 = 1.0 / 120.0;`
- [`FALL_LIMIT`](fall.rs) — Segundos tras los cuales una pieza que no se ha asentado se deja en reposo donde está.
  - Declaración: `pub const FALL_LIMIT: f64 = 4.0;`
- [`REST_SPEED`](fall.rs) — Bloques por segundo por debajo de los cuales un rebote deja de serlo: la pieza se queda tendida.
  - Declaración: `pub const REST_SPEED: f64 = 0.9;`
- [`WALL_BOUNCE`](fall.rs) — Parte de su velocidad lateral que conserva una pieza al chocar con una columna más alta y volver atrás.
  - Declaración: `pub const WALL_BOUNCE: f64 = 0.35;`
- [`WATER_DRAG`](fall.rs) — Parte de su velocidad lateral que conserva una pieza al caer al agua, que se la quita casi toda.
  - Declaración: `pub const WATER_DRAG: f64 = 0.15;`
