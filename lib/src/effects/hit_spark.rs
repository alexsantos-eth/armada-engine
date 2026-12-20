//! The spark a blow strikes where the hands land: a quick four-pointed glint that pops and closes,
//! with a few short streaks flying out of it. Local to the blow: no flash, shake or pause.

use iso::projection::ProjectionConfig;

use crate::assets::sprites::{GlowQuad, SpriteDraw, scene_key};
use crate::effects::fire::{VoxelAt, colour};
use crate::effects::flame::{light_by_day, screen_of, star};
use crate::game::config::ENTITY_LAYER;

/// Real milliseconds a hit spark lasts.
pub const HIT_MS: f64 = 170.0;
/// Share of its life the glint takes to open fully.
const OPEN: f64 = 0.3;
/// How far the glint's arms reach, as a share of a tile's width: a blow's and a felling's.
const REACH: (f64, f64) = (0.16, 0.24);
/// Streaks a hit throws out.
const STREAKS: usize = 5;
/// The tone of the spark, `0xRRGGBB`, and its strength.
const TONE: u32 = 0xfff4d6;
const ALPHA: f32 = 0.9;

#[derive(Clone, Copy, Debug)]
struct Hit {
    at: VoxelAt,
    age_ms: f64,
    felled: bool,
    turn: f64,
}

/// The hit sparks alive. View state: real time, never saved.
#[derive(Clone, Debug, Default)]
pub struct HitSparks {
    hits: Vec<Hit>,
    count: u32,
}

impl HitSparks {
    /// Strikes a spark at `at` (a column point, `height` blocks up); a felling's is bigger.
    pub(crate) fn strike(&mut self, at: VoxelAt, felled: bool) {
        self.count = self.count.wrapping_add(1);
        // Each blow's glint stands at its own slant, so a run of blows never repeats.
        let turn = 0.35 + 0.61 * f64::from(self.count % 7);
        self.hits.push(Hit {
            at,
            age_ms: 0.0,
            felled,
            turn,
        });
    }

    /// Ages the sparks by `elapsed_ms` of real time and drops the spent ones.
    pub fn update(&mut self, elapsed_ms: f64) {
        for hit in &mut self.hits {
            hit.age_ms += elapsed_ms.max(0.0);
        }
        self.hits.retain(|hit| hit.age_ms < HIT_MS);
    }

    /// Queues the sparks as light: with the scene by day, over the night's tint after dark.
    pub fn collect(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let from = emissive.len();
        for hit in &self.hits {
            let life = (hit.age_ms / HIT_MS).clamp(0.0, 1.0);
            let key = scene_key(
                hit.at.x,
                hit.at.y,
                hit.at.height,
                ENTITY_LAYER,
                projection.tile_height,
            );
            let centre = screen_of(hit.at, projection);
            let reach = projection.tile_width * if hit.felled { REACH.1 } else { REACH.0 };
            let (glint, streaks) = shape(centre, reach, hit.turn, life);
            let tone = colour(TONE, ALPHA);
            emissive.push(SpriteDraw::glow(key, glint, tone).hidden_by_scene(None));
            let fade = (1.0 - life) as f32;
            emissive.push(
                SpriteDraw::glow(key, streaks, colour(TONE, ALPHA * fade)).hidden_by_scene(None),
            );
        }
        light_by_day((draws, emissive), from, night);
    }
}

/// The glint and the streaks of a hit spark `life` of the way through, round `centre`: the glint
/// opens fast and closes, the streaks fly out from it and shorten as they go.
fn shape(centre: (f64, f64), reach: f64, turn: f64, life: f64) -> (Vec<GlowQuad>, Vec<GlowQuad>) {
    let ease = |t: f64| 1.0 - (1.0 - t).powi(2);
    let open = if life < OPEN {
        ease(life / OPEN)
    } else {
        1.0 - ease((life - OPEN) / (1.0 - OPEN))
    };
    let glint = star(centre, reach * open, turn);
    let inner = reach * (0.35 + 0.9 * ease(life));
    let outer = inner + reach * 0.5 * (1.0 - life);
    let width = reach * 0.06;
    let streaks = (0..STREAKS)
        .map(|n| {
            let angle = turn + 0.4 + n as f64 * std::f64::consts::TAU / STREAKS as f64;
            let (along, across) = ((angle.cos(), angle.sin()), (-angle.sin(), angle.cos()));
            let at = |out: f64, side: f64| {
                (
                    centre.0 + along.0 * out + across.0 * side,
                    centre.1 + along.1 * out + across.1 * side,
                )
            };
            GlowQuad {
                corners: [
                    at(inner, width),
                    at(outer, 0.0),
                    at(inner, -width),
                    at(inner - width, 0.0),
                ],
                alphas: [1.0, 0.0, 1.0, 1.0],
            }
        })
        .collect();
    (glint, streaks)
}

#[cfg(test)]
#[path = "hit_spark.test.rs"]
mod tests;
