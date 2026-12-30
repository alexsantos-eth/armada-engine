use std::cell::RefCell;

use macroquad::prelude::{KeyCode, get_last_key_pressed, is_key_down, is_key_pressed};

use super::action::Action;
use super::bindings::Bindings;
use super::button::Button;

/// The file next to the save the bindings live in.
const FILE: &str = "iso_controls.json";

thread_local! {
    /// The bindings of this run.
    static CURRENT: RefCell<Bindings> = RefCell::new(Bindings::default());
}

/// Whether `button` is held down now.
fn button_down(button: Button) -> bool {
    let Button::Key(key) = button;
    is_key_down(key)
}

/// Whether `button` went down this frame.
fn button_pressed(button: Button) -> bool {
    let Button::Key(key) = button;
    is_key_pressed(key)
}

/// Whether the player holds down what asks for `action`.
pub(crate) fn down(action: Action) -> bool {
    CURRENT.with_borrow(|bindings| bindings.any(action, button_down))
}

/// Whether the player pressed what asks for `action` this frame.
pub(crate) fn pressed(action: Action) -> bool {
    CURRENT.with_borrow(|bindings| bindings.any(action, button_pressed))
}

/// Whether the player pressed anything at all this frame.
pub(crate) fn any_pressed() -> bool {
    get_last_key_pressed().is_some()
}

/// The control key of the fixed Ctrl+S that is down, unless the player gave that key something else to do.
fn control_down(bindings: &Bindings, is: impl Fn(Button) -> bool) -> bool {
    [KeyCode::LeftControl, KeyCode::RightControl]
        .into_iter()
        .map(Button::Key)
        .any(|button| !bindings.holds(button) && is(button))
}

/// Whether the player asked to save this frame, with the mapped button or with Ctrl+S.
pub(crate) fn saves() -> bool {
    pressed(Action::Save)
        || (is_key_pressed(KeyCode::S)
            && CURRENT.with_borrow(|bindings| control_down(bindings, button_down)))
}

/// What is printed on the main button of `action`; nothing when it has none.
pub(crate) fn label(action: Action) -> String {
    let buttons = CURRENT.with_borrow(|bindings| bindings.buttons(action));
    buttons
        .into_iter()
        .flatten()
        .next()
        .map(Button::label)
        .unwrap_or_default()
}

/// A copy of the bindings of this run.
pub(crate) fn current() -> Bindings {
    CURRENT.with_borrow(Clone::clone)
}

/// Makes the bindings the player saved the ones of this run, if there are any.
pub(crate) fn load() {
    if let Some(saved) = crate::save::load_note(FILE).and_then(|text| Bindings::from_json(&text)) {
        CURRENT.set(saved);
    }
}

/// Makes `bindings` the ones of this run and saves them.
pub(super) fn store(bindings: Bindings) {
    crate::save::store_note(FILE, &bindings.to_json());
    CURRENT.set(bindings);
}

#[cfg(test)]
#[path = "live.test.rs"]
mod tests;
