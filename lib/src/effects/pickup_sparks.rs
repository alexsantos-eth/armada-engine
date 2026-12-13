//! The sparks a pickup throws up around the player, in the colours of the item's rarity: little
//! bright voxels that fly off, arc over and fade, like the sparks of the player's wisp.

use iso::items::ItemRarity;
use iso::projection::ProjectionConfig;

use crate::assets::sprites::SpriteDraw;
use crate::effects::fire::{FireSpot, VoxelAt, colour, fade, sort_key, voxel_draw};
use crate::lighting::fire_light::FIRE_LIGHT_HEIGHT;

/// Sparks alive at once.
pub const MAX_SPARKS: usize = 160;

/// Sparks of a pickup: a few for a common one and four more for each step up.
pub fn spark_count(rarity: ItemRarity) -> usize {
    8 + 4 * rarity as usize
}

/// Strength of the lamp of a full burst, as a share of a campfire's.
const SPARK_LIGHT: f64 = 0.6;
/// Summed brightness of the sparks at which the lamp is at full strength.
const FULL_BURST: f64 = 8.0;

/// Blocks per second squared the sparks fall back at.
const GRAVITY: f64 = 1.3;

#[derive(Clone, Copy, Debug)]
struct Spark {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    age_ms: f64,
    life_ms: f64,
    size: f64,
    tones: [u32; 3],
}

/// The sparks in the air, and the ground they sort over. View state: real time, never saved.
#[derive(Clone, Debug)]
pub struct PickupSparks {
    sparks: Vec<Spark>,
    ground: f64,
    at: (f64, f64),
    tint: u32,
    centre: (f64, f64, f64),
    rng: u64,
}

impl Default for PickupSparks {
    fn default() -> Self {
        Self {
            sparks: Vec::new(),
            ground: 0.0,
            at: (0.0, 0.0),
            tint: 0xffffff,
            centre: (0.0, 0.0, 0.0),
            rng: 0x5BA2_C0DE_0000_0001,
        }
    }
}

impl PickupSparks {
    /// Throws the sparks of a pickup of `rarity` from the point (`x`, `y`) in columns, `height`
    /// blocks up, over ground at elevation `ground`.
    pub fn burst(&mut self, rarity: ItemRarity, (x, y): (f64, f64), height: f64, ground: f64) {
        self.ground = ground;
        self.at = (x, y);
        self.centre = (x, y, (ground + height) / 2.0);
        let tones = rarity.spark_tones();
        self.tint = tones[1];
        for _ in 0..spark_count(rarity) {
            if self.sparks.len() >= MAX_SPARKS {
                break;
            }
            let angle = self.unit() * std::f64::consts::TAU;
            let fling = self.range(0.1, 0.8);
            let spark = Spark {
                x: x + self.range(-0.1, 0.1),
                y: y + self.range(-0.1, 0.1),
                z: height + self.range(-0.05, 0.25),
                vx: fling * angle.cos(),
                vy: fling * angle.sin(),
                vz: self.range(0.4, 1.6),
                age_ms: 0.0,
                life_ms: self.range(450.0, 950.0),
                size: self.range(0.02, 0.04),
                tones,
            };
            self.sparks.push(spark);
        }
    }

    /// Moves the sparks by `elapsed_ms` of real time and drops the ones that are over.
    pub fn update(&mut self, elapsed_ms: f64) {
        let dt = elapsed_ms.max(0.0) / 1000.0;
        for spark in &mut self.sparks {
            spark.age_ms += elapsed_ms.max(0.0);
            spark.x += spark.vx * dt;
            spark.y += spark.vy * dt;
            spark.z += spark.vz * dt;
            spark.vz -= GRAVITY * dt;
        }
        self.sparks.retain(|spark| spark.age_ms < spark.life_ms);
    }

    /// Keeps the glow on the player's middle, `z` blocks up, as they move.
    pub fn follow(&mut self, (x, y): (f64, f64), z: f64) {
        self.centre = (x, y, z);
    }

    /// The glow the sparks give off, for the bloom: one lamp at the middle of the player, as strong as the
    /// sparks still alive are bright. `None` once they are all out.
    pub fn lamp(&self) -> Option<FireSpot> {
        if self.sparks.is_empty() {
            return None;
        }
        let bright: f64 = self
            .sparks
            .iter()
            .map(|spark| fade(spark.age_ms, spark.life_ms))
            .sum();
        Some(FireSpot {
            x: self.centre.0,
            y: self.centre.1,
            ground: self.centre.2 - FIRE_LIGHT_HEIGHT,
            light: (SPARK_LIGHT * (bright / FULL_BURST).min(1.0)) as f32,
            steady: true,
            tint: Some(self.tint),
            shadows: false,
        })
    }

    /// Queues the sparks as voxels in the scene's depth order.
    pub fn collect(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>) {
        let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
        let key = sort_key(
            &FireSpot {
                x: self.at.0,
                y: self.at.1,
                ground: self.ground,
                light: 1.0,
                steady: false,
                tint: None,
                shadows: true,
            },
            projection,
        );
        for spark in &self.sparks {
            let alpha = fade(spark.age_ms, spark.life_ms) as f32;
            let shrink = 1.0 - 0.5 * (spark.age_ms / spark.life_ms);
            draws.push(voxel_draw(
                VoxelAt {
                    x: spark.x,
                    y: spark.y,
                    height: spark.z,
                },
                key,
                spark.size * shrink,
                spark.tones.map(|tone| colour(tone, alpha)),
                projection,
                box_height,
            ));
        }
    }

    fn unit(&mut self) -> f64 {
        let mut value = self.rng;
        value ^= value >> 12;
        value ^= value << 25;
        value ^= value >> 27;
        self.rng = value;
        (value.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
}

#[cfg(test)]
#[path = "pickup_sparks.test.rs"]
mod tests;
