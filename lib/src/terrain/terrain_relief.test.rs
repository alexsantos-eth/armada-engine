use super::{CONTACT_STRENGTH, LIP_STRENGTH, contact_coverage, lip_coverage};

#[test]
fn contact_shadow_needs_a_taller_neighbour() {
    assert_eq!(contact_coverage(0.6, 0, 0.5), 0.0);
    assert_eq!(contact_coverage(0.6, -1, 0.5), 0.0);
}

#[test]
fn contact_shadow_starts_where_the_ground_reappears() {
    let at_edge = contact_coverage(0.5, 1, 0.5);
    assert!((at_edge - CONTACT_STRENGTH).abs() < 1e-6);
    assert!(contact_coverage(0.8, 1, 0.5) < at_edge);
    assert!(contact_coverage(1.0, 1, 0.5) < 0.01);
}

#[test]
fn contact_shadow_fades_with_distance() {
    assert!(contact_coverage(0.6, 1, 0.5) > contact_coverage(0.9, 1, 0.5));
}

#[test]
fn lip_hugs_the_far_edge_of_a_drop() {
    assert_eq!(lip_coverage(0.5, 1), 0.0);
    assert!((lip_coverage(1.0, 1) - LIP_STRENGTH).abs() < 1e-6);
    assert_eq!(lip_coverage(1.0, 0), 0.0);
}
