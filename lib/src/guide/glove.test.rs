use super::*;

const PHONE: (f32, f32) = (390.0, 844.0);
const LYING: (f32, f32) = (844.0, 390.0);

/// A screen of `size` nobody touches.
fn idle(size: (f32, f32)) -> Stage {
    Stage { size, finger: None }
}

/// What `gesture` shows on `stage` over four seconds.
fn played(gesture: Gesture, stage: Stage) -> Vec<GloveShow> {
    (0..80)
        .filter_map(|n| glove_show(gesture, f64::from(n) * 50.0, stage))
        .collect()
}

#[test]
fn every_gesture_lands_and_lifts_inside_the_screen() {
    let button = Rect::new(320.0, 20.0, 60.0, 60.0);
    for size in [PHONE, LYING] {
        for gesture in [
            Gesture::Drag { run: false },
            Gesture::Drag { run: true },
            Gesture::Second { twice: false },
            Gesture::Second { twice: true },
            Gesture::Hold,
            Gesture::Look,
            Gesture::Tap(button),
            Gesture::Keep(button),
        ] {
            let shows = played(gesture, idle(size));
            let first = |show: &GloveShow| show.hands[0].press;
            assert!(shows.iter().any(|show| first(show) > 0.95), "{gesture:?}");
            assert!(shows.iter().any(|show| first(show) < 0.05), "{gesture:?}");
            assert!(shows.iter().any(|show| !show.rings.is_empty()));
            for hand in shows.iter().flat_map(|show| &show.hands) {
                assert!((0.0..=size.0).contains(&hand.at.0), "{gesture:?} {hand:?}");
                assert!((0.0..=size.1).contains(&hand.at.1), "{gesture:?} {hand:?}");
            }
        }
    }
}

#[test]
fn only_running_pushes_the_stick_to_its_rim() {
    let runs = |run| {
        played(Gesture::Drag { run }, idle(PHONE))
            .iter()
            .any(|show| show.stick.is_some_and(|stick| stick.run))
    };
    assert!(runs(true) && !runs(false));
}

#[test]
fn it_steps_aside_for_the_finger_of_who_already_does_it() {
    let held = |x| Stage {
        size: PHONE,
        finger: Some((x, 600.0)),
    };
    assert_eq!(glove_show(Gesture::Hold, 500.0, held(300.0)), None);
    assert_eq!(glove_show(Gesture::Look, 500.0, held(300.0)), None);
    let jump = |stage| glove_show(Gesture::Second { twice: false }, 500.0, stage).unwrap();
    assert_eq!(jump(idle(PHONE)).hands.len(), 2);
    let right = jump(held(300.0));
    assert!(right.hands.len() == 1 && right.stick.is_none());
    assert!(right.hands[0].at.0 < 195.0);
    assert!(jump(held(60.0)).hands[0].at.0 > 195.0);
}

#[test]
fn a_double_tap_lands_twice() {
    let shows: Vec<f32> = (0..173)
        .filter_map(|n| {
            let t = f64::from(n) * 10.0;
            glove_show(Gesture::Second { twice: true }, t, idle(PHONE))
        })
        .map(|show| show.hands[0].press)
        .collect();
    let lands = shows.windows(2).filter(|two| two[0] <= 0.5 && two[1] > 0.5);
    assert_eq!(lands.count(), 2);
}

#[test]
fn the_hand_that_taps_a_corner_comes_from_inside() {
    let corner = |x| {
        let button = Rect::new(x, 20.0, 60.0, 60.0);
        glove_show(Gesture::Tap(button), 300.0, idle(PHONE)).unwrap()
    };
    assert!(corner(320.0).hands[0].left);
    assert!(!corner(12.0).hands[0].left && !corner(12.0).hands[0].above);
    let foot = Gesture::Tap(Rect::new(300.0, 750.0, 80.0, 80.0));
    assert!(glove_show(foot, 300.0, idle(PHONE)).unwrap().hands[0].above);
}

#[test]
fn a_button_that_is_kept_down_stays_down_longer_than_a_tapped_one() {
    let button = Rect::new(100.0, 100.0, 60.0, 60.0);
    let down = |gesture| {
        (0..100)
            .filter_map(|n| glove_show(gesture, f64::from(n) * 13.0, idle(PHONE)))
            .filter(|show| show.hands[0].press > 0.95)
            .count()
    };
    assert!(down(Gesture::Keep(button)) > 2 * down(Gesture::Tap(button)));
}
