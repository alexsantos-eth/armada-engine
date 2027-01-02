use iso::guide::LESSONS;
use iso_engine::input::Action as _;

use super::*;

/// What is printed on the main key of `action` by default.
fn label(action: Action) -> String {
    action.defaults()[0]
        .map(crate::controls::label_of)
        .unwrap_or_default()
}

#[test]
fn every_lesson_but_the_upgrades_is_shown_with_keys() {
    for lesson in LESSONS {
        let shown = keys_of(lesson).is_some();
        assert_eq!(shown, lesson != Lesson::Upgrades, "{lesson:?}");
    }
    assert_eq!(
        keys_of(Lesson::AirJump),
        Some(KeyGesture::Twice(Action::Jump))
    );
    assert_eq!(
        keys_of(Lesson::Harvest),
        Some(KeyGesture::Hold(Action::Gather))
    );
}

#[test]
fn what_has_no_key_is_not_taught() {
    assert!(LESSONS.into_iter().all(|lesson| has_keys(lesson, label)));
    let none = |_| String::new();
    assert!(!has_keys(Lesson::Map, none));
    assert!(!has_keys(Lesson::Walk, none));
    assert!(has_keys(Lesson::Look, none));
}
