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

fn flatten(prefix: &str, value: &serde_json::Value, into: &mut Vec<(String, String)>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, inner) in map {
                let path = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten(&path, inner, into);
            }
        }
        serde_json::Value::String(text) => into.push((prefix.to_owned(), text.clone())),
        other => panic!("{prefix} is not a text: {other}"),
    }
}

fn catalog(source: &str) -> Vec<(String, String)> {
    let mut texts = Vec::new();
    flatten(
        "",
        &serde_json::from_str(source).expect("a catalog is JSON"),
        &mut texts,
    );
    texts.sort();
    texts
}

fn blanks(text: &str) -> Vec<&str> {
    let mut found: Vec<&str> = text
        .split("%{")
        .skip(1)
        .filter_map(|rest| rest.split('}').next())
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn every_language_has_the_same_texts_with_the_same_blanks() {
    let english = catalog(include_str!("../../../../data/locales/en.json"));
    let spanish = catalog(include_str!("../../../../data/locales/es.json"));
    let keys =
        |texts: &[(String, String)]| texts.iter().map(|(key, _)| key.clone()).collect::<Vec<_>>();
    assert_eq!(keys(&english), keys(&spanish));
    for ((key, en), (_, es)) in english.iter().zip(&spanish) {
        assert!(
            !en.trim().is_empty() && !es.trim().is_empty(),
            "{key} is empty"
        );
        assert_eq!(blanks(en), blanks(es), "{key} fills different blanks");
    }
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
