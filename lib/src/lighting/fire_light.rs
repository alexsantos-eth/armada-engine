use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};

use crate::effects::fire::{FireSpot, spot_phase};
use crate::rendering::grade::PhaseGrade;

/// Blocks above the player's feet the wisp floats around: about its head.
pub const WISP_HEAD: f64 = 0.45;

/// The world's fires the light maps take at once; the nearest ones win.
pub const MAX_FIRE_LIGHTS: usize = 8;

/// How far a campfire's light reaches over the ground, in tiles.
pub const FIRE_RADIUS_TILES: f32 = 3.2;

/// Blocks above the coals the light sits at: the middle of the flames.
pub const FIRE_LIGHT_HEIGHT: f64 = 0.28;

/// How much of the light a fire throws by day, next to the night's `1.0`.
pub const DAY_RESPONSE: f32 = 0.12;

/// How much of its full light a fire throws at night: the loudest it ever gets.
pub const NIGHT_RESPONSE: f32 = 0.3;

/// How far past the screen a fire or a tree still counts for the light, in tiles: a bit more than the reach.
pub const LIGHT_MARGIN_TILES: f64 = 9.0;

/// How many tiles before that margin a fire starts to fade in, so none switches on within sight.
pub const LIGHT_FADE_TILES: f64 = 4.0;

/// Whether `point` (screen pixels) is within `margin` pixels of a `screen` that starts at the origin: on it.
pub fn near_view(point: (f64, f64), screen: (f64, f64), margin: f64) -> bool {
    point.0 >= -margin
        && point.1 >= -margin
        && point.0 <= screen.0 + margin
        && point.1 <= screen.1 + margin
}

/// How much light a fire at `point` keeps: none `margin` px past the `screen`, all of it `fade` px in.
pub fn edge_fade(point: (f64, f64), screen: (f64, f64), margin: f64, fade: f64) -> f32 {
    let outside = (-point.0)
        .max(point.0 - screen.0)
        .max(-point.1)
        .max(point.1 - screen.1)
        .max(0.0);
    let t = ((margin - outside) / fade).clamp(0.0, 1.0);
    (t * t * (3.0 - 2.0 * t)) as f32
}

/// One lamp, in the scene target's pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireLight {
    /// Pixels from the left edge of the scene.
    pub x: f32,
    /// Pixels from the top edge of the scene.
    pub y: f32,
    /// How bright it burns this instant, `0.0..=1.2`, flicker included.
    pub intensity: f32,
    /// How far it reaches over the ground, in tiles, flicker included.
    pub radius: f32,
    /// Shines blue, as lightning does, instead of like fire.
    pub cold: bool,
}

/// How strongly a lamp reads under `grade`: faint by day, strongest at night, in between at dusk and dawn.
pub fn light_response(grade: &PhaseGrade) -> f32 {
    (DAY_RESPONSE + (1.0 - luma(grade)) * 1.7).clamp(DAY_RESPONSE, 1.0) * NIGHT_RESPONSE
}

/// How far into the night `grade` is, `0.0` at dusk and earlier, `1.0` at night: the fires shape the light.
pub fn night_share(grade: &PhaseGrade) -> f32 {
    use crate::rendering::grade::{DUSK_GRADE, NIGHT_GRADE};
    let (dusk, night) = (luma(&DUSK_GRADE), luma(&NIGHT_GRADE));
    ((dusk - luma(grade)) / (dusk - night)).clamp(0.0, 1.0)
}

fn luma(grade: &PhaseGrade) -> f32 {
    0.299 * grade.tint.r + 0.587 * grade.tint.g + 0.114 * grade.tint.b
}

/// `lamps` dimmed to `share` of their light, none when it is zero.
pub fn at_night(lamps: &[FireLight], share: f32) -> Vec<FireLight> {
    if share <= 0.0 {
        return Vec::new();
    }
    lamps
        .iter()
        .map(|lamp| FireLight {
            intensity: lamp.intensity * share,
            ..*lamp
        })
        .collect()
}

/// The flicker of a fire at `time_ms`: two slow sines of different pace, never below `0.8` or above `1.2`.
pub fn flicker(time_ms: f64, phase: f64) -> f32 {
    let t = time_ms / 1000.0;
    let slow = (t * 2.7 * std::f64::consts::TAU / 3.0 + phase * std::f64::consts::TAU).sin();
    let fast = (t * 6.1 + phase * 11.0).sin();
    (1.0 + 0.12 * slow + 0.08 * fast) as f32
}

/// The lamps of the fires in `spots`, the nearest to `focus` first and at most `most`.
pub fn fire_lights(
    spots: &[FireSpot],
    time_ms: f64,
    projection: ProjectionConfig,
    response: f32,
    focus: (f32, f32),
    view: (f32, f32),
    most: usize,
) -> Vec<FireLight> {
    let margin = LIGHT_MARGIN_TILES * projection.tile_width;
    let fade = LIGHT_FADE_TILES * projection.tile_width;
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let mut lights: Vec<FireLight> = spots
        .iter()
        .map(|spot| {
            let screen = project_grid_point(
                GridPoint {
                    x: spot.x,
                    y: spot.y,
                },
                projection,
            );
            let flick = if spot.steady {
                1.0
            } else {
                flicker(time_ms, spot_phase(spot))
            };
            let near = edge_fade(
                (screen.x, screen.y),
                (f64::from(view.0), f64::from(view.1)),
                margin,
                fade,
            );
            FireLight {
                x: screen.x as f32,
                y: (screen.y - (spot.ground + FIRE_LIGHT_HEIGHT) * box_height) as f32,
                intensity: response * flick * spot.light * near,
                radius: FIRE_RADIUS_TILES * (0.96 + 0.04 * flick) * spot.light.max(0.0).sqrt(),
                cold: spot.cold,
            }
        })
        .collect();
    let distance = |light: &FireLight| (light.x - focus.0).hypot(light.y - focus.1);
    lights.sort_by(|a, b| distance(a).total_cmp(&distance(b)));
    lights.truncate(most);
    lights
}

#[cfg(test)]
#[path = "fire_light.test.rs"]
mod tests;
