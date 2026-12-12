use super::*;

fn vars(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
    move |name| {
        pairs
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
    }
}

#[test]
fn the_flag_beats_the_system() {
    let picked = native_choice(["iso-core", "--lang=es"], vars(&[("LANG", "en_US.UTF-8")]));
    assert_eq!(picked, Some(Lang::Es));
}

#[test]
fn the_system_variables_are_read_strongest_first() {
    let picked = native_choice(
        ["iso-core"],
        vars(&[("LANG", "en_US.UTF-8"), ("LC_ALL", "es_ES.UTF-8")]),
    );
    assert_eq!(picked, Some(Lang::Es));
    assert_eq!(
        native_choice(["iso-core"], vars(&[("LC_ALL", "C"), ("LANG", "es_MX")])),
        Some(Lang::Es)
    );
}

#[test]
fn nothing_known_asks_for_nothing() {
    assert_eq!(
        native_choice(["iso-core", "--lang=fr"], vars(&[("LANG", "fr_FR")])),
        None
    );
    assert_eq!(native_choice(["iso-core"], vars(&[])), None);
}

#[test]
fn the_browser_list_is_read_in_order() {
    assert_eq!(browser_choice("es-AR,es,en"), Some(Lang::Es));
    assert_eq!(browser_choice("de,en-GB"), Some(Lang::En));
    assert_eq!(browser_choice(""), None);
}
