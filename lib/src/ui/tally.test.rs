use super::*;

#[test]
fn a_tally_is_its_icon_a_gap_and_its_numbers() {
    assert_eq!(tally_span(30.0), TALLY_ICON + 3.0 + 30.0);
    assert_eq!(tally_span(0.0), TALLY_ICON + 3.0);
}
