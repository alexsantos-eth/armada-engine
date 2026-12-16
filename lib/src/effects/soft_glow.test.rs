use super::*;

#[test]
fn a_spot_is_bright_in_the_middle_and_clear_at_the_rim() {
    let quads = spot((10.0, 20.0), (8.0, 4.0), 0.5);
    assert_eq!(quads.len(), SEGMENTS * RINGS.len());
    let brightest = quads
        .iter()
        .flat_map(|quad| quad.alphas)
        .fold(0.0_f32, f32::max);
    assert_eq!(brightest, 0.5);
    let rim = quads
        .iter()
        .filter(|quad| quad.alphas[1] == 0.0)
        .all(|quad| quad.alphas[2] == 0.0);
    assert!(rim);
}

#[test]
fn a_spot_stays_inside_its_radii() {
    for quad in spot((0.0, 0.0), (8.0, 4.0), 1.0) {
        for (x, y) in quad.corners {
            assert!(x.abs() <= 8.0 + 1e-9 && y.abs() <= 4.0 + 1e-9);
        }
    }
}

#[test]
fn a_tone_keeps_its_channels() {
    let colour = tone(0x8f6bff);
    assert!((colour.r - 0x8f as f32 / 255.0).abs() < 1e-6);
    assert_eq!(colour.a, 1.0);
}
