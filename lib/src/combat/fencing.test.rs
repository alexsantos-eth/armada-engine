//! Tests for the gates that open for the player.

use super::*;

#[test]
fn a_gate_opens_up_close_and_does_not_flutter_at_the_edge() {
    assert!(swings_open(1.0, false));
    assert!(!swings_open(1.7, false));
    assert!(swings_open(1.7, true), "it stays open until they are away");
    assert!(!swings_open(2.0, true));
}
