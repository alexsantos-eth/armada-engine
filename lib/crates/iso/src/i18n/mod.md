# i18n

Idiomas del juego (inglés y español) y búsqueda de textos. Usa la librería `rust-i18n`: los
catálogos son `lib/data/locales/<idioma>.json` (anidados por zona: `shop.*`, `maker.*`, `item.*`,
`load.*`…), se incrustan al compilar y funcionan igual en nativo y wasm. Inglés es el idioma de
reserva: una clave que falta en otro idioma sale en inglés, y una que falta en todos sale como la
propia clave.

- `Lang` — `En`/`Es`, con `from_tag` (`es-MX`, `en_US.UTF-8`) y `from_tags` (lista del navegador).
- `set_language` / `language` — el idioma de todo el proceso; lo fija `app::language` al arrancar.
- `tr(clave)`, `tr_with(clave, &[(nombre, valor)])` (rellena `%{nombre}`), `tr_in(idioma, clave)`,
  `tr_or(clave, texto)` (el texto propio del catálogo si no hay traducción).

**Idioma de la partida:** web: `?lang=en` (`web/adapter.js` lo deja en
`saves/iso_lang`); nativo: `--lang=en`; las escenas aceptan `"language": "en"`. Sin nada, español
(`i18n::DEFAULT`); el inglés sigue siendo la reserva de claves que falten.

**Añadir un texto:** la misma clave en `en.json` y `es.json` con los mismos `%{huecos}` (un test lo
exige, y que cada ítem/herramienta de `items.json` tenga su `item.<id>`). Nunca un texto suelto en Rust.
Las claves de nombres (`ItemDef::label`, `EntityCategory::label`) caen al `name` del catálogo de datos.
