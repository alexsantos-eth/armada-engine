use iso::projection::{GridPoint, ProjectionConfig};

use crate::assets::sprites::{SpriteDraw, scene_key};
use crate::effects::fire::{VoxelAt, colour};
use crate::effects::flame::{light_by_day, screen_of};
use crate::effects::soft_glow;
use crate::game::config::ENTITY_LAYER;

use super::lumps::{Lump, lump};

/// Real milliseconds a burst of heat lasts.
pub(crate) const BLAST_MS: f64 = 420.0;
/// Embers a burst throws out in a ring.
const EMBERS: usize = 18;
/// The embers' tones, `0xRRGGBB`, and the light under them.
const TONES: [u32; 3] = [0xffc25a, 0xf4842e, 0xe0543a];
const LIGHT: (u32, f32) = (0xff9a3c, 0.34);
/// Blocks above the ground the ring spreads at.
const HEIGHT: f64 = 0.28;

#[derive(Clone, Copy, Debug)]
struct Blast {
    at: GridPoint,
    level: f64,
    radius: f64,
    age_ms: f64,
}

/// The wisp's bursts of heat on screen: rings of embers. View state, never saved.
#[derive(Clone, Debug, Default)]
pub(crate) struct Blasts {
    list: Vec<Blast>,
}

impl Blasts {
    /// Starts a burst `radius` columns wide around `at`.
    pub(crate) fn burst(&mut self, at: GridPoint, level: f64, radius: f64) {
        self.list.push(Blast {
            at,
            level,
            radius,
            age_ms: 0.0,
        });
    }

    /// Ages the bursts by `elapsed_ms` and drops the spent ones.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        for blast in &mut self.list {
            blast.age_ms += elapsed_ms.max(0.0);
        }
        self.list.retain(|blast| blast.age_ms < BLAST_MS);
    }

    /// Queues the embers with the scene and their light with the glows.
    pub(crate) fn collect(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let from = emissive.len();
        for blast in &self.list {
            let life = (blast.age_ms / BLAST_MS).clamp(0.0, 1.0);
            let spread = blast.radius * (1.0 - (1.0 - life).powi(2));
            let height = blast.level + HEIGHT;
            for index in 0..EMBERS {
                let angle = std::f64::consts::TAU * index as f64 / EMBERS as f64;
                let wobble = 1.0 - 0.12 * f64::from(index as u32 % 3);
                draws.push(lump(
                    Lump {
                        at: GridPoint {
                            x: blast.at.x + angle.cos() * spread * wobble,
                            y: blast.at.y + angle.sin() * spread * wobble,
                        },
                        height: height + 0.25 * (life * std::f64::consts::PI).sin(),
                        size: 0.11 * (1.0 - life * 0.75),
                        colour: TONES[index % TONES.len()],
                        alpha: 1.0,
                    },
                    projection,
                ));
            }
            let centre = VoxelAt {
                x: blast.at.x + 0.5,
                y: blast.at.y + 0.5,
                height: blast.level,
            };
            let key = scene_key(
                centre.x,
                centre.y,
                blast.level,
                ENTITY_LAYER,
                projection.tile_height,
            );
            let radii = (
                spread * projection.tile_width * 0.7,
                spread * projection.tile_height * 0.7,
            );
            let glow = soft_glow::spot(screen_of(centre, projection), radii, 1.0);
            emissive.push(
                SpriteDraw::glow(key, glow, colour(LIGHT.0, LIGHT.1 * (1.0 - life) as f32))
                    .hidden_by_scene(None),
            );
        }
        light_by_day((draws, emissive), from, night);
    }
}

#[cfg(test)]
#[path = "blast.test.rs"]
mod tests;
