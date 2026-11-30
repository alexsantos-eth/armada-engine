# Det math

Este dominio ofrece trigonometría determinista: `sin`, `cos`, `atan` y `atan2` construidas solo con `+ - * /`, `sqrt` y `round`, las operaciones que IEEE 754 fija hasta el último bit. `f64::sin` y compañía llaman a la libm de cada plataforma, que difiere entre nativo y WebAssembly, así que todo lo que la simulación decide con ángulos debe usar estas funciones.

Los resultados deben coincidir con la libm con un error pequeño (menos de 1e-12) y ser idénticos bit a bit en cualquier plataforma. Las funciones son puras y no guardan estado.

No depende de ningún otro dominio ni del cliente.

## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `trig.rs`

#### Funciones

- [`sin`](trig.rs#L8) — Seno de `x` radianes, con los mismos bits en cualquier plataforma.
  - Firma: `pub fn sin(x: f64) -> f64 {`

- [`cos`](trig.rs#L30) — Coseno de `x` radianes, con los mismos bits en cualquier plataforma.
  - Firma: `pub fn cos(x: f64) -> f64 {`

- [`atan`](trig.rs#L50) — Arcotangente de `x`, en `(-π/2, π/2)`.
  - Firma: `pub fn atan(x: f64) -> f64 {`

- [`atan2`](trig.rs#L71) — Ángulo del punto (`x`, `y`) respecto al eje x positivo, en `(-π, π]`.
  - Firma: `pub fn atan2(y: f64, x: f64) -> f64 {`
