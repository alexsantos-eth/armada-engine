# Controls

Este dominio de cliente decide **qué botón hace qué**. El resto del juego no pregunta por teclas: pregunta por acciones (`controls::pressed(Action::Jump)`, `controls::down(Action::Run)`) y este módulo las traduce a lo que el jugador tenga mapeado. Una tecla suelta en otro módulo es un error; la única excepción es la escritura de texto en el buscador del editor (`maker`), que lee letras, Retroceso, Intro y Esc tal cual.

**Dispositivos.** Hoy solo hay teclado. `Button` es lo que se puede pulsar, con una variante por dispositivo (`Key`); un mando entra como otra variante con su `id`, su `label` y su lectura en `live.rs`, y su propia sección en el archivo guardado (junto a `keyboard`). Quien usa las acciones no cambia.

**Acciones.** Hay dos clases:

- Las **listadas** (`LISTED`), que el jugador mapea: cada una tiene dos huecos, la tecla principal y otra. Por defecto son las de siempre.
- Las **fijas** (`Back` con `Esc`, los números `Pick` y `Tool`, los atajos del editor y las teclas de datos `T`, `H` y `P`), que no salen en la configuración. Si el jugador da su tecla a una acción listada, la fija la cede mientras la tenga.

En los menús (tienda, mejoras, niveles) se navega con las acciones de moverse y se acepta con `Confirm` o `Jump`, así que siguen al mapeo.

**Repetidas.** Una tecla nunca está en dos acciones listadas: al darla a una, quien la tenía se queda con la que sale (`Bindings::bind`). Si no sale ninguna, porque el hueco estaba vacío, la otra acción la pierde y se ve con una raya.

**Guardado.** Los cambios se guardan al momento en `iso_controls.json`, junto a la partida pero aparte de ella (`save::store_note`; en la web, `localStorage`), así que valen para todos los mundos y también cuando la partida no se guarda. `load` los lee al arrancar, menos en una escena guionizada, que corre siempre con las teclas por defecto. Un archivo ilegible o de otra versión se ignora; una acción que falte abre con sus teclas por defecto, si siguen libres.

`Ctrl+S` guarda la partida además de la acción `Save`, salvo que el jugador use `Ctrl` para otra cosa.

**La configuración** (`menu.rs`, pintada por [`ui`](../ui/mod.md) en `controls_draw.rs`) se abre con «Configuración» en la pantalla de inicio ([`game::mode_choice`](../game/mod.md)), solo sin controles táctiles. Pulsar un hueco lo deja esperando: la siguiente tecla se queda en él, `Esc` lo cancela y Retroceso lo vacía. Va en dos columnas si caben y, si no, en una, con páginas cuando falta alto.

Para añadir una acción: su variante y sus teclas en `action.rs`, su `id` y su sitio en `LISTED` si se puede mapear, y su nombre en `controls.action.<id>` de los dos catálogos de textos.

## Catálogo de API pública

- [`Action`](action.rs) — Lo que el jugador puede pedir. `id` (nombre guardado, solo las listadas), `name` (texto en la configuración) y `defaults` (sus dos teclas de inicio).
- [`Button`](button.rs) — Algo que se puede pulsar. `of_key` (si esa tecla se puede mapear), `id`/`from_id` (cómo se guarda) y `label` (lo que lleva impreso, traducido si es una palabra).
- [`pressed`](live.rs), [`down`](live.rs) — Si la acción se pulsó en este fotograma o se mantiene.
- [`any_pressed`](live.rs) — Si se pulsó cualquier tecla (acelera la toma de apertura).
- [`saves`](live.rs) — Si se pidió guardar: `Save` o `Ctrl+S`.
- [`label`](live.rs) — Lo que lleva impreso la tecla de una acción; la usan la chapa del botón de acción del HUD y la guía de escritorio ([`guide`](../guide/mod.md)).
- [`current`](live.rs), [`load`](live.rs) — Una copia del mapeo en uso y su lectura al arrancar.
- [`ControlsMenu`](menu.rs) — La configuración abierta: página y hueco que espera (`waiting`); `update` lee un fotograma, guarda lo que cambia y dice si se cierra; `held` es la de las escenas.
- [`ControlsLayout`](menu.rs) — Dónde va cada cosa de la configuración en una pantalla dada.

## Detalles de implementación

- `Bindings` (`bindings.rs`) — El mapeo, puro: `buttons`, `any`, `holds`, `bind`, `clear` y `to_json`/`from_json` (`schemaVersion` 1).
- `ControlsMenu::settle` — La regla pura del menú a partir de un `Gesture` (dónde se pulsó, dónde se soltó y qué tecla). Un toque cuenta si se suelta donde empezó.
- `live::CURRENT` — El mapeo de la corrida, por hilo, como el idioma de `iso::i18n`.
