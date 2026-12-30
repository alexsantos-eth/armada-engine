use std::collections::HashSet;

use macroquad::prelude::KeyCode;

use super::{Button, KEYS};

#[test]
fn every_key_is_read_back_from_its_id() {
    for key in KEYS {
        let button = Button::of_key(key).expect("it can be mapped");
        assert_eq!(Button::from_id(&button.id()), Some(button));
    }
    assert_eq!(Button::from_id("Nonsense"), None);
}

#[test]
fn every_key_has_a_label_of_its_own_in_the_catalogue() {
    let mut labels = HashSet::new();
    for key in KEYS {
        let label = Button::Key(key).label();
        assert!(!label.contains("controls.key"), "{key:?} has no name");
        assert!(labels.insert(label), "{key:?} reads like another key");
    }
}

#[test]
fn letters_and_numbers_read_as_they_are_printed() {
    assert_eq!(Button::Key(KeyCode::E).label(), "E");
    assert_eq!(Button::Key(KeyCode::Key4).label(), "4");
    assert_eq!(Button::Key(KeyCode::Kp4).label(), "Num 4");
    assert_eq!(Button::Key(KeyCode::F5).label(), "F5");
}

#[test]
fn the_keys_the_settings_need_cannot_be_taken() {
    for key in [KeyCode::Escape, KeyCode::Backspace, KeyCode::Unknown] {
        assert_eq!(Button::of_key(key), None);
    }
}
