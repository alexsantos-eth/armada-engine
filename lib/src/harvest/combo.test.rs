use super::*;

#[test]
fn consecutive_pickups_climb_the_ladder() {
    let mut combo = PickupCombo::default();
    let steps: Vec<i32> = (0..4).map(|_| combo.pick()).collect();
    assert_eq!(steps, vec![0, 2, 4, 5]);
}

#[test]
fn a_pause_starts_the_climb_over() {
    let mut combo = PickupCombo::default();
    combo.pick();
    combo.pick();
    combo.advance(COMBO_WINDOW_MS - 1.0);
    assert_eq!(combo.pick(), 4);
    combo.advance(COMBO_WINDOW_MS + 1.0);
    assert_eq!(combo.pick(), 0);
}

#[test]
fn the_top_of_the_ladder_is_held() {
    let mut combo = PickupCombo::default();
    let last = (0..30).map(|_| combo.pick()).last();
    assert_eq!(last, Some(16));
}
