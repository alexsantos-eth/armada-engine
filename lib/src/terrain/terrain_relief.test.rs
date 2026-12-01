use super::{LIP_STRENGTH, lip_coverage};

#[test]
fn lip_needs_a_drop_behind_the_tile() {
    assert_eq!(lip_coverage(1.0, 0), 0.0);
    assert_eq!(lip_coverage(1.0, -1), 0.0);
}

#[test]
fn lip_hugs_the_far_edge_of_a_drop() {
    assert_eq!(lip_coverage(0.5, 1), 0.0);
    assert!((lip_coverage(1.0, 1) - LIP_STRENGTH).abs() < 1e-6);
}

#[test]
fn lip_grows_towards_the_edge() {
    assert!(lip_coverage(0.95, 1) > lip_coverage(0.9, 1));
}
