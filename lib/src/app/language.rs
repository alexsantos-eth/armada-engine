//! The language the game speaks: the player's own pick, else what the system or browser prefers.

use iso::i18n::{self, Lang};

/// The argument that picks the language on a native build: `--lang=es`.
#[cfg(any(not(target_arch = "wasm32"), test))]
const LANG_FLAG: &str = "--lang=";
/// The variables a native system keeps its language in, strongest first.
#[cfg(any(not(target_arch = "wasm32"), test))]
const LANG_VARS: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];
/// Where `web/adapter.js` leaves the browser's languages, comma separated, strongest first (a
/// `?lang=` in the address comes first).
#[cfg(target_arch = "wasm32")]
const LANG_KEY: &str = "saves/iso_lang";

/// The language a native run asks for: its `--lang=` argument, else the first system variable that
/// names one of ours.
#[cfg(any(not(target_arch = "wasm32"), test))]
pub(crate) fn native_choice<'a>(
    arguments: impl IntoIterator<Item = &'a str>,
    variable: impl Fn(&str) -> Option<String>,
) -> Option<Lang> {
    arguments
        .into_iter()
        .find_map(|argument| argument.strip_prefix(LANG_FLAG))
        .and_then(Lang::from_tag)
        .or_else(|| {
            LANG_VARS
                .iter()
                .filter_map(|name| variable(name))
                .find_map(|value| Lang::from_tag(&value))
        })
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
        native_choice(arguments.iter().map(String::as_str), |name| {
            std::env::var(name).ok()
        })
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
