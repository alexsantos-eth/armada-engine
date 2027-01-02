use super::*;

#[test]
fn they_are_declared_in_the_order_they_are_taught() {
    assert!(LESSONS.is_sorted());
    assert_eq!(Lessons::none().next(|_| true), Some(Lesson::Walk));
}

#[test]
fn they_are_saved_by_name() {
    let lessons: Lessons = [Lesson::Pack, Lesson::AirJump].into_iter().collect();
    let saved = serde_json::to_value(&lessons).unwrap();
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
