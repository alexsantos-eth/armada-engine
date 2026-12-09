//! The ship's thruster flame: a dense stream of soft clay-orange glows that leave the nozzles with
//! the ship's own velocity and shrink and cool as they age, longer and hotter under boost. They
//! are so many and so close that they overlap into one plume. Behind the flame the nozzles also
//! shed puffs of grey smoke that keep the ship's velocity, so they stay where they were left and
//! trail behind it, swelling and fading as they go.

use iso::space::Rng;
use macroquad::models::Vertex;
use macroquad::prelude::*;

use super::glow::{Twinkle, billboard};

/// The most sparks alive at once (each is a quad of the glow mesh).
pub(crate) const MAX_SPARKS: usize = 1000;
/// Sparks per second per nozzle at cruise.
pub(crate) const CRUISE_RATE: f32 = 240.0;
/// Sparks per second per nozzle under boost.
pub(crate) const BOOST_RATE: f32 = 320.0;
/// How strong a fresh spark glows (0 to 1): low, because dozens overlap on every pixel.
const STRENGTH: f32 = 0.24;
/// How much of its size a spark loses by the end of its life.
const SHRINK: f32 = 0.75;

/// The most puffs of smoke alive at once.
pub(crate) const MAX_PUFFS: usize = 360;
/// Puffs per second per nozzle.
const SMOKE_RATE: f32 = 22.0;
/// How far behind the nozzle a puff is born, so the flame starts the plume and the smoke follows.
const SMOKE_START: f32 = 1.0;
/// How fast a puff billows up from the tail, in units per second.
const SMOKE_LIFT: f32 = 3.2;
/// How much of the ship's velocity a puff keeps: the air drags it back, so the smoke lingers near
/// the tail instead of being left behind at once.
const SMOKE_DRAG: f32 = 0.6;
/// How strong a puff is (0 to 1) at its thickest.
const SMOKE_STRENGTH: f32 = 0.7;
/// How much bigger than its birth size a puff swells by the end of its life.
const SMOKE_SWELL: f32 = 2.2;
const SMOKE_NEW: [f32; 3] = [196.0, 186.0, 196.0];
const SMOKE_OLD: [f32; 3] = [150.0, 150.0, 168.0];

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

/// A puff of smoke, the same as a spark but with a heading of its own.
#[derive(Clone, Copy, Debug)]
struct Puff {
    position: Vec3,
    velocity: Vec3,
    age: f32,
    life: f32,
    size: f32,
}

/// The sparks and puffs in flight, in world coordinates.
#[derive(Clone, Debug)]
pub(crate) struct Thrusters {
    sparks: Vec<Spark>,
    puffs: Vec<Puff>,
    rng: Rng,
    smoke_rng: Rng,
    owed: f32,
    owed_smoke: f32,
}

/// Where the flame sits this frame: the nozzles, which way the exhaust leaves and how hard.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Flame<'a> {
    pub(crate) nozzles: &'a [Vec3],
    /// Unit vector pointing away from the ship's nose.
    pub(crate) exhaust: Vec3,
    /// The ship's own up: the smoke billows that way, so it climbs into view above the tail.
    pub(crate) up: Vec3,
    /// The ship's velocity: the sparks leave carrying it, so they trail instead of being left
    /// behind.
    pub(crate) velocity: Vec3,
    pub(crate) boost: bool,
}

impl Thrusters {
    /// No sparks yet.
    pub(crate) fn new(seed: u64) -> Self {
        Self {
            sparks: Vec::new(),
            puffs: Vec::new(),
            rng: Rng::new(seed ^ 0x464c_414d),
            smoke_rng: Rng::new(seed ^ 0x534d_4b45),
            owed: 0.0,
            owed_smoke: 0.0,
        }
    }

    /// Ages the sparks by `dt` seconds and emits new ones at the nozzles of `flame`.
    pub(crate) fn update(&mut self, flame: &Flame, dt: f32) {
        for spark in &mut self.sparks {
            spark.age += dt;
            spark.position += spark.velocity * dt;
        }
        self.sparks.retain(|spark| spark.age < spark.life);
        for puff in &mut self.puffs {
            puff.age += dt;
            puff.position += puff.velocity * dt;
        }
        self.puffs.retain(|puff| puff.age < puff.life);
        self.emit_smoke(flame, dt);
        let rate = if flame.boost { BOOST_RATE } else { CRUISE_RATE };
        self.owed += rate * dt * flame.nozzles.len() as f32;
        let (reach, life, size) = if flame.boost {
            (24.0, 0.32, 0.85)
        } else {
            (15.0, 0.3, 0.7)
        };
        while self.owed >= 1.0 {
            self.owed -= 1.0;
            if self.sparks.len() >= MAX_SPARKS {
                continue;
            }
            let nozzle = flame.nozzles[self.rng.below(flame.nozzles.len() as u32) as usize];
            let jitter = {
                let d = self.rng.direction();
                vec3(d.x, d.y, d.z) * 0.1
            };
            // Born part-way through the frame, so it has already drifted `age` along the exhaust
            // relative to the ship: the stream is continuous however far the ship moved.
            let age = self.rng.range(0.0, dt);
            let exhaust = (flame.exhaust + jitter) * (reach * self.rng.range(0.85, 1.15));
            self.sparks.push(Spark {
                position: nozzle + jitter * 0.3 + exhaust * age,
                velocity: exhaust + flame.velocity,
                age,
                life: life * self.rng.range(0.85, 1.1),
                size: size * self.rng.range(0.85, 1.15),
            });
        }
    }

    /// Sheds the puffs of this frame: slow, so they fall behind the ship, and a little wider the
    /// harder it burns.
    fn emit_smoke(&mut self, flame: &Flame, dt: f32) {
        self.owed_smoke += SMOKE_RATE * dt * flame.nozzles.len() as f32;
        let (reach, size) = if flame.boost { (7.0, 0.9) } else { (5.0, 0.75) };
        while self.owed_smoke >= 1.0 {
            self.owed_smoke -= 1.0;
            if self.puffs.len() >= MAX_PUFFS {
                continue;
            }
            let nozzle = flame.nozzles[self.smoke_rng.below(flame.nozzles.len() as u32) as usize];
            let drift = {
                let d = self.smoke_rng.direction();
                vec3(d.x, d.y, d.z) * 1.6
            };
            let age = self.smoke_rng.range(0.0, dt);
            let exhaust = flame.exhaust * (reach * self.smoke_rng.range(0.8, 1.2))
                + flame.up * (SMOKE_LIFT * self.smoke_rng.range(0.7, 1.3))
                + drift;
            self.puffs.push(Puff {
                position: nozzle + flame.exhaust * SMOKE_START + exhaust * age,
                velocity: exhaust + flame.velocity * SMOKE_DRAG,
                age,
                life: self.smoke_rng.range(1.3, 1.9),
                size: size * self.smoke_rng.range(0.85, 1.2),
            });
        }
    }

    /// The smoke quads, facing the camera whose axes are `right` and `up`, relative to `origin`,
    /// the oldest first so the freshest puffs end up on top.
    pub(crate) fn smoke_quads(&self, right: Vec3, up: Vec3, origin: Vec3) -> Vec<[Vertex; 4]> {
        let mut puffs: Vec<&Puff> = self.puffs.iter().collect();
        puffs.sort_by(|a, b| b.age.total_cmp(&a.age));
        puffs
            .iter()
            .map(|puff| {
                let t = (puff.age / puff.life).clamp(0.0, 1.0);
                let rgb: Vec<u8> = (0..3)
                    .map(|k| (SMOKE_NEW[k] + (SMOKE_OLD[k] - SMOKE_NEW[k]) * t) as u8)
                    .collect();
                // Fades in over the first sixth, so a puff never pops in, and out to nothing.
                let fade = (t * 6.0).min(1.0) * (1.0 - t);
                let alpha = (255.0 * SMOKE_STRENGTH * fade) as u8;
                billboard(
                    puff.position - origin,
                    right,
                    up,
                    puff.size * (1.0 + (SMOKE_SWELL - 1.0) * t),
                    [rgb[0], rgb[1], rgb[2], alpha],
                    Twinkle::default(),
                )
            })
            .collect()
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
                let alpha = (255.0 * STRENGTH * (1.0 - t)) as u8;
                billboard(
                    spark.position - origin,
                    right,
                    up,
                    spark.size * (1.0 - SHRINK * t),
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
