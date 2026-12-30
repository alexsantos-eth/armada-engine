# Effects — partículas ambientales

Dominio de cliente (`iso-core`) que siembra y dibuja las partículas de ambiente: motas de polen bajo el sol y luciérnagas en la noche. Son estado de vista, como el polvo del jugador y las nubes: van en tiempo real (no en ticks), nunca se guardan y el mundo no sabe que existen. Lo que hay en el aire lo deciden la fase efectiva y el suelo bajo el jugador; hacia dónde va, el viento, con una racha lenta modulada por el tiempo real y la fuerza del viento del bioma.

## Qué hace falta fuera

- El reloj del mundo (`Game::clock`) y el override de luz (`Game::phase_override`, desde el editor o una escena), para saber la fase con `iso::lighting::phase_at`.
- El `ChunkManager`, para la altura del suelo (`column_at(...).elevation`), la superficie (`c.surface`) y la fuerza del viento del bioma (`biomes()` → `world.biome(x, y).wind_strength`). Sin biomas en juego, `iso::wind::DEFAULT_WIND_STRENGTH`.

## API pública

### `ambient.rs`

- [`AmbientKind`](ambient.rs) — enum de las dos clases: `Pollen`, `Firefly`.
- [`SpawnEnv<'a>`](ambient.rs) — qué se ve donde pueden nacer: `center_x`/`center_y` (punto de mira de la cámara, en columnas), `phase` (fase efectiva), `time_ms` (para las rachas), y tres prestados: `height_at`, `surface_at` y `wind_at` (fuerza del viento en la columna).
- [`AmbientParticles::new(seed: u64)`](ambient.rs) — el enjambre vacío; el cliente pasa `WORLD_SEED`, los tests una semilla fija.
- [`AmbientParticles::live(&self) -> usize`](ambient.rs) — cuántas hay en el aire.
- [`AmbientParticles::update(&mut self, elapsed_ms: f64, env: &SpawnEnv)`](ambient.rs) — envejece y deriva las vivas, descarta las que mueren o se alejan, y gasta los acumuladores de nacimiento (una tirada por clase y frame como mucho).
- [`AmbientParticles::collect(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>)`](ambient.rs) — encola cada una como un grumo de arcilla (el blob de `assets/blob.rs`, redondo y con degradado) con `scene_key(..., ENTITY_LAYER, ...)`; heredan la profundidad, el grade de fase y el tilt-shift del pase de presentación.
- [`fade(age_ms: f64, life_ms: f64) -> f64`](ambient.rs) — `pub(crate)`; 0 al nacer y al morir, 1 en medio (smoothstep en los dos bordes de 700 ms).
- [`firefly_pulse(age_ms: f64, phase: f64) -> f64`](ambient.rs) — `pub(crate)`; el parpadeo de la luciérnaga en `[0.1, 1]`.
- `MAX_PARTICLES: usize = 200` — tope global de la bolsa; por debajo, las tasas por clase deciden.

#### Funciones y métodos

- [`AmbientParticles::new`](ambient.rs) — Un conjunto de partículas ambientales vacío.
  - Firma: `pub fn new(seed: u64) -> Self {`
- [`AmbientParticles::live`](ambient.rs) — Cuántas partículas hay en el aire, para las pruebas y el indicador de depuración.
  - Firma: `pub fn live(&self) -> usize {`
- [`AmbientParticles::update`](ambient.rs) — Envejece cada partícula `elapsed_ms` de tiempo real y crea las que permiten la fase y el suelo.
  - Firma: `pub fn update(&mut self, elapsed_ms: f64, env: &SpawnEnv) {`
- [`AmbientParticles::collect`](ambient.rs) — Pone en cola cada partícula como un vóxel grueso en el orden de profundidad de la escena; las luciérnagas.
  - Firma: `pub fn collect( &self, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constantes

- [`MAX_PARTICLES`](ambient.rs) — Toda partícula viva a la vez, de todas las clases.
  - Declaración: `pub const MAX_PARTICLES: usize = 200;`

## Reglas de aparición

| Clase | Cuándo | Dónde |
| ----- | ------ | ----- |
| Polen | Día, amanecer o atardecer (12/s) | Cualquier suelo que no sea agua |
| Luciérnaga | Noche (6/s) o atardecer (3/s) | Hierba o tierra desnuda |

El nacimiento se dispara con un disco de `SPAWN_RADIUS` (15) columnas alrededor del jugador; una partícula se descarta pasadas las 20 columnas o al terminar su vida (6–9 s el polen, 5–8 s la luciérnaga). El scatter sale de un xorshift64* propio: misma semilla y mismos frames → mismo enjambre.

## Límites

- Nada de esto toca el dominio ni el guardado; si un efecto necesita el mundo, se decide aquí leyendo columnas, nunca escribiéndolas.
- Todas las partículas (ambiente, fuego, emisores, estela de la llama, polvo) llegan a `SpriteAtlas::draw_voxel`, que dibuja un grumo redondo dentro de la caja del voxel; los nombres `voxel_*` siguen siendo por la caja. Se dibujan enteros (sin recorte a casillas ni sombra propia); a 5–9 px desaparecen en el tilt-shift.

## Fuego (`fire.rs`)

Llamas, chispas y humo de las entidades con `asset.fire` (la fogata). Mismo contrato que las partículas ambientales: tiempo real, vóxeles con `ENTITY_LAYER`, nada se guarda.

- [`FireSpot`](fire.rs) — un fuego en pantalla: `x`/`y` (centro de su casilla, en columnas), `ground` (bloques de suelo) y `cold` si alumbra de azul, como un rayo.
- [`Fire::new(seed: u64)`](fire.rs) / `Fire::default()` — la bolsa vacía.
- [`Fire::live(&self) -> usize`](fire.rs) — chispas y volutas en el aire.
- [`Fire::update(&mut self, elapsed_ms: f64, spots: &[FireSpot])`](fire.rs) — envejece, descarta y lanza chispas (4,5/s) y humo (2,4/s) por fuego.
- [`Fire::collect(&self, spots, time_ms, projection, draws)`](fire.rs) — encola llamas, chispas y humo.
- [`smoke_colours`](fire.rs) — el humo sale cálido (lo alumbra el fuego), se vuelve gris pálido, se aclara al crecer y de noche casi no se ve.
- `MAX_EMBERS: usize = 160` — tope global de chispas y humo.

## Entidades animadas (`emitters.rs`)

Lo que se mueve sobre las entidades con `asset.effect` en su blueprint (`"effect": "torch"`, etc.). El sprite del atlas queda quieto; las llamas, la farola, las moscas, el vapor y las hojas se dibujan aquí como vóxeles, con las ayudas de `fire.rs` (`flames`, `fade`, `voxel_draw`, `sort_key`). Mismo contrato: tiempo real, `ENTITY_LAYER`, nada se guarda.

| `effect` | Entidad | Qué dibuja |
| -------- | ------- | ---------- |
| `torch` | `torch_post` | La llama de la fogata a la mitad, en la copa del poste; chispas (1,8/s) y un hilo de humo (0,9/s) |
| `engines` | `crashed_ship` | Humo gris claro y suave, más grande que el de la antorcha, que sube de las dos toberas de la nave estrellada |
| `pyre` | `flame_tower_*` | Las dos llamas del brasero, en el cuenco alto de la torre; chispas (5/s) |
| `crystal` | `amber_spire_*` | Un halo ámbar que respira en el cristal y alguna chispa (1,6/s) |
| `brazier` | `brazier` | Dos llamas de la fogata lado a lado, más bajas; chispas (5/s), sin humo |
| `lantern` | `hanging_lantern` | Farola de hierro con cristal que parpadea, colgada de tres eslabones; péndulo de 2,3 s y ±0,3 rad bajo el gancho |
| `flies` | `fly_swarm`, `fly_swarm_bones`, `fly_swarm_sand` | 12 moscas en órbitas de Lissajous con zumbido, alrededor de un punto que deriva despacio |
| `geyser` | `geyser` | Ciclo de 5,2 s: vapor suave (1,4/s) y, en los últimos 1,3 s, ráfaga de gotas (90/s, gravedad 5,5 bloques/s²) y vapor (16/s) |
| `leaves` | `leaf_emitter` | Hojas (0,8/s) que caen desde 1,45–1,95 bloques con aleteo y reposan 1,6 s en el suelo |
| `candles` | `ritual_candles` | Una llamita (base naranja + punta amarilla) en cada una de las 5 mechas, desfasadas |

- [`EffectSpot`](emitters.rs) — `kind` (`iso::entities::EntityEffect`) y `at` (el `FireSpot` de la casilla).
- [`Emitters::new(seed)`](emitters.rs) / `Emitters::default()`; [`live()`](emitters.rs) cuenta lo que hay en el aire.
- [`Emitters::update(elapsed_ms, time_ms, spots)`](emitters.rs) — envejece, descarta y lanza; `time_ms` es el mismo reloj con el que se dibuja (`wind_ms`), para que el géiser sople cuando su chorro se ve.
- [`Emitters::collect(spots, time_ms, projection, draws)`](emitters.rs) — las partes propias de cada spot (función pura del tiempo y la casilla) y los motes.
- [`geyser_burst(time_ms, phase) -> f64`](emitters.rs) — 0 en reposo, sube a 1 y baja durante la ráfaga.
- `MAX_MOTES: usize = 260` — tope global de chispas, humo, gotas, vapor y hojas.

Los anclajes (la copa de la antorcha, el cuenco del brasero, el gancho de la farola, la boca del géiser, las mechas, el cuenco del brasero alto y el cristal de la aguja) se miden en vóxeles de los modelos de `artifacts/vox/clay/vox_buildings.py`, que los nombran en sus comentarios: si se mueve una pieza allí, hay que mover la constante aquí.

Las llamas de antorcha y brasero, las velas y el cristal del farol son luz (`flame.rs`): no los oscurece la noche.


**Puntos de humo editables (`lib/data/emitters.json`, `emit_points.rs`).** Una lista por efecto (hoy `engines`); cada punto lleva `at` (vóxeles desde el centro de la casilla y el suelo, en los ejes del modelo: x e y van cruzadas respecto al juego), `rate` (por segundo), `scale`, `spread`, `drift` (columnas/s en x e y, bloques/s hacia arriba) y `sort` (columnas que se suman a la casilla por la que la partícula se ordena en profundidad: positivo lo manda detrás del sprite, negativo delante; si pasa de ~1,5 lo tapa el suelo). Para mover una boquilla basta editar ese archivo.

El humo y el vapor no son todos el mismo grumo: cada partícula tiene su `phase`, que `blob::cloud_of` convierte en una nube propia (4 a 7 lóbulos, más grandes arriba) y `look()` en un tamaño y un brillo propios; el degradado de tres caras da el volumen (claro arriba, oscuro abajo).

### `windows.rs`

Luz de las ventanas y puertas encendidas de los edificios, solo de noche (`night_share`): la hoja en luz cálida, un bloom en el muro hecho de cuadrados anidados que crecen desde la forma de la hoja (sin rayos; el de una puerta no baja de su pie) y una mancha recta de luz sobre el suelo delante, más corta que la altura de la hoja (`REACH_SHARE`), con un degradado suave hasta cero y más fuerte en las puertas. Todo va en el pase emisivo como `DrawKind::Glow` (quads planos con alfa por esquina), así que nada es redondo. El panel con su bloom y la mancha se marcan `hidden_by_scene` (la mancha lleva además la clave de dibujo del suelo de la casilla donde acaba): `assets::sprites::hide_behind_scene` les quita la luz en las esquinas que cubre una entidad que se dibuja después (un árbol o una casa delante); el dibujo del propio edificio (`WindowGlow::own`) nunca las tapa. El catálogo viene de `iso::windows`.

- [`pane_lights`](windows.rs) — La luz que las hojas echan sobre lo que tienen delante, para los mapas de `rendering/fire_map.rs`; una puerta alcanza más y es más fuerte que una ventana.
  - Firma: `pub fn pane_lights( glows: &[WindowGlow], projection: ProjectionConfig, night: f32, ) -> Vec<PaneLight> {`
- [`collect`](windows.rs) — Encola la luz de cada `WindowGlow` (edificio + `Opening`) para el pase emisivo.
  - Firma: `pub fn collect(glows: &[WindowGlow], projection: ProjectionConfig, emissive: &mut Vec<SpriteDraw>, night: f32) {`

### `soft_glow.rs` y las luciérnagas

Luz de noche sin forma propia, dibujada en el pase emisivo (sobre el grado, así el tinte nocturno no la apaga) y oculta píxel a píxel por lo que se dibuja delante (`rendering::glow_material`).

- [`soft_glow::spot`](soft_glow.rs) — una mancha suave: abanico de quads planos cuyo alfa cae del centro a cero en el borde; `tone` convierte `0xRRGGBB` en color.
- Luciérnagas (`ambient.rs`): ya no son un voxel tinto por el grado, sino un halo verde pálido con un punto brillante que parpadea; al atardecer brillan al 40 %.
- Chispas (`fire::push_spark`): las de fogata, antorcha, brasero, farola y wisp de día se dibujan en la escena y de noche, sobre el grado, con halo; se cruzan con la luz para no dibujarse dos veces. La farola colgante lanza ahora chispas (1,4/s).

#### Funciones y métodos

- [`tone`](soft_glow.rs) — Un tono `0xRRGGBB` como color opaco.
  - Firma: `pub fn tone(rgb: u32) -> Color {`

## Llamas como luz (`flame.rs`)

La forma es la de siempre (Alex, 2026-12-20: las lenguas estilizadas no le gustaron): los seis grumos de [`flames`](flame.rs), de la base roja a la punta amarilla. Lo nuevo es que son luz: cada grumo ([`push_blob`](flame.rs)) es un cuerpo de su color lateral y una copa más clara del color de arriba, dibujados como `DrawKind::Glow` en el pase emisivo. Así la noche no los apaga, lo que está delante los tapa píxel a píxel y el DoF los desenfoca con la escena. `frame_loop` saca los glows del pase emisivo sin reordenarlos (cuerpo antes que copa).

- [`push_fire`](flame.rs) — una fogata escalada `(across, up)` (antorcha 0,5 × 0,55, brasero 2 × 0,72 × 0,62). Las velas y la llama flotante usan `push_blob`.
- [`push_shine`](flame.rs) — halo cálido y, si se pide, un cuerpo: el cristal del farol y el halo del wisp.
- Solo de noche van al pase emisivo: de día (`night_share` = 0) [`light_by_day`](flame.rs) las pasa a la escena, así el target de luz y su desenfoque no corren por un fuego a pleno sol. El bloom de las luces lo calcula el shader del grado en la misma pasada final: no es otra pasada.
- Chispas (`fire::push_spark`): luz de día y de noche: halo naranja, estela corta debajo y punto caliente ([`dot`](flame.rs)).
- Cuántos puntos lleva el contorno de un [`dot`](flame.rs) depende de su radio en pantalla ([`outline_points`](flame.rs)): de 8 en una mota de un par de píxeles a 22 en una bola grande, sin separarse más de `OUTLINE_SLACK` píxeles del círculo. El polen y las chispas son decenas por fotograma, y con 22 puntos fijos sus vértices eran casi todos los de la escena en un móvil.

## Ronda 3 de VFX con Tunic como referencia (`pickup_sparks.rs`, `hit_spark.rs`, `ambient.rs`, `emitters.rs`)

- Destellos de recogida: cada chispa es un halo suave de su color de rareza, una estrella de cuatro puntas que titila ([`star`](flame.rs)) y un núcleo. Luz: con la escena de día, sobre el grado de noche (`light_by_day`).
- Golpe al recolectar ([`hit_spark`](hit_spark.rs)): donde caen las manos se abre y cierra una estrella blanca cálida en 170 ms con cinco trazos que salen de ella; la de talar es más grande. Es local al golpe: nada de sacudida de cámara, flash de pantalla ni hitstop (Alex los rechazó).
- Hojas que caen (`emitters::push_leaf`): forma de hoja plana ([`leaf`](flame.rs)) en dos mitades a los lados del nervio; se balancea como un péndulo y da vueltas sobre su largo (enseña su cara en sombra); en el suelo queda quieta.
- Polen (`ambient::collect_pollen`): mota de sol, un velo cálido alrededor de un punto que titila y a ratos se abre en una estrella diminuta.
- Polvo, humo y vapor: las nubes de partículas (`assets::blob`) llevan un tercer anillo con alfa 0 en el borde, así se funden con el fondo; el polvo crece al disiparse (`DUST_SWELL`) y el vapor del géiser se abre más y se aclara al subir.

### `emit_points.rs`

#### Funciones y métodos

- [`EmitPoint::anchor`](emit_points.rs) — El punto en columnas y bloques, como se mueven las motas.
  - Firma: `pub fn anchor(&self) -> (f64, f64, f64) {`
- [`points`](emit_points.rs) — Los puntos de `kind`, si el archivo lista alguno.
  - Firma: `pub fn points(kind: EntityEffect) -> &'static [EmitPoint] {`

### `emitters.rs`

#### Funciones y métodos

- [`flame_height`](emitters.rs) — Bloques sobre el suelo a los que está la llama de una entidad que arde, si arde.
  - Firma: `pub fn flame_height(kind: EntityEffect) -> Option<f64> {`
- [`Emitters::new`](emitters.rs) — La bolsa vacía; la dispersión de lo que lanzan los puntos sale de `seed`.
  - Firma: `pub fn new(seed: u64) -> Self {`
- [`Emitters::live`](emitters.rs) — Cuántas motas hay en el aire (o en el suelo, en el caso de las hojas).
  - Firma: `pub fn live(&self) -> usize {`
- [`Emitters::update`](emitters.rs) — Envejece y mueve cada mota `elapsed_ms` de tiempo real y quita las gastadas.
  - Firma: `pub fn update(&mut self, elapsed_ms: f64, time_ms: f64, spots: &[EffectSpot]) {`
- [`Emitters::collect`](emitters.rs) — Pone en cola las partes móviles de cada punto (llamas, el farol, las moscas) y cada mota, como vóxeles.
  - Firma: `pub fn collect( &self, spots: &[EffectSpot], time_ms: f64, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`
- [`geyser_burst`](emitters.rs) — Qué fuerte sopla un géiser en `time_ms`: 0 mientras está quieto, sube hasta 1.
  - Firma: `pub fn geyser_burst(time_ms: f64, phase: f64) -> f64 {`

#### Constantes

- [`MAX_MOTES`](emitters.rs) — Todo lo que se lanza a la vez, entre todas las entidades animadas a la vista.
  - Declaración: `pub const MAX_MOTES: usize = 260;`

### `fire.rs`

#### Funciones y métodos

- [`Fire::new`](fire.rs) — El enjambre de fuego vacío; la dispersión de lo que lanza sale de `seed`.
  - Firma: `pub fn new(seed: u64) -> Self {`
- [`Fire::live`](fire.rs) — Cuántas chispas y volutas hay en el aire.
  - Firma: `pub fn live(&self) -> usize {`
- [`Fire::update`](fire.rs) — Envejece cada chispa y voluta `elapsed_ms` de tiempo real, quita las gastadas y deja que cada fuego lance otras.
  - Firma: `pub fn update(&mut self, elapsed_ms: f64, spots: &[FireSpot]) {`
- [`Fire::collect`](fire.rs) — Pone en cola las llamas de cada fuego de `spots` y cada chispa y voluta como vóxeles en el orden de profundidad de la escena.
  - Firma: `pub fn collect( &self, spots: &[FireSpot], time_ms: f64, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constantes

- [`MAX_EMBERS`](fire.rs) — Toda chispa y voluta de humo viva a la vez, de todos los fuegos.
  - Declaración: `pub const MAX_EMBERS: usize = 160;`

### `hit_spark.rs`

#### Funciones y métodos

- [`HitSparks::update`](hit_spark.rs) — Envejece las chispas `elapsed_ms` de tiempo real y quita las gastadas.
  - Firma: `pub fn update(&mut self, elapsed_ms: f64) {`
- [`HitSparks::collect`](hit_spark.rs) — Pone en cola las chispas como luz: con la escena de día, sobre el tinte de la noche al oscurecer.
  - Firma: `pub fn collect( &self, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constantes

- [`HIT_MS`](hit_spark.rs) — Milisegundos reales que dura una chispa de golpe.
  - Declaración: `pub const HIT_MS: f64 = 170.0;`

### `pickup_sparks.rs`

#### Funciones y métodos

- [`spark_count`](pickup_sparks.rs) — Chispas de una recogida: unas pocas para una común y cuatro más por cada escalón.
  - Firma: `pub fn spark_count(rarity: ItemRarity) -> usize {`
- [`PickupSparks::burst`](pickup_sparks.rs) — Lanza las chispas de una recogida de `rarity` desde el punto (`x`, `y`) en columnas, `height` bloques arriba.
  - Firma: `pub fn burst(&mut self, rarity: ItemRarity, (x, y): (f64, f64), height: f64, ground: f64) {`
- [`PickupSparks::update`](pickup_sparks.rs) — Mueve las chispas `elapsed_ms` de tiempo real y quita las que terminaron.
  - Firma: `pub fn update(&mut self, elapsed_ms: f64) {`
- [`PickupSparks::collect`](pickup_sparks.rs) — Pone en cola las chispas como luz: con la escena de día y, al caer la noche, en `emissive`.
  - Firma: `pub fn collect( &self, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constantes

- [`MAX_SPARKS`](pickup_sparks.rs) — Chispas vivas a la vez.
  - Declaración: `pub const MAX_SPARKS: usize = 160;`

### `wisp.rs`

#### Funciones y métodos

- [`Wisp::new`](wisp.rs) — La llama flotante en reposo.
  - Firma: `pub fn new(seed: u64) -> Self {`
- [`Wisp::lamp`](wisp.rs) — La lámpara que es: constante, sin pulso ni impulso cuando se lanza.
  - Firma: `pub fn lamp(&self) -> FireSpot {`
- [`Wisp::send`](wisp.rs), [`Hunt`](wisp.rs) — Manda la llama a pelear a un punto del aire, con el calor que crece al golpear, o la deja volver al hombro.
- [`Wisp::update`](wisp.rs) — Mueve la llama y sus chispas `elapsed_ms` de tiempo real, persiguiendo `anchor`.
  - Firma: `pub fn update(&mut self, elapsed_ms: f64, anchor: Anchor) {`
- [`Wisp::collect`](wisp.rs) — Pone en cola la llama, su brillo y las chispas como luz: en la escena de día.
  - Firma: `pub fn collect( &self, time_ms: f64, projection: ProjectionConfig, (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>), night: f32, ) {`

#### Constantes

- [`MAX_SPARKS`](wisp.rs) — Chispas vivas a la vez.
  - Declaración: `pub const MAX_SPARKS: usize = 120;`
- [`WISP_LIGHT`](wisp.rs) — Cuánto de la luz de una fogata da la llama flotante en reposo.
  - Declaración: `pub const WISP_LIGHT: f32 = 0.85;`
