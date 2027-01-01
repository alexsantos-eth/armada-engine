//! Tests for the GLSL of the ailments.

use super::*;

/// Every number that multiplies the clock in the shader.
fn beats() -> Vec<f64> {
    AILMENT_GLSL
        .split("Ails.w * ")
        .skip(1)
        .map(|rest| {
            let end = rest
                .find(|one: char| !one.is_ascii_digit() && one != '.')
                .unwrap_or(rest.len());
            rest[..end].parse().expect("a number after the clock")
        })
        .collect()
}

#[test]
fn every_wave_closes_when_the_clock_starts_over() {
    assert!(!beats().is_empty());
    for beat in beats() {
        let turns = beat * 10.0;
        assert!((turns - turns.round()).abs() < 1e-9, "{beat} jumps");
    }
}

#[test]
fn it_declares_the_uniform_it_reads() {
    let effect = effect();
    assert!(effect.glsl.contains(&format!("uniform vec4 {AILS};")));
    assert_eq!(effect.uniforms.len(), 1);
    assert_eq!(effect.uniforms[0].name, AILS);
}
