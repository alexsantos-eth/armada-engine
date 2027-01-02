use iso::projection::ProjectionConfig;
use iso::scene_order::DrawKey;
use iso_engine::particles::{
    AirPoint, Births, Flight, Mote, Scatter, SparkStyle, Swarm, cube_draw, light_by_day, tone,
};
use macroquad::prelude::Color;

use crate::assets::sprites::{SpriteDraw, scene_key};
use crate::game::config::ENTITY_LAYER;

/// Every spark and wisp of smoke alive at once, across all fires.
pub const MAX_EMBERS: usize = 160;
/// Sparks per second off one fire.
const SPARK_RATE: f64 = 4.5;
/// Wisps of smoke per second off one fire.
const SMOKE_RATE: f64 = 2.4;
/// Blocks above the ground the sparks and the smoke start from: the tip of the flames.
const FLAME_TOP: f64 = 0.42;
/// Blocks per second a spark climbs.
const SPARK_RISE: f64 = 0.85;
/// Blocks per second a wisp of smoke climbs.
const SMOKE_RISE: f64 = 0.42;
/// How far smoke leans downwind, in columns per second.
const SMOKE_DRIFT: (f64, f64) = (0.10, 0.09);
/// Alpha of a wisp of smoke as it leaves the flames; it thins out as it spreads.
const SMOKE_ALPHA: f64 = 0.42;
/// How much of its alpha smoke keeps at night, when it barely shows against the dark.
const SMOKE_AT_NIGHT: f64 = 0.55;
/// The share of its life a wisp of smoke keeps the warm light of the fire under it.
const SMOKE_WARM: f64 = 0.3;

/// How every spark looks, off a fire, a torch or the wisp.
pub(crate) const SPARK: SparkStyle = SparkStyle::DEFAULT;
/// The tones of a spark's point and of its streak.
pub(crate) const SPARK_TONES: (Color, Color) =
    (Color::from_hex(0xffe08a), Color::from_hex(0xffa638));
/// How a spark wavers as it climbs.
const SPARK_FLIGHT: Flight = Flight {
    waver: (0.12, 0.12),
    waver_ms: 90.0,
    ..Flight::DEFAULT
};
/// How smoke sways as it climbs, off a fire or off anything else.
pub(crate) const SMOKE_FLIGHT: Flight = Flight {
    waver: (0.035, 0.035),
    waver_ms: 520.0,
    ..Flight::DEFAULT
};
/// Milliseconds sparks and smoke take to appear and to go.
pub(crate) const EMBER_EDGE_MS: f64 = 350.0;

/// A fire burning on a column: its cell centre in columns and the ground under it in blocks.
pub type FireSpot = iso_engine::lights::LampSpot;

/// The kinds of thing a fire throws off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum EmberKind {
    Spark,
    Smoke,
}

/// What a mote of a fire is, and the fire it came from: it sorts in depth as that fire does, wherever it drifts.
#[derive(Clone, Copy, Debug)]
struct Ember {
    kind: EmberKind,
    source: FireSpot,
}

/// The sparks and smoke of every fire in view. View state: real time, never saved.
#[derive(Clone, Debug)]
pub struct Fire {
    embers: Swarm<Ember>,
    scatter: Scatter,
    sparks: Births,
    smoke: Births,
}

impl Default for Fire {
    fn default() -> Self {
        Self::new(0xC0FF_EE15_F1AE_0001)
    }
}

impl Fire {
    /// The empty fire swarm; the scatter of what it throws off comes from `seed`.
    pub fn new(seed: u64) -> Self {
        Self {
            embers: Swarm::new(MAX_EMBERS),
            scatter: Scatter::new(seed),
            sparks: Births::default(),
            smoke: Births::default(),
        }
    }

    /// How many sparks and wisps are in the air.
    pub fn live(&self) -> usize {
        self.embers.len()
    }

    /// Ages every spark and wisp by `elapsed_ms` of real time, drops the spent ones and lets each fire.
    pub fn update(&mut self, elapsed_ms: f64, spots: &[FireSpot]) {
        self.embers.advance(elapsed_ms, |ember, seconds| {
            let flight = match ember.kind.kind {
                EmberKind::Spark => &SPARK_FLIGHT,
                EmberKind::Smoke => &SMOKE_FLIGHT,
            };
            ember.fly(flight, seconds);
        });
        let dt = elapsed_ms.max(0.0) / 1000.0;
        if spots.is_empty() || dt <= 0.0 {
            return;
        }
        let count = spots.len() as f64;
        self.sparks.owe(SPARK_RATE * count * dt);
        self.smoke.owe(SMOKE_RATE * count * dt);
        while self.sparks.take() {
            self.throw(EmberKind::Spark, spots);
        }
        while self.smoke.take() {
            self.throw(EmberKind::Smoke, spots);
        }
    }

    /// Queues the flames of every fire in `spots` and every spark and wisp as voxels in the scene's depth order.
    pub fn collect(
        &self,
        spots: &[FireSpot],
        time_ms: f64,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let from = emissive.len();
        for spot in spots {
            let at = AirPoint {
                x: spot.x,
                y: spot.y,
                height: spot.ground,
            };
            crate::effects::flame::push_fire(
                sort_key(spot, projection),
                at,
                (1.0, 1.0),
                (time_ms, spot.phase()),
                projection,
                emissive,
            );
        }
        for ember in &self.embers {
            let fade = ember.fade(EMBER_EDGE_MS);
            let key = sort_key(&ember.kind.source, projection);
            match ember.kind.kind {
                EmberKind::Spark => {
                    let glow = (fade * spark_glow(ember.age_ms, ember.phase)) as f32;
                    SPARK.push(
                        key,
                        (ember.at, 0.02),
                        SPARK_TONES,
                        glow,
                        projection,
                        emissive,
                    );
                }
                EmberKind::Smoke => {
                    let grow = ember.spent();
                    let size = 0.05 + 0.15 * grow;
                    let colours = smoke_colours(grow, fade, night);
                    draws.push(cube_draw(key, (ember.at, size), colours, projection).cloud());
                }
            }
        }
        light_by_day((draws, emissive), from, night);
    }

    /// Throws one `kind` of ember off a random fire of `spots`, if there is room for it.
    fn throw(&mut self, kind: EmberKind, spots: &[FireSpot]) {
        if self.embers.is_full() {
            return;
        }
        let chance = &mut self.scatter;
        let Some(&source) = chance.pick(spots) else {
            return;
        };
        let angle = chance.angle();
        let reach = chance.unit() * 0.08;
        let phase = chance.unit();
        let (speed, life_ms) = match kind {
            EmberKind::Spark => {
                let aside = [chance.range(-0.25, 0.25), chance.range(-0.25, 0.25)];
                let speed = [aside[0], aside[1], SPARK_RISE];
                (speed, chance.range(650.0, 1300.0))
            }
            EmberKind::Smoke => {
                let x = SMOKE_DRIFT.0 * chance.range(0.6, 1.4);
                let y = SMOKE_DRIFT.1 * chance.range(0.6, 1.4);
                ([x, y, SMOKE_RISE], chance.range(2200.0, 3300.0))
            }
        };
        self.embers.throw(Mote {
            kind: Ember { kind, source },
            at: AirPoint {
                x: source.x + reach * angle.cos(),
                y: source.y + reach * angle.sin(),
                height: source.ground + FLAME_TOP,
            },
            speed,
            age_ms: 0.0,
            life_ms,
            phase,
        });
    }
}

/// The share of its light a glimmering spark gives at `age_ms`.
pub(crate) fn spark_glow(age_ms: f64, phase: f64) -> f64 {
    0.6 + 0.4 * (age_ms / 70.0 + phase * std::f64::consts::TAU).sin()
}

/// The colours of a wisp of smoke `grow` of the way through its life at `fade` of its alpha.
pub(crate) fn smoke_colours(grow: f64, fade: f64, night: f32) -> [Color; 3] {
    let warm = (1.0 - grow / SMOKE_WARM).clamp(0.0, 1.0) as f32;
    let night = f64::from(night.clamp(0.0, 1.0));
    let alpha = fade * SMOKE_ALPHA * (1.0 - 0.6 * grow) * (1.0 - (1.0 - SMOKE_AT_NIGHT) * night);
    [
        (0xc2bbb4u32, 0xffc07a),
        (0xa59e97, 0xf29a58),
        (0x8a847e, 0xd97c44),
    ]
    .map(|(grey, hot)| {
        let (grey, hot) = (tone(grey, 1.0), tone(hot, 1.0));
        let mix = |a: f32, b: f32| a + (b - a) * warm;
        Color::new(
            mix(grey.r, hot.r),
            mix(grey.g, hot.g),
            mix(grey.b, hot.b),
            alpha as f32,
        )
    })
}

/// The depth key every flame, spark and wisp of a fire shares: exactly the sprite's own.
pub(crate) fn sort_key(spot: &FireSpot, projection: ProjectionConfig) -> DrawKey {
    scene_key(
        spot.x,
        spot.y,
        spot.ground,
        ENTITY_LAYER,
        projection.tile_height,
    )
}

#[cfg(test)]
#[path = "fire.test.rs"]
mod tests;
