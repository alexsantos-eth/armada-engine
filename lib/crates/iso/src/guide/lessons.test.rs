use super::*;

#[test]
fn they_are_taught_in_order_as_they_can_be() {
    let mut lessons = Lessons::NONE;
    assert_eq!(lessons.next(|_| true), Some(Lesson::Walk));
    assert_eq!(
        lessons.next(|lesson| lesson > Lesson::Clock),
        Some(Lesson::Pack)
    );
    for lesson in LESSONS {
        assert_eq!(lessons.next(|_| true), Some(lesson));
        assert!(lessons.learn(lesson));
        assert!(!lessons.learn(lesson));
    }
    assert_eq!(lessons, Lessons::ALL);
    assert_eq!(lessons.next(|_| true), None);
}

#[test]
fn one_can_be_taught_again() {
    let lessons = Lessons::ALL.without(Lesson::Jump);
    assert!(!lessons.knows(Lesson::Jump));
    assert_eq!(lessons.next(|_| true), Some(Lesson::Jump));
}

#[test]
fn they_are_saved_by_name() {
    let mut lessons = Lessons::NONE;
    lessons.learn(Lesson::Pack);
    lessons.learn(Lesson::AirJump);
    let saved = serde_json::to_value(lessons).unwrap();
    assert_eq!(saved, serde_json::json!(["air_jump", "pack"]));
    assert_eq!(serde_json::from_value::<Lessons>(saved).unwrap(), lessons);
}

#[test]
fn every_lesson_has_its_text_in_both_languages() {
    for lesson in LESSONS {
        for device in ["touch", "keys"] {
            let key = format!("guide.{device}.{}", lesson.key());
            assert_ne!(crate::i18n::tr(&key), key);
        }
    }
}
