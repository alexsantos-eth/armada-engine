use super::*;

#[test]
fn a_short_swipe_is_a_click_and_throws_nothing() {
    assert_eq!(throw_of((10.0, 5.0), 600.0), None);
    assert_eq!(throw_of((0.0, 0.0), 600.0), None);
    assert_eq!(throw_of((f32::NAN, 40.0), 600.0), None);
}

#[test]
fn a_swipe_throws_towards_where_it_points_on_the_screen() {
    let right = throw_of((100.0, 0.0), 600.0).expect("a throw");
    assert!(right.dir.x > 0.0 && right.dir.y < 0.0);
    let up = throw_of((0.0, -100.0), 600.0).expect("a throw");
    assert!(up.dir.x > 0.0 && up.dir.y > 0.0);
}

#[test]
fn a_longer_swipe_throws_harder_up_to_full_power() {
    let weak = throw_of((40.0, 0.0), 600.0).expect("a throw");
    let strong = throw_of((200.0, 0.0), 600.0).expect("a throw");
    let huge = throw_of((900.0, 0.0), 600.0).expect("a throw");
    assert!(weak.power < strong.power);
    assert!(weak.power > 0.0);
    assert_eq!(huge.power, 1.0);
}

#[test]
fn the_mouse_throws_on_release_with_the_drag_from_the_press() {
    let mut swipe = MouseSwipe::default();
    assert_eq!(swipe.feed(true, (100.0, 100.0), false), None);
    assert_eq!(swipe.start(), Some((100.0, 100.0)));
    assert_eq!(swipe.feed(true, (160.0, 90.0), false), None);
    assert_eq!(swipe.feed(false, (180.0, 80.0), false), Some((80.0, -20.0)));
    assert_eq!(swipe.start(), None);
    assert_eq!(swipe.feed(false, (180.0, 80.0), false), None);
}

#[test]
fn a_press_on_something_else_never_starts_a_swipe() {
    let mut swipe = MouseSwipe::default();
    assert_eq!(swipe.feed(true, (10.0, 10.0), true), None);
    assert_eq!(swipe.start(), None);
    assert_eq!(swipe.feed(false, (200.0, 10.0), false), None);
}

#[test]
fn holding_the_button_from_before_does_not_start_a_swipe_when_it_is_unblocked() {
    let mut swipe = MouseSwipe::default();
    assert_eq!(swipe.feed(true, (10.0, 10.0), true), None);
    assert_eq!(swipe.feed(true, (50.0, 10.0), false), None);
    assert_eq!(swipe.start(), None);
}
