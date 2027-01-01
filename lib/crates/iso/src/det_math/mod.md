# Det math

This domain offers deterministic trigonometry: `sin`, `cos`, `atan` and `atan2` built only from `+ - * /`, `sqrt` and `round`, the operations IEEE 754 pins to the last bit. `f64::sin` and company call each platform's libm, which differs between native and WebAssembly, so everything the simulation decides with angles must use these functions.

Results must match the libm within a small error (less than 1e-12) and be identical bit by bit on any platform. The functions are pure and keep no state.

It depends on no other domain nor on the client.

## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `trig.rs`

#### Functions

- [`sin`](trig.rs) — Sine of `x` radians, the same bits on every platform.
  - Signature: `pub fn sin(x: f64) -> f64 {`

- [`cos`](trig.rs) — Cosine of `x` radians, the same bits on every platform.
  - Signature: `pub fn cos(x: f64) -> f64 {`

- [`atan`](trig.rs) — Arctangent of `x`, in `(-π/2, π/2)`.
  - Signature: `pub fn atan(x: f64) -> f64 {`

- [`atan2`](trig.rs) — The angle of the point (`x`, `y`) from the positive x axis, in `(-π, π]`.
  - Signature: `pub fn atan2(y: f64, x: f64) -> f64 {`
