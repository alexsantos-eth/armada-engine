use super::*;

#[test]
fn tags_pick_our_languages() {
    assert_eq!(Lang::from_tag("es-MX"), Some(Lang::Es));
    assert_eq!(Lang::from_tag("en_US.UTF-8"), Some(Lang::En));
    assert_eq!(Lang::from_tag("ES"), Some(Lang::Es));
    assert_eq!(Lang::from_tag("fr-FR"), None);
    assert_eq!(Lang::from_tag(""), None);
}

#[test]
fn the_first_known_tag_wins() {
    assert_eq!(Lang::from_tags(["fr", "es-AR", "en"]), Some(Lang::Es));
    assert_eq!(Lang::from_tags(["fr", "de"]), None);
}

#[test]
fn texts_follow_the_language() {
    assert_eq!(tr_in(Lang::Es, "shop.sold"), "Vendiste %{name}");
    assert_eq!(tr_in(Lang::En, "shop.sold"), "Sold %{name}");
    assert_eq!(tr_in(Lang::Es, "no.such.key"), "no.such.key");
    assert_eq!(tr_or("no.such.key", "fallback"), "fallback");
}

#[test]
fn values_fill_the_blanks() {
    assert_eq!(
        tr_with("shop.sold", &[("name", "Yorch")]),
        tr("shop.sold").replace("%{name}", "Yorch")
    );
}

#[test]
fn every_language_has_the_same_texts_with_the_same_blanks() {
    assert_eq!(TEXTS.gaps(), []);
}

#[test]
fn every_item_and_tool_is_named_in_every_language() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../../data/items.json")).expect("items are JSON");
    let ids: Vec<&str> = ["items", "tools"]
        .iter()
        .flat_map(|list| data[list].as_array().into_iter().flatten())
        .filter_map(|entry| entry["id"].as_str())
        .collect();
    assert!(ids.len() > 10);
    for id in ids {
        for lang in Lang::ALL {
            let key = format!("item.{id}");
            assert_ne!(tr_in(lang, &key), key, "{id} has no {} name", lang.code());
        }
    }
}
