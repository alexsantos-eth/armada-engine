# i18n

The game's languages (English and Spanish) and the lookup of texts. It uses `Texts` of the engine
(`iso_engine_core::i18n`): the catalogs are `lib/data/locales/<language>.json` (nested by area: `shop.*`, `maker.*`, `item.*`,
`load.*`…), they are embedded at compile time and work the same in native and wasm. English is the
fallback language: a key missing in another language comes out in English, and one missing in all of
them comes out as the key itself.

- `Lang` — `En`/`Es`, with `from_tag` (`es-MX`, `en_US.UTF-8`) and `from_tags` (the browser's list).
- `set_language` / `language` — the language of the whole process; `app::language` sets it on start.
- `tr(key)`, `tr_with(key, &[(name, value)])` (fills in `%{name}`), `tr_in(language, key)`,
  `tr_or(key, text)` (the catalog's own text when there is no translation).

**The game's language:** web: `?lang=en` (`web/adapter.js` leaves it in
`saves/iso_lang`); native: `--lang=en`; scenes accept `"language": "en"`. With nothing, Spanish
(`i18n::DEFAULT`); English is still the fallback for missing keys.

**Adding a text:** the same key in `en.json` and `es.json` with the same `%{placeholders}` (a test
requires it, and that every item/tool in `items.json` has its `item.<id>`). Never a loose text in Rust.
Name keys (`ItemDef::label`, `EntityCategory::label`) fall back to the `name` in the data catalog.

### `lang.rs`

#### Functions and methods

- [`Lang::code`](lang.rs) — The language tag the catalogs are named after.
  - Signature: `pub const fn code(self) -> &'static str {`
- [`Lang::from_tag`](lang.rs) — The language a tag such as `es`, `es-MX` or `en_US.UTF-8` asks for, if it is one of ours.
  - Signature: `pub fn from_tag(tag: &str) -> Option<Self> {`
- [`Lang::from_tags`](lang.rs) — The first language a list of tags (the browser's preference order) asks for.
  - Signature: `pub fn from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<Self> {`
- [`Lang::next`](lang.rs) — The other language, for a button that toggles between the two.
  - Signature: `pub const fn next(self) -> Self {`
- [`set_language`](lang.rs) — Makes `lang` the language every text is looked up in.
  - Signature: `pub fn set_language(lang: Lang) {`
- [`language`](lang.rs) — The language texts are looked up in now.
  - Signature: `pub fn language() -> Lang {`
- [`tr_in`](lang.rs) — The text of `key` in `lang`, or in English when it is missing there.
  - Signature: `pub fn tr_in(lang: Lang, key: &str) -> String {`
- [`tr`](lang.rs) — The text of `key` in the current language.
  - Signature: `pub fn tr(key: &str) -> String {`
- [`tr_with`](lang.rs) — Like [`tr`], with each `%{name}` of the text replaced by its value.
  - Signature: `pub fn tr_with(key: &str, values: &[(&str, &str)]) -> String {`
- [`tr_or`](lang.rs) — The text of `key` when the catalogs have it, else `fallback`.
  - Signature: `pub fn tr_or(key: &str, fallback: &str) -> String {`

#### Constants

- [`DEFAULT`](lang.rs) — The language a game starts in when nothing says otherwise.
  - Declaration: `pub const DEFAULT: Lang = Lang::Es;`
- [`Lang::ALL`](lang.rs) — Every language, in the order a picker lists them.
  - Declaration: `pub const ALL: [Lang; 2] = [Lang::En, Lang::Es];`
