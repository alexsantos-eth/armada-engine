use super::*;

#[test]
fn the_flag_picks_the_language() {
    assert_eq!(native_choice(["iso-core", "--lang=en"]), Some(Lang::En));
    assert_eq!(native_choice(["iso-core", "--lang=es"]), Some(Lang::Es));
}

#[test]
fn nothing_known_asks_for_nothing() {
    assert_eq!(native_choice(["iso-core", "--lang=fr"]), None);
    assert_eq!(native_choice(["iso-core"]), None);
}

#[test]
fn the_browser_list_is_read_in_order() {
    assert_eq!(browser_choice("es-AR,es,en"), Some(Lang::Es));
    assert_eq!(browser_choice("de,en-GB"), Some(Lang::En));
    assert_eq!(browser_choice(""), None);
}

#[test]
fn spanish_is_the_default() {
    assert_eq!(i18n::DEFAULT, Lang::Es);
}
