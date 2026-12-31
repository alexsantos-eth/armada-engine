# Guía de los primeros pasos

Lo que se le dice a quien acaba de aterrizar, en diecisiete pasos: mirar la nave, recoger cosas hasta que valgan un hacha, venderlas, comprar un hacha, comprar un pico, picar la piedra, cortar los troncos y juntar la hierba que cuesta una brújula, construirla, juntar lo que cuesta la primera defensa, construirla, ver cómo se mejora, aguantar la primera horda y, ya con el tiempo corriendo, juntar los troncos y la hierba de un reloj, construirlo, abrirlo y cerrarlo (último paso: con él acaba la guía). Son reglas puras; el cliente ([`src/guide`](../../../../src/guide/mod.md)) reúne los hechos y los enseña.

- **Avanza sola.** `Guide::follow` recibe lo que el jugador ya hizo (`GuideFacts`) y salta todos los pasos cumplidos. Lo hecho en otro orden cuenta (quien ya tiene un hacha no tiene que vender) y nunca vuelve atrás.
- **El tiempo espera** (`Guide::freezes_time`): el mundo nace al empezar el amanecer y el reloj no avanza hasta llegar al paso de la horda (o `GUIDE_WAITS`); entonces corre y la horda sale en el siguiente cambio de fase.
- **La primera horda espera** (`Guide::holds_raids`) hasta el último paso, o `GUIDE_WAITS` ticks (seis minutos) si el jugador va a lo suyo.
- **Textos** en `guide.<key>` de los dos catálogos; un test lo comprueba.
- **Lecciones** (`Lesson`, `Lessons`): los catorce controles que se enseñan, en el orden en que se enseñan. `Lessons::next` da la primera sin aprender de las que se pueden enseñar ahora; el cliente decide cuáles y las marca con `learn`. Textos en `guide.touch.<key>` (dedos) y `guide.keys.<key>` (teclado, con `%{key}`). `Upgrades` no se enseña con guante: su texto es la nota que sale sobre el diálogo de mejoras hasta que el jugador elige la primera.
- **Guardado** en `systems.guide` (`GUIDE_PART`): el paso, cuánto ha esperado la horda y las lecciones aprendidas por su nombre (`learnt`; sin él, ninguna).

## Catálogo de API pública

### `steps.rs`

- [`GuideStep`](steps.rs), [`GUIDE_STEPS`](steps.rs) — Los pasos, en orden, y la clave de su texto (`key`).
- [`GuideFacts`](steps.rs) — Lo que el jugador ya hizo.
- [`Guide`](steps.rs) — Por dónde va: `landing`, `at`, `over`, `follow`, `holds_raids` y `freezes_time`.
- [`GUIDE_WAITS`](steps.rs) — Lo que la primera horda espera como mucho.

### `lessons.rs`

- [`Lesson`](lessons.rs), [`LESSONS`](lessons.rs) — Cada gesto y su orden; `key` es la clave de su texto.
- [`Lessons`](lessons.rs) — Las aprendidas: `NONE`, `ALL`, `knows`, `learn`, `without` y `next`.

### `part.rs`

- [`with_guide`](part.rs), [`saved_guide`](part.rs), [`GUIDE_PART`](part.rs), [`GUIDE_PART_VERSION`](part.rs) — Su parte del guardado.
