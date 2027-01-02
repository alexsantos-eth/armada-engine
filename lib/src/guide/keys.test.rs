use iso::guide::LESSONS;
use iso_engine::input::Action as _;

use super::*;

const SCREEN: (f32, f32) = (1200.0, 760.0);
const FOOT: (f32, f32) = (600.0, 660.0);

/// What is printed on the main key of `action` by default.
fn label(action: Action) -> String {
    action.defaults()[0]
        .map(crate::controls::label_of)
        .unwrap_or_default()
}

/// What is shown of `lesson` at `ms` to who presses nothing.
fn shown(lesson: Lesson, ms: f64) -> KeysShow {
    keys_show(lesson, ms, FOOT, label, |_| false)
}

#[test]
fn every_lesson_plays_inside_the_screen() {
    for lesson in LESSONS
        .into_iter()
        .filter(|lesson| *lesson != Lesson::Upgrades)
    {
        let shows: Vec<KeysShow> = (0..80)
            .map(|n| shown(lesson, f64::from(n) * 50.0))
            .collect();
        let down = |show: &KeysShow| {
            show.caps.iter().any(|cap| cap.pressed)
                || show.mouse.is_some_and(|(_, face)| face != MouseFace::Rest)
        };
        assert!(shows.iter().any(down), "{lesson:?}");
        assert!(!shows.iter().all(down), "{lesson:?}");
        for cap in shows.iter().flat_map(|show| &show.caps) {
            assert!(cap.rect.x >= 0.0 && cap.rect.right() <= SCREEN.0);
            assert!(cap.rect.y >= 0.0 && cap.rect.bottom() <= SCREEN.1);
            assert!(!cap.label.is_empty());
        }
    }
}

#[test]
fn no_key_covers_another() {
    for lesson in [Lesson::Walk, Lesson::Run] {
        let caps = shown(lesson, 0.0).caps;
        for (n, cap) in caps.iter().enumerate() {
            assert!(
                caps[..n]
                    .iter()
                    .all(|other| !other.rect.overlaps(&cap.rect))
            );
        }
    }
    assert_eq!(shown(Lesson::Run, 0.0).caps.len(), 5);
}

#[test]
fn the_keys_follow_the_player_once_they_press_one() {
    let show = keys_show(Lesson::Walk, 100.0, FOOT, label, |action| {
        action == Action::MoveRight
    });
    let pressed: Vec<bool> = show.caps.iter().map(|cap| cap.pressed).collect();
    assert_eq!(pressed, [false, false, false, true]);
}

#[test]
fn a_long_word_takes_a_wider_key_up_to_a_limit() {
    assert_eq!(wide("E"), SIDE);
    assert!(wide("Space") > SIDE);
    assert_eq!(wide("a word that never ends"), WIDEST);
}

#[test]
fn what_has_no_key_is_not_taught() {
    assert!(LESSONS.into_iter().all(|lesson| has_keys(lesson, label)));
    let none = |_| String::new();
    assert!(!has_keys(Lesson::Map, none));
    assert!(!has_keys(Lesson::Walk, none));
    assert!(has_keys(Lesson::Look, none));
}
