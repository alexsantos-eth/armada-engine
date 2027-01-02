use std::sync::LazyLock;
use std::sync::atomic::{AtomicU8, Ordering};

use iso_engine_core::i18n::{Texts, fill, pick_language};

/// Every text of the game; English fills in for what Spanish lacks.
static TEXTS: LazyLock<Texts> = LazyLock::new(|| {
    Texts::parse(
        Lang::En.code(),
        &[
            (
                Lang::En.code(),
                include_str!("../../../../data/locales/en.json"),
            ),
            (
                Lang::Es.code(),
                include_str!("../../../../data/locales/es.json"),
            ),
        ],
    )
    .expect("the catalogs of the game are checked by a test")
});

/// A language the game is translated into.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Es,
}

/// The language a game starts in when nothing says otherwise.
pub const DEFAULT: Lang = Lang::Es;

impl Lang {
    /// Every language, in the order a picker lists them.
    pub const ALL: [Lang; 2] = [Lang::En, Lang::Es];

    /// The language tag the catalogs are named after.
    pub const fn code(self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Es => "es",
        }
    }

    /// The language a tag such as `es`, `es-MX` or `en_US.UTF-8` asks for, if it is one of ours.
    pub fn from_tag(tag: &str) -> Option<Self> {
        Self::from_tags([tag])
    }

    /// The first language a list of tags (the browser's preference order) asks for.
    pub fn from_tags<'a>(tags: impl IntoIterator<Item = &'a str>) -> Option<Self> {
        let picked = pick_language(&Self::ALL.map(Self::code), tags)?;
        Self::ALL.into_iter().find(|lang| lang.code() == picked)
    }

    /// The other language, for a button that toggles between the two.
    pub const fn next(self) -> Self {
        match self {
            Self::En => Self::Es,
            Self::Es => Self::En,
        }
    }
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Makes `lang` the language every text is looked up in.
pub fn set_language(lang: Lang) {
    CURRENT.store(lang as u8, Ordering::Relaxed);
}

/// The language texts are looked up in now.
pub fn language() -> Lang {
    match CURRENT.load(Ordering::Relaxed) {
        1 => Lang::Es,
        _ => Lang::En,
    }
}

/// The text of `key` in `lang`, or in English when it is missing there.
pub fn tr_in(lang: Lang, key: &str) -> String {
    TEXTS.find(lang.code(), key).unwrap_or(key).to_owned()
}

/// The text of `key` in the current language.
pub fn tr(key: &str) -> String {
    tr_in(language(), key)
}

/// Like [`tr`], with each `%{name}` of the text replaced by its value.
pub fn tr_with(key: &str, values: &[(&str, &str)]) -> String {
    fill(&tr(key), values)
}

/// The text of `key` when the catalogs have it, else `fallback`.
pub fn tr_or(key: &str, fallback: &str) -> String {
    let text = tr(key);
    if text == key {
        fallback.to_owned()
    } else {
        text
    }
}

#[cfg(test)]
#[path = "lang.test.rs"]
mod tests;
