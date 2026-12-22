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

### `lang.rs`

#### Funciones y métodos

- [`Lang::code`](lang.rs) — La etiqueta de idioma que da nombre a los catálogos.
  - Firma: `pub const fn code(self) -> &'static str {`
- [`Lang::from_tag`](lang.rs) — El idioma que pide una etiqueta como `es`, `es-MX` o `en_US.UTF-8`, si es uno nuestro.
  - Firma: `pub fn from_tag(tag: &str) -> Option<Self> {`
- [`Lang::from_tags`](lang.rs) — El primer idioma que pide una lista de etiquetas (el orden de preferencia del navegador).
  - Firma: `pub fn from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<Self> {`
- [`Lang::next`](lang.rs) — El otro idioma, para un botón que alterna entre los dos.
  - Firma: `pub const fn next(self) -> Self {`
- [`set_language`](lang.rs) — Hace de `lang` el idioma en que se busca todo texto.
  - Firma: `pub fn set_language(lang: Lang) {`
- [`language`](lang.rs) — El idioma en que se buscan ahora los textos.
  - Firma: `pub fn language() -> Lang {`
- [`tr_in`](lang.rs) — El texto de `key` en `lang`, o en inglés si falta ahí.
  - Firma: `pub fn tr_in(lang: Lang, key: &str) -> String {`
- [`tr`](lang.rs) — El texto de `key` en el idioma actual.
  - Firma: `pub fn tr(key: &str) -> String {`
- [`tr_with`](lang.rs) — Como [`tr`], con cada `%{nombre}` del texto sustituido por su valor.
  - Firma: `pub fn tr_with(key: &str, values: &[(&str, &str)]) -> String {`
- [`tr_or`](lang.rs) — El texto de `key` si los catálogos lo tienen; si no, `fallback`.
  - Firma: `pub fn tr_or(key: &str, fallback: &str) -> String {`

#### Constantes

- [`DEFAULT`](lang.rs) — El idioma en que arranca el juego cuando nada dice otra cosa.
  - Declaración: `pub const DEFAULT: Lang = Lang::Es;`
- [`Lang::ALL`](lang.rs) — Todos los idiomas, en el orden en que los lista un selector.
  - Declaración: `pub const ALL: [Lang; 2] = [Lang::En, Lang::Es];`
