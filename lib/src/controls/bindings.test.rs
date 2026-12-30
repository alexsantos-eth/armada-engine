use macroquad::prelude::KeyCode;

use super::Bindings;
use crate::controls::{Action, Button};

/// The button of a key.
const fn key(code: KeyCode) -> Button {
    Button::Key(code)
}

#[test]
fn the_game_opens_with_the_keys_it_always_had() {
    let bindings = Bindings::default();
    let asks = |action, code| bindings.any(action, |button| button == key(code));
    assert!(asks(Action::MoveUp, KeyCode::W) && asks(Action::MoveUp, KeyCode::Up));
    assert!(asks(Action::Run, KeyCode::LeftShift) && asks(Action::Run, KeyCode::RightShift));
    assert!(asks(Action::Jump, KeyCode::Space));
    assert!(asks(Action::Gather, KeyCode::E));
    assert!(asks(Action::Back, KeyCode::Escape));
    assert!(!asks(Action::Gather, KeyCode::Space));
}

#[test]
fn a_free_key_replaces_the_one_that_was_there() {
    let mut bindings = Bindings::default();
    bindings.bind(Action::Gather, 0, key(KeyCode::F));
    assert_eq!(
        bindings.buttons(Action::Gather),
        [Some(key(KeyCode::F)), None]
    );
    assert!(!bindings.holds(key(KeyCode::E)));
}

#[test]
fn a_key_that_was_taken_is_swapped() {
    let mut bindings = Bindings::default();
    bindings.bind(Action::Gather, 0, key(KeyCode::M));
    assert_eq!(bindings.buttons(Action::Gather)[0], Some(key(KeyCode::M)));
    assert_eq!(bindings.buttons(Action::Map)[0], Some(key(KeyCode::E)));
    bindings.bind(Action::MoveUp, 0, key(KeyCode::Up));
    assert_eq!(
        bindings.buttons(Action::MoveUp),
        [Some(key(KeyCode::Up)), Some(key(KeyCode::W))]
    );
    let same = bindings.clone();
    bindings.bind(Action::MoveUp, 0, key(KeyCode::Up));
    assert_eq!(bindings, same);
}

#[test]
fn a_fixed_action_gives_way_to_a_listed_one() {
    let mut bindings = Bindings::default();
    assert_eq!(
        bindings.buttons(Action::Pick(0))[0],
        Some(key(KeyCode::Key1))
    );
    bindings.bind(Action::Jump, 1, key(KeyCode::Key1));
    assert_eq!(bindings.buttons(Action::Pick(0)), [None, None]);
    bindings.clear(Action::Jump, 1);
    assert_eq!(
        bindings.buttons(Action::Pick(0))[0],
        Some(key(KeyCode::Key1))
    );
    let same = bindings.clone();
    bindings.bind(Action::Back, 0, key(KeyCode::Q));
    bindings.clear(Action::Back, 0);
    assert_eq!(bindings, same);
}

#[test]
fn what_is_saved_is_read_back() {
    let mut bindings = Bindings::default();
    bindings.bind(Action::Jump, 1, key(KeyCode::Kp0));
    bindings.clear(Action::MoveUp, 1);
    assert_eq!(Bindings::from_json(&bindings.to_json()), Some(bindings));
}

#[test]
fn a_file_that_makes_no_sense_is_left_alone() {
    assert_eq!(Bindings::from_json("nonsense"), None);
    assert_eq!(Bindings::from_json(r#"{"schemaVersion":9}"#), None);
}

#[test]
fn what_a_file_lacks_opens_by_default_without_repeating_a_key() {
    let text = r#"{"schemaVersion":1,"keyboard":{
        "jump":["M","Nonsense"],"gather":["M","F"],"unknown":["Q",null]}}"#;
    let bindings = Bindings::from_json(text).expect("it is read");
    assert_eq!(
        bindings.buttons(Action::Jump),
        [Some(key(KeyCode::M)), None]
    );
    assert_eq!(
        bindings.buttons(Action::Gather),
        [None, Some(key(KeyCode::F))]
    );
    assert_eq!(bindings.buttons(Action::Map), [None, None]);
    assert_eq!(bindings.buttons(Action::Clock)[0], Some(key(KeyCode::C)));
}
