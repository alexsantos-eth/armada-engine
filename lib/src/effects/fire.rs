use iso::projection::ProjectionConfig;
use iso::scene_order::DrawKey;
use iso_engine::particles::{
    AirPoint, Births, Flight, Mote, Scatter, SparkStyle, Swarm, light_by_day,
};

use crate::assets::sprites::{SpriteDraw, scene_key};
use crate::effects::flame::{cinder_tones, push_ash, push_cinder, push_fire};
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
/// How wide a spark is as it leaves the fire, and a wisp of smoke at its widest, in tiles.
const SPARK_SIZE: f64 = 0.032;
const SMOKE_SIZE: f64 = 0.085;

/// The light around a point of fire of the fight.
pub(crate) const SPARK: SparkStyle = SparkStyle::DEFAULT;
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

    /// Queues the flames of every fire in `spots` and every spark and wisp as light: with the scene by day.
    pub fn collect(
        &self,
        spots: &[FireSpot],
        time_ms: f64,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let from = emissive.len();
        for ember in self
            .embers
            .iter()
            .filter(|one| one.kind.kind == EmberKind::Smoke)
        {
            let own = (sort_key(&ember.kind.source, projection), ember.at);
            let size = SMOKE_SIZE * (0.75 + 0.5 * ember.phase);
            let look = (size, ember.spent());
            push_ash(own, look, (ember.phase, night), projection, emissive);
        }
        for spot in spots {
            let at = AirPoint {
                x: spot.x,
                y: spot.y,
                height: spot.ground,
            };
            push_fire(
                sort_key(spot, projection),
                at,
                (1.0, 1.0),
                (time_ms, spot.phase()),
                projection,
                emissive,
            );
        }
        for ember in self
            .embers
            .iter()
            .filter(|one| one.kind.kind == EmberKind::Spark)
        {
            let own = (sort_key(&ember.kind.source, projection), ember.at);
            let spent = ember.spent();
            let look = (cinder_tones(spent), ember.phase);
            push_cinder(own, (SPARK_SIZE, spent), look, projection, emissive);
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
