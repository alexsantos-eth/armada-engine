use super::*;

#[test]
fn the_finger_goes_down_through_every_cell() {
    assert_eq!(cell_of(0.0), (0, 0));
    assert_eq!(cell_of(0.43), (3, 0));
    assert_eq!(cell_of(1.0), (3, 1));
    assert_eq!(cell_of(7.0), (3, 1));
}

#[test]
fn a_left_hand_is_the_mirror_of_a_right_one() {
    let hand = |left| Hand {
        at: (200.0, 300.0),
        press: 1.0,
        left,
        above: false,
    };
    let (right, left) = (
        hand_rect(&hand(false), 100.0),
        hand_rect(&hand(true), 100.0),
    );
    assert!((right.x - 184.0).abs() < 1e-3 && (left.x - 116.0).abs() < 1e-3);
    assert_eq!(right.y, left.y);
}

#[test]
fn a_hand_from_above_turns_its_cuff_up() {
    let hand = |left, above| Hand {
        at: (0.0, 0.0),
        press: 0.0,
        left,
        above,
    };
    assert_eq!(turn_of(&hand(true, false)), 0.0);
    assert!(turn_of(&hand(true, true)) > 0.0);
    assert!(turn_of(&hand(false, true)) < 0.0);
}
