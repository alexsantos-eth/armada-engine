use super::*;
use iso::lighting::BakePhase;

fn assert_colour(colour: Color, expected: (f32, f32, f32)) {
    assert!((colour.r - expected.0).abs() < 1e-6, "r: {}", colour.r);
    assert!((colour.g - expected.1).abs() < 1e-6, "g: {}", colour.g);
    assert!((colour.b - expected.2).abs() < 1e-6, "b: {}", colour.b);
    assert!((colour.a - 1.0).abs() < 1e-6, "a: {}", colour.a);
}

#[test]
fn every_phase_maps_to_its_authored_grade() {
    assert_eq!(grade_for(BakePhase::Dawn), DAWN_GRADE);
    assert_eq!(grade_for(BakePhase::Morning), MORNING_GRADE);
    assert_eq!(grade_for(BakePhase::Day), DAY_GRADE);
    assert_eq!(grade_for(BakePhase::Afternoon), AFTERNOON_GRADE);
    assert_eq!(grade_for(BakePhase::Dusk), DUSK_GRADE);
    assert_eq!(grade_for(BakePhase::Sunset), SUNSET_GRADE);
    assert_eq!(grade_for(BakePhase::Night), NIGHT_GRADE);
}

#[test]
fn day_leaves_the_scene_untouched() {
    assert_colour(DAY_GRADE.tint, (1.0, 1.0, 1.0));
    assert_eq!(DAY_GRADE.saturation, 1.0);
    assert_colour(DAY_GRADE.lift, (0.0, 0.0, 0.0));
}

#[test]
fn the_propuesta_b_tints_are_the_ones_authored() {
    assert_colour(DAWN_GRADE.tint, (1.0, 0.86, 0.70));
    assert_colour(SUNSET_GRADE.tint, (1.0, 0.70, 0.45));
    assert_colour(NIGHT_GRADE.tint, (0.32, 0.42, 0.74));
}

#[test]
fn night_desaturates_and_lifts_its_blacks() {
    const { assert!(NIGHT_GRADE.saturation < 1.0) };
    const { assert!(NIGHT_GRADE.lift.b > NIGHT_GRADE.lift.r) };
}

#[test]
fn every_grade_keeps_sane_ranges() {
    for grade in [DAWN_GRADE, DAY_GRADE, SUNSET_GRADE, NIGHT_GRADE] {
        for channel in [grade.tint.r, grade.tint.g, grade.tint.b] {
            assert!(
                channel > 0.0 && channel <= 1.0,
                "tint {channel} out of range"
            );
        }
        assert!(grade.saturation > 0.0 && grade.saturation <= 1.5);
        for channel in [grade.lift.r, grade.lift.g, grade.lift.b] {
            assert!(
                (0.0..0.25).contains(&channel),
                "lift {channel} out of range"
            );
        }
    }
}

#[test]
fn each_grade_keeps_the_sun_its_phase_casts_shadows_from() {
    for phase in [
        BakePhase::Dawn,
        BakePhase::Morning,
        BakePhase::Day,
        BakePhase::Afternoon,
        BakePhase::Sunset,
        BakePhase::Dusk,
        BakePhase::Night,
    ] {
        let expected = sun_toward(&phase.light().shadow);
        let kept = grade_for(phase).sun;
        assert!(
            (expected - kept).length() < 1e-3,
            "{phase:?}: {expected} vs {kept}"
        );
        assert!(
            (kept.length() - 1.0).abs() < 1e-3,
            "{phase:?} is a unit vector"
        );
    }
}

#[test]
fn the_midday_sun_matches_the_one_the_sprites_were_lit_with() {
    // The sun baked in the sprites of old, which the unlit sprites are shaded back to.
    let baked = vec3(0.475, -0.05, 0.625).normalize();
    assert!(grade_for(BakePhase::Day).sun.dot(baked) > 0.97);
}

#[test]
fn only_the_low_sun_phases_soften_the_relief_of_the_terrain() {
    for phase in [
        BakePhase::Dawn,
        BakePhase::Morning,
        BakePhase::Afternoon,
        BakePhase::Sunset,
        BakePhase::Dusk,
    ] {
        assert!(grade_for(phase).relief < 1.0);
    }
    for phase in [BakePhase::Day, BakePhase::Night] {
        assert_eq!(grade_for(phase).relief, 1.0);
    }
}

/// The direction towards the sun that casts `shadow`, in the axes of the sprites' normal maps.
fn sun_toward(shadow: &iso::lighting::ShadowProjection) -> Vec3 {
    let reach = shadow.stretch.hypot(1.0);
    let flat = (shadow.stretch / reach) as f32;
    vec3(
        shadow.dir_y as f32 * flat,
        -shadow.dir_x as f32 * flat,
        (1.0 / reach) as f32,
    )
}

#[test]
fn every_phase_hazes_lightly_and_never_hides_the_land() {
    for phase in [
        BakePhase::Dawn,
        BakePhase::Morning,
        BakePhase::Day,
        BakePhase::Afternoon,
        BakePhase::Sunset,
        BakePhase::Dusk,
        BakePhase::Night,
    ] {
        let haze = grade_for(phase).haze;
        assert!(
            haze.a > 0.0 && haze.a <= 0.4,
            "{phase:?} keeps the far land readable"
        );
    }
    let night = grade_for(BakePhase::Night).haze;
    let day = grade_for(BakePhase::Day).haze;
    assert!(
        night.r + night.g + night.b < day.r + day.g + day.b,
        "the night air is dark"
    );
}

#[test]
fn shadows_sink_into_a_cool_dark_colour_and_never_into_grey() {
    for phase in [
        BakePhase::Dawn,
        BakePhase::Morning,
        BakePhase::Day,
        BakePhase::Afternoon,
        BakePhase::Sunset,
        BakePhase::Dusk,
        BakePhase::Night,
    ] {
        let shade = grade_for(phase).shade;
        assert!(
            shade.b > shade.r && shade.b > shade.g,
            "{phase:?} shade leans blue"
        );
        assert!(
            shade.r + shade.g + shade.b < 0.7,
            "{phase:?} shade stays dark"
        );
        assert!(
            shade.a <= 0.15,
            "{phase:?} faces only take a hint of the hue"
        );
    }
    assert_eq!(
        NIGHT_GRADE.shade.a, 0.0,
        "the moon already colours the night"
    );
}

#[test]
fn the_night_share_runs_from_nothing_by_day_to_one_at_night() {
    assert_eq!(night_share(&DAY_GRADE), 0.0);
    assert_eq!(night_share(&DUSK_GRADE), 0.0);
    assert_eq!(night_share(&NIGHT_GRADE), 1.0);
    assert!((0.0..=1.0).contains(&night_share(&DAWN_GRADE)));
}

#[test]
fn lamps_are_faint_by_day_stronger_at_sunset_and_strongest_at_night() {
    let response = |grade| iso_engine::lights::LampConfig::DEFAULT.response(&grade);
    assert!(response(DAY_GRADE) < response(DAWN_GRADE));
    assert!(response(DAWN_GRADE) < response(SUNSET_GRADE));
    assert!(response(SUNSET_GRADE) < response(NIGHT_GRADE));
}
