//! The sparks a pickup throws up around the player, in the colours of the item's rarity: little
//! bright voxels that fly off, arc over and fade, like the sparks of the player's wisp.

use iso::items::ItemRarity;
use iso::projection::ProjectionConfig;

use crate::assets::sprites::SpriteDraw;
use crate::effects::fire::{FireSpot, VoxelAt, colour, fade, sort_key, voxel_draw};

/// Sparks alive at once.
pub const MAX_SPARKS: usize = 160;

/// Sparks of a pickup: a few for a common one and four more for each step up.
pub fn spark_count(rarity: ItemRarity) -> usize {
    8 + 4 * rarity as usize
}

/// The glow around a spark: layers of `(size as a multiple of the spark's, alpha at full life)`.
const HALO_LAYERS: [(f64, f32); 5] = [
    (9.0, 0.035),
    (7.5, 0.04),
    (6.0, 0.05),
    (4.5, 0.06),
    (3.0, 0.08),
];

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

fn spark_at(spark: &Spark) -> VoxelAt {
    VoxelAt {
        x: spark.x,
        y: spark.y,
        height: spark.z,
    }
}

/// The sparks in the air, and the ground they sort over. View state: real time, never saved.
#[derive(Clone, Debug)]
pub struct PickupSparks {
    sparks: Vec<Spark>,
    ground: f64,
    at: (f64, f64),
    rng: u64,
}

impl Default for PickupSparks {
    fn default() -> Self {
        Self {
            sparks: Vec::new(),
            ground: 0.0,
            at: (0.0, 0.0),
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
        let tones = rarity.spark_tones();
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

    /// Queues the sparks as voxels in the scene's depth order, and as the night falls into `emissive`, the
    /// pass drawn over the graded scene so they shine instead of darkening with it.
    pub fn collect(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let night = night.clamp(0.0, 1.0);
        if night < 1.0 {
            self.queue(projection, draws, 1.0 - night);
        }
        if night > 0.0 {
            self.queue(projection, emissive, night);
        }
    }

    /// Queues the sparks and their glow into `out`, at `share` of their opacity.
    fn queue(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>, share: f32) {
        let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
        let key = sort_key(
            &FireSpot {
                x: self.at.0,
                y: self.at.1,
                ground: self.ground,
                light: 1.0,
                steady: false,
            },
            projection,
        );
        // The glow first, so no spark is veiled by a neighbour's: a few soft layers around each one,
        // in its brightest tone, wide and faint under tight and stronger, so the edge fades out.
        for (scale, strength) in HALO_LAYERS {
            for spark in &self.sparks {
                let alpha = fade(spark.age_ms, spark.life_ms) as f32 * strength * share;
                let shrink = 1.0 - 0.5 * (spark.age_ms / spark.life_ms);
                let glow = colour(spark.tones[0], alpha);
                draws.push(
                    voxel_draw(
                        spark_at(spark),
                        key,
                        spark.size * shrink * scale,
                        [glow; 3],
                        projection,
                        box_height,
                    )
                    .cloud(),
                );
            }
        }
        for spark in &self.sparks {
            let alpha = fade(spark.age_ms, spark.life_ms) as f32 * share;
            let shrink = 1.0 - 0.5 * (spark.age_ms / spark.life_ms);
            draws.push(voxel_draw(
                spark_at(spark),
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
