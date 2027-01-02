use std::f64::consts::TAU;

use iso::projection::ProjectionConfig;
use iso_engine::particles::{AirPoint, Scatter, push_glow, tone as colour};

use crate::assets::sprites::{GlowQuad, SpriteDraw};

use super::blast::ease;
use super::fx::{Glow, key_of};

/// The share of its life a flare takes to open.
const OPENS: f64 = 0.26;
/// How wide its heart is against the whole spike.
const HEART: f64 = 0.5;

/// A spike of light on the screen: its angle, its length and its width against the radius of its flare.
#[derive(Clone, Copy, Debug)]
struct Spike {
    angle: f64,
    long: f64,
    wide: f64,
}

/// The spikes of light a blow opens with, whatever its size.
#[derive(Clone, Debug)]
pub(crate) struct Flare {
    spikes: Vec<Spike>,
    /// The tones of its heart and of its edge.
    tones: Glow,
    /// How far it reaches, in columns.
    radius: f64,
    age_ms: f64,
    life_ms: f64,
}

impl Flare {
    /// A flare of `count` spikes, `radius` columns wide, that lasts `life_ms`.
    pub(crate) fn new(
        (count, tones): (usize, Glow),
        radius: f64,
        life_ms: f64,
        chance: &mut Scatter,
    ) -> Self {
        Self {
            spikes: spikes(count, chance),
            tones,
            radius,
            age_ms: 0.0,
            life_ms,
        }
    }

    /// Ages it by `elapsed_ms`; says whether it still shines.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) -> bool {
        self.age_ms += elapsed_ms;
        self.age_ms < self.life_ms
    }

    /// Queues its spikes out of `middle`, each sorted over the ground it hides.
    pub(crate) fn collect(
        &self,
        middle: AirPoint,
        projection: ProjectionConfig,
        emissive: &mut Vec<SpriteDraw>,
    ) {
        if self.age_ms >= self.life_ms {
            return;
        }
        let opens = self.life_ms * OPENS;
        let open = 0.35 + 0.65 * ease(self.age_ms, 0.0, opens);
        let gone = ease(self.age_ms, opens, self.life_ms);
        let centre = middle.on_screen(projection);
        let scale = self.radius * projection.tile_width;
        for (tone, share) in [(self.tones.1, 1.0), (self.tones.0, HEART)] {
            for spike in &self.spikes {
                let (sin, cos) = spike.angle.sin_cos();
                let on = |out: f64, side: f64| {
                    let (out, side) = (out * scale, side * scale);
                    (
                        centre.0 + cos * out - sin * side,
                        centre.1 + (sin * out + cos * side) * 0.92,
                    )
                };
                let (tip, foot) = (spike.long * open, spike.long * 0.75 * gone);
                let waist = foot + (tip - foot) * 0.36;
                let wide = spike.wide * share * (1.0 - gone);
                let end = foot + (tip - foot) * (0.55 + 0.45 * share.sqrt());
                let quad = GlowQuad {
                    corners: [
                        on(foot, 0.0),
                        on(waist, wide),
                        on(end, 0.0),
                        on(waist, -wide),
                    ],
                    alphas: [1.0, 1.0, 0.75, 1.0],
                };
                let down = (on(tip, 0.0).1 - centre.1).max(0.0) / projection.tile_height;
                let key = key_of(middle, self.radius * 2.0 + down * 2.0, projection);
                push_glow(key, vec![quad], colour(tone, 1.0), emissive);
            }
        }
    }
}

/// `count` spikes all round: the ones upwards longer, the ones along the ground shorter.
fn spikes(count: usize, chance: &mut Scatter) -> Vec<Spike> {
    let thick = 17.0 / count.max(1) as f64;
    (0..count)
        .map(|index| {
            let angle = TAU * (index as f64 + chance.range(-0.32, 0.32)) / count as f64;
            let up = (-angle.sin()).max(0.0);
            let even = if index % 2 == 0 { 1.0 } else { 0.68 };
            Spike {
                angle,
                long: (0.74 + 0.5 * up - 0.3 * angle.sin().max(0.0))
                    * even
                    * chance.range(0.85, 1.15),
                wide: chance.range(0.055, 0.1) * thick,
            }
        })
        .collect()
}

#[cfg(test)]
#[path = "flare.test.rs"]
mod tests;
