use std::collections::HashSet;

use iso_engine::input::{Action as _, Button};
use macroquad::prelude::KeyCode;

use super::{Action, Bindings, LISTED};

#[test]
fn every_listed_action_has_its_own_id_a_name_and_a_key() {
    let mut ids = HashSet::new();
    for action in LISTED {
        let id = action.id().expect("a listed action is saved");
        assert!(ids.insert(id), "{id} is repeated");
        for lang in [iso::i18n::Lang::En, iso::i18n::Lang::Es] {
            let key = format!("controls.action.{id}");
            assert_ne!(iso::i18n::tr_in(lang, &key), key);
        }
        assert!(action.defaults()[0].is_some());
    }
}

#[test]
fn no_two_listed_actions_open_with_the_same_key() {
    let mut keys = HashSet::new();
    for button in LISTED.into_iter().flat_map(Action::defaults).flatten() {
        assert!(keys.insert(button), "{button:?} is repeated");
    }
}

#[test]
fn a_number_picks_the_card_at_its_place() {
    let first = Some(Button::Key(KeyCode::Key1));
    assert_eq!(Action::Pick(0).defaults(), [first, None]);
    assert_eq!(Action::Tool(0).defaults(), [first, None]);
    assert_eq!(Action::Pick(9).defaults(), [None, None]);
    assert_eq!(Action::Pick(0).id(), None);
    assert_eq!(Action::Pick(0).name(), "");
}

#[test]
fn the_game_opens_with_the_keys_it_always_had() {
    let bindings = Bindings::default();
    let asks = |action, code| bindings.any(action, |button| button == Button::Key(code));
    assert!(asks(Action::MoveUp, KeyCode::W) && asks(Action::MoveUp, KeyCode::Up));
    assert!(asks(Action::Run, KeyCode::LeftShift) && asks(Action::Run, KeyCode::RightShift));
    assert!(asks(Action::Jump, KeyCode::Space));
    assert!(asks(Action::Gather, KeyCode::E));
    assert!(asks(Action::Back, KeyCode::Escape));
    assert!(!asks(Action::Gather, KeyCode::Space));
}

#[test]
fn what_players_saved_before_the_engine_read_it_still_opens() {
    let text = r#"{"schemaVersion":1,"keyboard":{"jump":["Space","Kp0"],"gather":["F",null],"map":[null,null]}}"#;
    let bindings = Bindings::from_json(text).expect("it is read");
    let keys = |action| {
        bindings
            .buttons(action)
            .map(|button| button.map(Button::id).unwrap_or_default())
    };
    assert_eq!(keys(Action::Jump), ["Space", "Kp0"]);
    assert_eq!(keys(Action::Gather), ["F", ""]);
    assert_eq!(keys(Action::Map), ["", ""]);
    assert_eq!(keys(Action::MoveUp), ["W", "Up"]);
}
