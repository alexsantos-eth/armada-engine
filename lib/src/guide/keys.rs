use iso::guide::Lesson;
use iso_engine::guide::KeyGesture;

use crate::controls::Action;

/// The keys that walk up, left, down and right.
const WALKS: [Action; 4] = [
    Action::MoveUp,
    Action::MoveLeft,
    Action::MoveDown,
    Action::MoveRight,
];

/// The action `lesson` teaches with a key; `None` for the ones that take several or the mouse.
pub(crate) const fn action_of(lesson: Lesson) -> Option<Action> {
    Some(match lesson {
        Lesson::Walk | Lesson::Look | Lesson::Upgrades => return None,
        Lesson::Run => Action::Run,
        Lesson::Jump | Lesson::AirJump => Action::Jump,
        Lesson::Harvest | Lesson::Trade | Lesson::Place => Action::Gather,
        Lesson::Owned => Action::Turn,
        Lesson::Map => Action::Map,
        Lesson::Clock => Action::Clock,
        Lesson::Pack => Action::Pack,
        Lesson::Builds => Action::Builds,
    })
}

/// How the keys show `lesson`, if they can.
pub(crate) const fn keys_of(lesson: Lesson) -> Option<KeyGesture<Action>> {
    Some(match lesson {
        Lesson::Look => KeyGesture::Look,
        Lesson::Walk => KeyGesture::Walk(WALKS),
        Lesson::Run => KeyGesture::Run {
            walk: WALKS,
            run: Action::Run,
        },
        _ => {
            let Some(action) = action_of(lesson) else {
                return None;
            };
            match lesson {
                Lesson::AirJump => KeyGesture::Twice(action),
                Lesson::Harvest => KeyGesture::Hold(action),
                _ => KeyGesture::Tap(action),
            }
        }
    })
}

/// Whether the player has any key to do what `lesson` teaches; `label` tells what is printed on each.
pub(crate) fn has_keys(lesson: Lesson, label: impl Fn(Action) -> String) -> bool {
    match action_of(lesson) {
        Some(action) => !label(action).is_empty(),
        None => keys_of(lesson).is_none_or(|gesture| gesture.has_keys(label)),
    }
}

#[cfg(test)]
#[path = "keys.test.rs"]
mod tests;
