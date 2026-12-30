use iso::guide::LESSONS;

use super::*;

const SCREEN: (f32, f32) = (1200.0, 760.0);

/// The place of the keys at the foot of the screen, or beside `beside`.
fn place(beside: Option<Rect>) -> Place {
    Place {
        foot: (SCREEN.0 / 2.0, SCREEN.1 - 100.0),
        beside,
        width: SCREEN.0,
    }
}

/// What is printed on the main key of `action` by default.
fn label(action: Action) -> String {
    action.defaults()[0]
        .map(|key| key.label())
        .unwrap_or_default()
}

/// What is shown of `lesson` at `ms` to who presses nothing.
fn shown(lesson: Lesson, ms: f64) -> KeysShow {
    keys_show(lesson, ms, place(None), label, |_| false)
}

#[test]
fn every_lesson_plays_inside_the_screen() {
    for lesson in LESSONS {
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
    let show = keys_show(Lesson::Walk, 100.0, place(None), label, |action| {
        action == Action::MoveRight
    });
    let pressed: Vec<bool> = show.caps.iter().map(|cap| cap.pressed).collect();
    assert_eq!(pressed, [false, false, false, true]);
}

#[test]
fn a_key_stands_beside_its_button_towards_the_middle() {
    let key =
        |button| keys_show(Lesson::Map, 0.0, place(Some(button)), label, |_| false).caps[0].rect;
    let right = Rect::new(1130.0, 100.0, 56.0, 56.0);
    let left = Rect::new(14.0, 14.0, 56.0, 56.0);
    assert!(key(right).right() < right.x);
    assert!(key(left).x > left.right());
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
