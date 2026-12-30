# Guía de los primeros pasos

Lo que se le dice a quien acaba de aterrizar, en nueve pasos: mirar la nave, vender, comprar un hacha, construir un reloj (sin piedra), comprar un pico y picar la piedra, construir una brújula con ella, juntar lo que cuesta la primera defensa, construirla y aguantar la primera horda. Son reglas puras; el cliente ([`src/guide`](../../../../src/guide/mod.md)) reúne los hechos y los enseña.

- **Avanza sola.** `Guide::follow` recibe lo que el jugador ya hizo (`GuideFacts`) y salta todos los pasos cumplidos. Lo hecho en otro orden cuenta (quien ya tiene un hacha no tiene que vender) y nunca vuelve atrás.
- **La primera horda espera** (`Guide::holds_raids`) hasta el último paso, o `GUIDE_WAITS` ticks (seis minutos) si el jugador va a lo suyo.
- **Textos** en `guide.<key>` de los dos catálogos; un test lo comprueba.
- **Lecciones** (`Lesson`, `Lessons`): los trece controles que se enseñan, en el orden en que se enseñan. `Lessons::next` da la primera sin aprender de las que se pueden enseñar ahora; el cliente decide cuáles y las marca con `learn`. Textos en `guide.touch.<key>` (dedos) y `guide.keys.<key>` (teclado, con `%{key}`).
- **Guardado** en `systems.guide` (`GUIDE_PART`): el paso, cuánto ha esperado la horda y las lecciones aprendidas por su nombre (`learnt`; sin él, ninguna).

## Catálogo de API pública

### `steps.rs`

- [`GuideStep`](steps.rs), [`GUIDE_STEPS`](steps.rs) — Los pasos, en orden, y la clave de su texto (`key`).
- [`GuideFacts`](steps.rs) — Lo que el jugador ya hizo.
- [`Guide`](steps.rs) — Por dónde va: `landing`, `at`, `over`, `follow` y `holds_raids`.
- [`GUIDE_WAITS`](steps.rs) — Lo que la primera horda espera como mucho.

### `lessons.rs`

- [`Lesson`](lessons.rs), [`LESSONS`](lessons.rs) — Cada gesto y su orden; `key` es la clave de su texto.
- [`Lessons`](lessons.rs) — Las aprendidas: `NONE`, `ALL`, `knows`, `learn`, `without` y `next`.

### `part.rs`

- [`with_guide`](part.rs), [`saved_guide`](part.rs), [`GUIDE_PART`](part.rs), [`GUIDE_PART_VERSION`](part.rs) — Su parte del guardado.
