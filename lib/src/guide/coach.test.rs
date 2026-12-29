use super::*;

#[test]
fn a_gesture_is_learnt_once_it_has_been_kept_up() {
    let mut coach = Coach::default();
    let walks = |lesson| lesson == Lesson::Walk;
    assert!(coach.practise(400.0, walks).is_empty());
    assert!(coach.practise(400.0, |_| false).is_empty());
    assert_eq!(coach.practise(400.0, walks), [Lesson::Walk]);
    let taps = |lesson| lesson == Lesson::Pack;
    assert_eq!(coach.practise(16.0, taps), [Lesson::Pack]);
}

#[test]
fn it_takes_a_breath_between_two_lessons() {
    let mut coach = Coach::default();
    coach.teach(Some(Lesson::Walk), 16.0);
    assert_eq!((coach.lesson, coach.age_ms), (Some(Lesson::Walk), 0.0));
    coach.teach(Some(Lesson::Walk), 16.0);
    assert_eq!(coach.age_ms, 16.0);
    coach.breath_ms = BREATH_MS;
    coach.teach(Some(Lesson::Run), 16.0);
    assert_eq!(coach.lesson, None);
    coach.teach(Some(Lesson::Run), BREATH_MS);
    assert_eq!((coach.lesson, coach.age_ms), (Some(Lesson::Run), 0.0));
}
