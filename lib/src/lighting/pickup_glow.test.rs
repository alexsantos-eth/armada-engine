use super::*;

#[test]
fn a_glow_blooms_then_fades_out() {
    let mut glow = PickupGlow::default();
    assert!(glow.shot().is_none());
    glow.start([240, 154, 62], false);
    glow.advance(GLOW_MS * 0.12);
    let peak = glow.strength();
    assert!((peak - 1.0).abs() < 1e-5);
    glow.advance(GLOW_MS * 0.4);
    assert!(glow.strength() < peak);
    glow.advance(GLOW_MS);
    assert!(glow.shot().is_none());
}

#[test]
fn a_common_glow_is_fainter() {
    let mut glow = PickupGlow::default();
    glow.start([255, 255, 255], true);
    glow.advance(GLOW_MS * 0.12);
    assert!((glow.strength() - COMMON_SHARE).abs() < 1e-5);
}

#[test]
fn a_common_pickup_does_not_cut_a_rarer_glow_short() {
    let mut glow = PickupGlow::default();
    glow.start([240, 154, 62], false);
    glow.advance(200.0);
    glow.start([255, 255, 255], true);
    assert_eq!(glow.shot().unwrap().colour[0], 240.0 / 255.0);
}
