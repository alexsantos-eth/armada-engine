use iso_engine::input::Button;
use macroquad::prelude::KeyCode;

use super::{CURRENT, current, label};
use crate::controls::Action;
use crate::controls::action::Bindings;

#[test]
fn a_button_reads_as_the_key_it_is_mapped_to() {
    assert_eq!(label(Action::Gather), "E");
    let mut mapped = Bindings::default();
    mapped.bind(Action::Gather, 0, Button::Key(KeyCode::F));
    CURRENT.set(mapped.clone());
    assert_eq!(current(), mapped);
    assert_eq!(label(Action::Gather), "F");
    mapped.clear(Action::Gather, 0);
    CURRENT.set(mapped);
    assert_eq!(label(Action::Gather), "");
}
