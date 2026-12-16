//! The faint blue-violet light some plants give at night: mushrooms, flower beds, tall grass. Each
//! glows with a soft pool on the ground round it and a little bright heart at the plant itself,
//! slowly breathing. Which plants, and in what tone, is `data/glows.json`; all of it is drawn over
//! the graded scene (so the night tint does not dim it) and hides behind whatever stands in front.

use std::collections::HashMap;
use std::sync::OnceLock;

use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};

use crate::assets::sprites::{SpriteDraw, ground_key, scene_key};
use crate::effects::fire::FireSpot;
use crate::effects::soft_glow::{spot, tone};
use crate::game::config::ENTITY_LAYER;
use crate::lighting::shadow_view::GROUND_SHADOW_LAYER;

/// How much of its pool's brightness the heart has, and how wide it is next to the pool.
const HEART_ALPHA: f32 = 1.3;
const HEART_WIDTH: f64 = 0.28;
/// Milliseconds of one breath of the glow, and how deep it goes (the share it dims by).
const BREATH_MS: f64 = 3200.0;
const BREATH_DEPTH: f32 = 0.35;

/// How one kind of plant glows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    /// The light's tone, `0xRRGGBB`.
    pub tone: u32,
    /// How far the pool reaches, in columns.
    pub radius: f64,
    /// How bright it is at the plant, `0.0` to `1.0`, at the height of the night.
    pub strength: f32,
    /// Blocks over the ground the heart floats at.
    pub lift: f64,
}

#[derive(serde::Deserialize)]
struct Entry {
    tone: String,
    radius: f64,
    strength: f32,
    lift: f64,
}

/// Parses the catalogue: entity id to how it glows.
pub fn parse(json: &str) -> Result<HashMap<String, Glow>, String> {
    let raw: HashMap<String, Entry> = serde_json::from_str(json).map_err(|e| e.to_string())?;
    raw.into_iter()
        .map(|(id, entry)| {
            let tone = u32::from_str_radix(&entry.tone, 16)
                .map_err(|_| format!("{id}: `{}` is not a tone", entry.tone))?;
            if !(entry.radius > 0.0 && (0.0..=1.0).contains(&entry.strength)) {
                return Err(format!("{id}: radius or strength out of range"));
            }
            Ok((
                id,
                Glow {
                    tone,
                    radius: entry.radius,
                    strength: entry.strength,
                    lift: entry.lift,
                },
            ))
        })
        .collect()
}

/// How the plant `entity` glows, if it does.
pub fn of(entity: &str) -> Option<&'static Glow> {
    static TABLE: OnceLock<HashMap<String, Glow>> = OnceLock::new();
    TABLE
        .get_or_init(|| parse(include_str!("../../data/glows.json")).expect("glows.json"))
        .get(entity)
}

/// A glowing plant on screen.
#[derive(Clone, Copy, Debug)]
pub struct BioGlow {
    /// The plant's cell centre and the ground under it.
    pub at: FireSpot,
    pub glow: Glow,
}

/// The breath of a glow at `time_ms`, in `[1 - BREATH_DEPTH, 1]`; every plant breathes out of step
/// with its neighbours.
pub fn breath(time_ms: f64, at: &FireSpot) -> f32 {
    let step = (at.x * 12.9898 + at.y * 78.233).sin() * 43758.5453;
    let phase = step.fract().abs() * std::f64::consts::TAU;
    let wave = ((time_ms / BREATH_MS * std::f64::consts::TAU + phase).sin() + 1.0) / 2.0;
    1.0 - BREATH_DEPTH * wave as f32
}

/// Queues the light of every glowing plant in `plants` for the emissive pass, `night` of the way
/// into the night (nothing by day).
pub fn collect(
    plants: &[BioGlow],
    projection: ProjectionConfig,
    time_ms: f64,
    emissive: &mut Vec<SpriteDraw>,
    night: f32,
) {
    let night = night.clamp(0.0, 1.0);
    if night <= 0.0 {
        return;
    }
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    for plant in plants {
        let level = plant.glow.strength * night * breath(time_ms, &plant.at);
        let ground = project_grid_point(
            GridPoint {
                x: plant.at.x,
                y: plant.at.y,
            },
            projection,
        );
        let base = ground.y - plant.at.ground * box_height;
        let tone = tone(plant.glow.tone);
        let wide = (
            plant.glow.radius * projection.tile_width * 0.5,
            plant.glow.radius * projection.tile_height * 0.5,
        );
        // The pool lies flat on the ground, so what stands on it covers it pixel by pixel.
        emissive.push(
            SpriteDraw::glow(
                ground_key(
                    plant.at.x,
                    plant.at.y,
                    plant.at.ground,
                    GROUND_SHADOW_LAYER,
                    projection.tile_height,
                ),
                spot((ground.x, base), wide, level * 0.6),
                tone,
            )
            .on_surface(plant.at.ground)
            .hidden_by_scene(None),
        );
        // The heart floats at the plant, and hides only behind what stands in front of the plant.
        let heart = plant.glow.lift * box_height;
        emissive.push(
            SpriteDraw::glow(
                scene_key(
                    plant.at.x,
                    plant.at.y,
                    plant.at.ground,
                    ENTITY_LAYER,
                    projection.tile_height,
                ),
                spot(
                    (ground.x, base - heart),
                    (wide.0 * HEART_WIDTH, wide.0 * HEART_WIDTH),
                    (level * HEART_ALPHA).min(1.0),
                ),
                tone,
            )
            .hidden_by_scene(None),
        );
    }
}

#[cfg(test)]
#[path = "bioglow.test.rs"]
mod tests;
