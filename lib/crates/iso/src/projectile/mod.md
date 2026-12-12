# Projectile

Dominio puro de los proyectiles que lanza el jugador con un swipe. No dibuja nada ni sabe de pantallas: recibe un rumbo en columnas del mundo y una potencia, y deja volar un cuerpo sobre el terreno.

- **El vuelo** (`flight.rs`): `Flight` envuelve un `iso::debris::Body`, el mismo cuerpo que usan los escombros y los drops, así que la gravedad (`DEBRIS_GRAVITY`), el rebote y la caída a pasos fijos (`FALL_STEP`) son los de siempre: rebota en lo alto de la columna que pisa, una columna más alta lo devuelve (pared), el agua se lo queda. La diferencia es el lanzamiento: `launch_velocity` da velocidad horizontal entre `SPEED_RANGE` según la potencia y una subida fija `LOFT`, de modo que el arco es parecido lance como lance y solo cambia hasta dónde llega.
- **Los choques**: `Flight::step` devuelve `Impact::Ground` (rebote o reposo en lo alto de una columna o en el agua) o `Impact::Wall` (la columna vecina era más alta). La vista los usa para soltar chispas.
- **El final**: en reposo el proyectil sigue brillando `EMBER_MS` y se apaga; `glow` baja de 1 a 0 en ese tiempo y `spent` avisa de que ya no queda.
- **Límites**: `MAX_SHOTS` vivos a la vez (el más viejo cede) y `COOLDOWN_MS` entre un lanzamiento y el siguiente.

El suelo es una función `(x, y) -> Option<Floor>`; el cliente la arma con el terreno y con lo alto de las entidades sólidas (ver `src/projectile/ground.rs`). Nada de esto se guarda.

## Catálogo de API pública

### `flight.rs`

- [`launch_velocity`](flight.rs) — Velocidad `[x, y, z]` de un lanzamiento hacia `direction` (vector unitario en columnas) con potencia 0–1; una potencia fuera de rango o NaN se recorta.
  - Firma: `pub fn launch_velocity(direction: GridPoint, power: f64) -> [f64; 3] {`
- [`Flight`](flight.rs) — Un proyectil: su `Body`, los milisegundos desde el lanzamiento y los que lleva quieto.
  - Firma: `pub struct Flight { pub body: Body, pub age_ms: f64, pub rest_ms: f64 }`
- [`Flight::thrown`](flight.rs) — El proyectil que sale de `from` (columnas y bloques sobre el mar) hacia `direction`.
  - Firma: `pub fn thrown(from: [f64; 3], direction: GridPoint, power: f64) -> Self {`
- [`Flight::step`](flight.rs) — Avanza un `FALL_STEP` sobre `ground` y dice contra qué chocó.
  - Firma: `pub fn step(&mut self, ground: &dyn Fn(i32, i32) -> Option<Floor>) -> Option<Impact> {`
- [`Flight::spent`](flight.rs) — Si ya se apagó (`EMBER_MS` quieto).
  - Firma: `pub fn spent(&self) -> bool {`
- [`Flight::glow`](flight.rs) — Cuánto brillo queda, de 1 a 0.
  - Firma: `pub fn glow(&self) -> f64 {`
- [`Impact`](flight.rs) — Contra qué choca un paso: `Ground` o `Wall`.
  - Firma: `pub enum Impact { Ground, Wall }`

#### Constantes

- `MAX_SHOTS` (8), `COOLDOWN_MS` (220), `SPEED_RANGE` (2,5–6,5 columnas/s), `LOFT` (6 bloques/s), `EMBER_MS` (1400).
