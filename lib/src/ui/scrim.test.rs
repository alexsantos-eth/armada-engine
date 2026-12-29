use super::*;

#[test]
fn the_veil_follows_the_blur_up_to_its_darkest() {
    assert_eq!(scrim_alpha(0.0, 7.0), 0.0);
    assert!((scrim_alpha(3.5, 7.0) - SCRIM_ALPHA / 2.0).abs() < 1e-6);
    assert_eq!(scrim_alpha(7.0, 7.0), SCRIM_ALPHA);
    assert_eq!(scrim_alpha(20.0, 7.0), SCRIM_ALPHA);
}
