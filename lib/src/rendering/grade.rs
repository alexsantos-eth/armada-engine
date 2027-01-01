use iso::lighting::BakePhase;
use iso_engine::presentation::PhaseGrade;
use macroquad::prelude::*;

/// Sunrise: the warm, low sun of a scene baked for `BakePhase::Dawn`.
pub const DAWN_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.86, 0.7, 1.0),
    saturation: 1.0,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(0.3287, 0.7716, 0.5446),
    relief: 0.35,
    haze: Color::new(1.0, 0.84, 0.74, 0.34),
    shade: Color::new(0.16, 0.12, 0.3, 0.12),
};

/// Morning: the light still warm but already clean, between dawn and midday.
pub const MORNING_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.95, 0.86, 1.0),
    saturation: 1.02,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(0.6037, 0.4528, 0.6562),
    relief: 0.7,
    haze: Color::new(0.86, 0.9, 1.0, 0.28),
    shade: Color::new(0.1, 0.14, 0.32, 0.12),
};

/// Midday: the scene untouched.
pub const DAY_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 1.0, 1.0, 1.0),
    saturation: 1.0,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(0.6049, 0.1562, 0.7809),
    relief: 1.0,
    haze: Color::new(0.78, 0.88, 1.0, 0.26),
    shade: Color::new(0.08, 0.13, 0.3, 0.12),
};

/// Afternoon: golden light, between midday and sunset.
pub const AFTERNOON_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.91, 0.76, 1.0),
    saturation: 0.88,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(0.6302, -0.415, 0.6562),
    relief: 0.7,
    haze: Color::new(1.0, 0.9, 0.76, 0.3),
    shade: Color::new(0.14, 0.12, 0.32, 0.12),
};

/// Sunset: the amber hour, punchier than dawn.
pub const SUNSET_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.7, 0.45, 1.0),
    saturation: 0.78,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(-0.2935, -0.7856, 0.5446),
    relief: 0.35,
    haze: Color::new(1.0, 0.68, 0.48, 0.36),
    shade: Color::new(0.2, 0.1, 0.3, 0.14),
};

/// Dusk: the blue hour, cool violet light with the blacks starting to lift.
pub const DUSK_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(0.62, 0.56, 0.82, 1.0),
    saturation: 0.92,
    lift: Color::new(0.006, 0.009, 0.024, 1.0),
    sun: Vec3::new(0.4345, -0.5793, 0.6897),
    relief: 0.7,
    haze: Color::new(0.36, 0.34, 0.58, 0.3),
    shade: Color::new(0.08, 0.07, 0.22, 0.08),
};

/// Night: the moonlit scene, cool, desaturated and with lifted blacks.
pub const NIGHT_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(0.32, 0.42, 0.74, 1.0),
    saturation: 0.75,
    lift: Color::new(0.012, 0.018, 0.05, 1.0),
    sun: Vec3::new(0.4116, -0.3087, 0.8575),
    relief: 1.0,
    haze: Color::new(0.07, 0.11, 0.24, 0.32),
    shade: Color::new(0.02, 0.03, 0.1, 0.0),
};

/// The grade a baked phase presents with.
pub fn grade_for(phase: BakePhase) -> PhaseGrade {
    match phase {
        BakePhase::Dawn => DAWN_GRADE,
        BakePhase::Morning => MORNING_GRADE,
        BakePhase::Day => DAY_GRADE,
        BakePhase::Afternoon => AFTERNOON_GRADE,
        BakePhase::Sunset => SUNSET_GRADE,
        BakePhase::Dusk => DUSK_GRADE,
        BakePhase::Night => NIGHT_GRADE,
    }
}

/// How far into the night `grade` is, `0.0` at dusk and earlier, `1.0` at night: the fires shape the light.
pub fn night_share(grade: &PhaseGrade) -> f32 {
    iso_engine::lights::night_share(grade, &DUSK_GRADE, &NIGHT_GRADE)
}

#[cfg(test)]
#[path = "grade.test.rs"]
mod tests;
