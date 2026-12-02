//! The ship's thruster flame: clay-orange sparks that leave the nozzles and fade behind, many and
//! hotter under boost, drawn as additive glows.

use iso::space::Rng;
use macroquad::models::Vertex;
use macroquad::prelude::*;

use super::glow::{Twinkle, billboard};

/// The most sparks alive at once.
pub(crate) const MAX_SPARKS: usize = 360;
/// Sparks per second per nozzle at cruise.
pub(crate) const CRUISE_RATE: f32 = 80.0;
/// Sparks per second per nozzle under boost.
pub(crate) const BOOST_RATE: f32 = 170.0;

const HOT: [f32; 3] = [255.0, 214.0, 130.0];
const COOL: [f32; 3] = [255.0, 112.0, 44.0];

#[derive(Clone, Copy, Debug)]
struct Spark {
    position: Vec3,
    velocity: Vec3,
    age: f32,
    life: f32,
    size: f32,
}

/// The sparks in flight, in world coordinates.
#[derive(Clone, Debug)]
pub(crate) struct Thrusters {
    sparks: Vec<Spark>,
    rng: Rng,
    owed: f32,
}

/// Where the flame sits this frame: the nozzles, which way the exhaust leaves and how hard.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flame<'a> {
    pub(crate) nozzles: &'a [Vec3],
    /// Unit vector pointing away from the ship's nose.
    pub(crate) exhaust: Vec3,
    pub(crate) boost: bool,
}

impl Thrusters {
    /// No sparks yet.
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            sparks: Vec::new(),
            rng: Rng::new(seed ^ 0x464c_414d),
            owed: 0.0,
        }
    }

    /// How many sparks are alive.
    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.sparks.len()
    }

    /// Ages the sparks by `dt` seconds and emits new ones at the nozzles of `flame`.
    pub(crate) fn update(&mut self, flame: &Flame, dt: f32) {
        for spark in &mut self.sparks {
            spark.age += dt;
            spark.position += spark.velocity * dt;
        }
        self.sparks.retain(|spark| spark.age < spark.life);
        let rate = if flame.boost { BOOST_RATE } else { CRUISE_RATE };
        self.owed += rate * dt * flame.nozzles.len() as f32;
        let (reach, life, size) = if flame.boost {
            (16.0, 0.75, 0.55)
        } else {
            (8.0, 0.5, 0.4)
        };
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            if self.sparks.len() >= MAX_SPARKS {
                continue;
            }
            let nozzle = flame.nozzles[self.rng.below(flame.nozzles.len() as u32) as usize];
            let jitter = {
                let d = self.rng.direction();
                vec3(d.x, d.y, d.z) * 0.18
            };
            let age = self.rng.range(0.0, dt);
            self.sparks.push(Spark {
                position: nozzle + jitter * 0.4,
                velocity: (flame.exhaust + jitter) * (reach * self.rng.range(0.6, 1.2)),
                age,
                life: life * self.rng.range(0.6, 1.1),
                size: size * self.rng.range(0.7, 1.2),
            });
        }
    }

    /// The glow quads of the sparks, facing the camera whose axes are `right` and `up`, relative
    /// to `origin`.
    pub(crate) fn quads(&self, right: Vec3, up: Vec3, origin: Vec3) -> Vec<[Vertex; 4]> {
        self.sparks
            .iter()
            .map(|spark| {
                let t = (spark.age / spark.life).clamp(0.0, 1.0);
                let heat = (1.0 - t).powi(2);
                let rgb: Vec<u8> = (0..3)
                    .map(|k| (COOL[k] + (HOT[k] - COOL[k]) * heat) as u8)
                    .collect();
                let alpha = (255.0 * (1.0 - t) * 0.9) as u8;
                billboard(
                    spark.position - origin,
                    right,
                    up,
                    spark.size * (1.0 - 0.6 * t),
                    [rgb[0], rgb[1], rgb[2], alpha],
                    Twinkle::default(),
                )
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "thrusters.test.rs"]
mod tests;
