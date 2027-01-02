use std::cell::RefCell;

use iso::player::physics::ScreenDirections;
use macroquad::prelude::{KeyCode, get_last_key_pressed};

use super::action::{Action, Bindings};
use super::button::label_of;

/// The file next to the save the bindings live in.
const FILE: &str = "iso_controls.json";

thread_local! {
    /// The bindings of this run.
    static CURRENT: RefCell<Bindings> = RefCell::new(Bindings::default());
}

/// Whether the player holds down what asks for `action`.
pub(crate) fn down(action: Action) -> bool {
    CURRENT.with_borrow(|bindings| bindings.down(action))
}

/// Where the player walks with the keys.
pub(crate) fn directions() -> ScreenDirections {
    CURRENT.with_borrow(|bindings| {
        bindings.directions([
            Action::MoveUp,
            Action::MoveDown,
            Action::MoveLeft,
            Action::MoveRight,
        ])
    })
}

/// Whether the player pressed what asks for `action` this frame.
pub(crate) fn pressed(action: Action) -> bool {
    CURRENT.with_borrow(|bindings| bindings.pressed(action))
}

/// Whether the player pressed anything at all this frame.
pub(crate) fn any_pressed() -> bool {
    get_last_key_pressed().is_some()
}

/// Whether the player asked to save this frame, with the mapped button or with Ctrl+S.
pub(crate) fn saves() -> bool {
    CURRENT.with_borrow(|bindings| bindings.pressed(Action::Save) || bindings.shortcut(KeyCode::S))
}

/// What is printed on the main button of `action`; nothing when it has none.
pub(crate) fn label(action: Action) -> String {
    let buttons = CURRENT.with_borrow(|bindings| bindings.buttons(action));
    buttons
        .into_iter()
        .flatten()
        .next()
        .map(label_of)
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
