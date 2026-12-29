# Guía de los primeros pasos

Lo que se le dice a quien acaba de aterrizar, en ocho pasos: mirar la nave, vender, comprar un hacha, construir una brújula y un reloj (los primeros aparatos que enseña la mochila), juntar lo que cuesta la primera defensa, construirla y aguantar la primera horda. Son reglas puras; el cliente ([`src/guide`](../../../../src/guide/mod.md)) reúne los hechos y los enseña.

- **Avanza sola.** `Guide::follow` recibe lo que el jugador ya hizo (`GuideFacts`) y salta todos los pasos cumplidos. Lo hecho en otro orden cuenta (quien ya tiene un hacha no tiene que vender) y nunca vuelve atrás.
- **La primera horda espera** (`Guide::holds_raids`) hasta el último paso, o `GUIDE_WAITS` ticks (seis minutos) si el jugador va a lo suyo.
- **Textos** en `guide.<key>` de los dos catálogos; un test lo comprueba.
- **Guardado** en `systems.guide` (`GUIDE_PART`): el paso y cuánto ha esperado la horda.

## Catálogo de API pública

### `steps.rs`

- [`GuideStep`](steps.rs), [`GUIDE_STEPS`](steps.rs) — Los pasos, en orden, y la clave de su texto (`key`).
- [`GuideFacts`](steps.rs) — Lo que el jugador ya hizo.
- [`Guide`](steps.rs) — Por dónde va: `landing`, `at`, `over`, `follow` y `holds_raids`.
- [`GUIDE_WAITS`](steps.rs) — Lo que la primera horda espera como mucho.

### `part.rs`

- [`with_guide`](part.rs), [`saved_guide`](part.rs), [`GUIDE_PART`](part.rs), [`GUIDE_PART_VERSION`](part.rs) — Su parte del guardado.
