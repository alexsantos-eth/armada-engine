//! The language the game speaks: Spanish, unless `--lang=` or `?lang=` asks for another.

use iso::i18n::{self, Lang};

/// The argument that picks the language on a native build: `--lang=es`.
#[cfg(any(not(target_arch = "wasm32"), test))]
const LANG_FLAG: &str = "--lang=";
/// Where `web/adapter.js` leaves the `?lang=` of the address, if it has one.
#[cfg(target_arch = "wasm32")]
const LANG_KEY: &str = "saves/iso_lang";

/// The language a native run asks for with its `--lang=` argument.
#[cfg(any(not(target_arch = "wasm32"), test))]
pub(crate) fn native_choice<'a>(arguments: impl IntoIterator<Item = &'a str>) -> Option<Lang> {
    arguments
        .into_iter()
        .find_map(|argument| argument.strip_prefix(LANG_FLAG))
        .and_then(Lang::from_tag)
}

/// The language the browser's list of tags asks for.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn browser_choice(tags: &str) -> Option<Lang> {
    Lang::from_tags(tags.split(','))
}

/// What this run asks for, if anything.
fn requested() -> Option<Lang> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let arguments: Vec<String> = std::env::args().collect();
        native_choice(arguments.iter().map(String::as_str))
    }
    #[cfg(target_arch = "wasm32")]
    {
        crate::save::local_setting(LANG_KEY).and_then(|tags| browser_choice(&tags))
    }
}

/// Makes the language of this run the one every text is looked up in.
pub(crate) fn init() {
    i18n::set_language(requested().unwrap_or(i18n::DEFAULT));
}

#[cfg(test)]
#[path = "language.test.rs"]
mod tests;
