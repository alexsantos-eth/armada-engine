use super::*;

#[test]
fn notes_sound_one_after_another_in_order() {
    let mut arpeggio = Arpeggio::default();
    arpeggio.queue(2, &[4, 7, 12], 32);
    assert!(arpeggio.advance(STEP_MS * 0.5).is_empty());
    assert_eq!(arpeggio.advance(STEP_MS * 0.6), vec![6]);
    assert_eq!(arpeggio.advance(STEP_MS), vec![9]);
    assert_eq!(arpeggio.advance(STEP_MS), vec![14]);
    assert!(arpeggio.advance(STEP_MS * 10.0).is_empty());
}

#[test]
fn a_long_frame_releases_every_note_due() {
    let mut arpeggio = Arpeggio::default();
    arpeggio.queue(0, &[4, 7], 32);
    assert_eq!(arpeggio.advance(STEP_MS * 5.0), vec![4, 7]);
}

#[test]
fn notes_stay_under_the_highest_copy() {
    let mut arpeggio = Arpeggio::default();
    arpeggio.queue(30, &[4], 32);
    assert_eq!(arpeggio.advance(STEP_MS), vec![32]);
}
