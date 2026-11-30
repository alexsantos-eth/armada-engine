//! Tests for the platform-independent trigonometry.

use super::*;

#[test]
fn it_matches_libm_closely() {
    let mut x = -50.0;
    while x < 50.0 {
        assert!((sin(x) - x.sin()).abs() < 1e-12, "sin({x})");
        assert!((cos(x) - x.cos()).abs() < 1e-12, "cos({x})");
        x += 0.0137;
    }
    for (y, x) in [
        (1.0, 1.0),
        (-1.0, 1.0),
        (1.0, -1.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (3.0, 0.2),
    ] {
        assert!(
            (atan2(y, x) - f64::atan2(y, x)).abs() < 1e-12,
            "atan2({y}, {x})"
        );
    }
    assert_eq!(atan2(1.0, 0.0), FRAC_PI_2);
}
