//! Tests for the space loop's draw-call budget.

use super::*;

#[test]
fn a_space_draw_call_holds_three_indices_per_vertex() {
    assert_eq!(DRAW_INDICES, DRAW_VERTICES * 3);
}
