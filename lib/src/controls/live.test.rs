use macroquad::prelude::KeyCode;

use super::{CURRENT, control_down, current, label};
use crate::controls::bindings::Bindings;
use crate::controls::{Action, Button};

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

#[test]
fn control_saves_only_while_it_does_nothing_else() {
    let left = Button::Key(KeyCode::LeftControl);
    let mut bindings = Bindings::default();
    assert!(control_down(&bindings, |button| button == left));
    bindings.bind(Action::Run, 0, left);
    assert!(!control_down(&bindings, |button| button == left));
    assert!(!control_down(&bindings, |_| false));
}
