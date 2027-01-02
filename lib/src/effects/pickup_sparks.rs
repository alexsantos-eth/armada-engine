use iso::items::ItemRarity;
use iso::projection::ProjectionConfig;
use iso_engine::particles::{
    AirPoint, Flight, Mote, Scatter, Swarm, light_by_day, push_glow, tone,
};

use crate::assets::sprites::SpriteDraw;
use crate::effects::fire::{EMBER_EDGE_MS, FireSpot, sort_key};
use crate::effects::flame::SHAPES;

/// Sparks alive at once.
pub const MAX_SPARKS: usize = 160;

/// Sparks of a pickup: a few for a common one and four more for each step up.
pub fn spark_count(rarity: ItemRarity) -> usize {
    8 + 4 * rarity as usize
}

/// The halo round a spark, as a multiple of its radius, and how strong it is.
const HALO: f64 = 4.0;
const HALO_ALPHA: f32 = 0.3;
/// How far the arms of a spark's glint reach, as a multiple of its radius.
const GLINT: f64 = 3.2;

/// How the sparks fall back.
const FALL: Flight = Flight {
    gravity: 1.3,
    ..Flight::DEFAULT
};

/// The look of a spark: how wide it is, in tiles, and its tones.
#[derive(Clone, Copy, Debug)]
struct Spark {
    size: f64,
    tones: [u32; 3],
}

/// The sparks in the air, and the ground they sort over. View state: real time, never saved.
#[derive(Clone, Debug)]
pub struct PickupSparks {
    sparks: Swarm<Spark>,
    ground: f64,
    at: (f64, f64),
    scatter: Scatter,
}

impl Default for PickupSparks {
    fn default() -> Self {
        Self {
            sparks: Swarm::new(MAX_SPARKS),
            ground: 0.0,
            at: (0.0, 0.0),
            scatter: Scatter::new(0x5BA2_C0DE_0000_0001),
        }
    }
}

impl PickupSparks {
    /// Throws the sparks of a pickup of `rarity` from the point (`x`, `y`) in columns, `height` blocks up.
    pub fn burst(&mut self, rarity: ItemRarity, (x, y): (f64, f64), height: f64, ground: f64) {
        self.ground = ground;
        self.at = (x, y);
        let tones = rarity.spark_tones();
        for _ in 0..spark_count(rarity) {
            if self.sparks.is_full() {
                break;
            }
            let chance = &mut self.scatter;
            let angle = chance.angle();
            let fling = chance.range(0.1, 0.8);
            let at = AirPoint {
                x: x + chance.range(-0.1, 0.1),
                y: y + chance.range(-0.1, 0.1),
                height: height + chance.range(-0.05, 0.25),
            };
            let climb = chance.range(0.4, 1.6);
            let life_ms = chance.range(450.0, 950.0);
            let size = chance.range(0.02, 0.04);
            self.sparks.throw(Mote {
                kind: Spark { size, tones },
                at,
                speed: [fling * angle.cos(), fling * angle.sin(), climb],
                age_ms: 0.0,
                life_ms,
                phase: 0.0,
            });
        }
    }

    /// Moves the sparks by `elapsed_ms` of real time and drops the ones that are over.
    pub fn update(&mut self, elapsed_ms: f64) {
        self.sparks.fly(elapsed_ms, &FALL);
    }

    /// Queues the sparks as light: with the scene by day, and once night falls into `emissive`.
    pub fn collect(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let from = emissive.len();
        self.queue(projection, emissive);
        light_by_day((draws, emissive), from, night);
    }

    /// Queues each spark (halo, glint and core) into `draws`.
    fn queue(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>) {
        let key = sort_key(
            &FireSpot {
                x: self.at.0,
                y: self.at.1,
                ground: self.ground,
                light: 1.0,
                steady: false,
                cold: false,
            },
            projection,
        );
        for spark in &self.sparks {
            let Spark { size, tones } = spark.kind;
            let alpha = spark.fade(EMBER_EDGE_MS) as f32;
            if alpha <= 0.0 {
                continue;
            }
            let life = spark.spent();
            let centre = spark.at.on_screen(projection);
            let radius = size * (1.0 - 0.5 * life) * projection.tile_width / 2.0;
            let twinkle = 0.75 + 0.25 * (spark.age_ms / 55.0 + size * 300.0).sin();
            let halo = SHAPES.spot(centre, (radius * HALO, radius * HALO), 1.0);
            push_glow(key, halo, tone(tones[1], alpha * HALO_ALPHA), draws);
            let turn = size * 40.0 + spark.age_ms / 900.0;
            let glint = SHAPES.star(centre, radius * GLINT * twinkle, turn);
            push_glow(key, glint, tone(tones[0], alpha), draws);
            let core = SHAPES.dot(centre, (radius * 0.55, radius * 0.55));
            push_glow(key, core, tone(tones[0], alpha), draws);
        }
    }
}

#[cfg(test)]
#[path = "pickup_sparks.test.rs"]
mod tests;
