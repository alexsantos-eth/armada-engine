use std::collections::HashSet;

use iso_engine::input::{BINDABLE_KEYS, Button};
use macroquad::prelude::KeyCode;

use super::label_of;

#[test]
fn every_key_has_a_label_of_its_own_in_the_catalogue() {
    let mut labels = HashSet::new();
    for key in BINDABLE_KEYS.into_iter().chain([KeyCode::Escape]) {
        let label = label_of(Button::Key(key));
        assert!(!label.contains("controls.key"), "{key:?} has no name");
        assert!(labels.insert(label), "{key:?} reads like another key");
    }
}
