//! The shots in flight: the glowing ember, the sparks it sheds and the light it carries.

use iso::debris::{FALL_STEP, Floor};
use iso::player::DustRandom;
use iso::projectile::{COOLDOWN_MS, Flight, Impact, MAX_SHOTS};
use iso::projection::{GridPoint, ProjectionConfig};

use crate::assets::sprites::SpriteDraw;
use crate::effects::fire::{FireSpot, VoxelAt, colour, fade, sort_key, voxel_draw};

/// Shots whose light reaches the scene at once, the newest first, so they never crowd out the fires.
pub(crate) const MAX_LAMPS: usize = 3;
/// How much of a campfire's light a shot throws while it flies.
const SHOT_LIGHT: f32 = 0.9;
/// Sparks alive at once.
const MAX_SPARKS: usize = 160;
/// Sparks per second a shot sheds in the air.
const TRAIL_RATE: f64 = 70.0;
/// Sparks a landing or a wall throws.
const BURST: usize = 12;
/// A step longer than this is cut, so a stalled frame never flings a shot.
const MAX_STEP_MS: f64 = 50.0;
/// Width of the ember, in tiles, and of its hot core.
const EMBER_SIZE: f64 = 0.22;
const CORE_SIZE: f64 = 0.11;

#[derive(Clone, Copy, Debug)]
struct Spark {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    /// The height it cannot fall below: the top of the column it was shed over.
    floor: f64,
    age_ms: f64,
    life_ms: f64,
    size: f64,
}

/// The shots and their sparks. View state: real time, never saved.
#[derive(Clone, Debug)]
pub(crate) struct Shots {
    flights: Vec<Flight>,
    sparks: Vec<Spark>,
    /// Milliseconds of flight not stepped yet.
    owed_ms: f64,
    /// Milliseconds until the next throw may leave.
    cooldown_ms: f64,
    /// Sparks owed to the trail, fractionally.
    carry: f64,
    thrown: u64,
    rng: DustRandom,
}

impl Default for Shots {
    fn default() -> Self {
        Self {
            flights: Vec::with_capacity(MAX_SHOTS),
            sparks: Vec::with_capacity(MAX_SPARKS),
            owed_ms: 0.0,
            cooldown_ms: 0.0,
            carry: 0.0,
            thrown: 0,
            rng: DustRandom::new(0x5407_F1A5),
        }
    }
}

impl Shots {
    /// How many shots are alive, in the air or glowing on the ground.
    #[cfg(test)]
    pub(crate) fn live(&self) -> usize {
        self.flights.len()
    }

    /// How many sparks are in the air.
    #[cfg(test)]
    pub(crate) fn sparks(&self) -> usize {
        self.sparks.len()
    }

    /// Throws a shot from `from` towards `direction` at `power`; false while the last throw is still
    /// leaving the hand.
    pub(crate) fn throw(&mut self, from: [f64; 3], direction: GridPoint, power: f64) -> bool {
        if self.cooldown_ms > 0.0 {
            return false;
        }
        if self.flights.len() >= MAX_SHOTS {
            self.flights.remove(0);
        }
        self.flights.push(Flight::thrown(from, direction, power));
        self.cooldown_ms = COOLDOWN_MS;
        self.thrown += 1;
        true
    }

    /// Moves every shot and spark by `elapsed_ms` of real time over `ground`.
    pub(crate) fn advance(&mut self, elapsed_ms: f64, ground: &dyn Fn(i32, i32) -> Option<Floor>) {
        let elapsed = elapsed_ms.clamp(0.0, MAX_STEP_MS);
        self.cooldown_ms = (self.cooldown_ms - elapsed).max(0.0);
        self.owed_ms += elapsed;
        let step_ms = FALL_STEP * 1000.0;
        while self.owed_ms >= step_ms {
            self.owed_ms -= step_ms;
            for index in 0..self.flights.len() {
                if let Some(impact) = self.flights[index].step(ground) {
                    let at = self.flights[index].body.at;
                    self.burst(at, impact, ground);
                }
            }
        }
        self.flights.retain(|flight| !flight.spent());
        self.trail(elapsed / 1000.0, ground);
        let dt = elapsed / 1000.0;
        for spark in &mut self.sparks {
            spark.age_ms += elapsed;
            spark.x += spark.vx * dt;
            spark.y += spark.vy * dt;
            spark.vz -= 7.0 * dt;
            spark.z = (spark.z + spark.vz * dt).max(spark.floor);
        }
        self.sparks.retain(|spark| spark.age_ms < spark.life_ms);
    }

    /// The lamps the shots hold up, the newest first and at most [`MAX_LAMPS`].
    pub(crate) fn lamps(&self) -> Vec<FireSpot> {
        self.flights
            .iter()
            .rev()
            .take(MAX_LAMPS)
            .map(|flight| FireSpot {
                x: flight.body.at[0],
                y: flight.body.at[1],
                ground: flight.body.at[2] - 0.1,
                light: SHOT_LIGHT * flight.glow() as f32,
                steady: true,
            })
            .collect()
    }

    /// Queues every ember and spark as voxels in the scene's depth order.
    pub(crate) fn collect(&self, projection: ProjectionConfig, draws: &mut Vec<SpriteDraw>) {
        let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
        for flight in &self.flights {
            let at = flight.body.at;
            let glow = flight.glow();
            let key = sort_key(
                &FireSpot {
                    x: at[0],
                    y: at[1],
                    ground: at[2],
                    light: 1.0,
                    steady: false,
                },
                projection,
            );
            let alpha = (0.35 + 0.65 * glow) as f32;
            let hot = |rgb: [u32; 3], size: f64| {
                voxel_draw(
                    VoxelAt {
                        x: at[0],
                        y: at[1],
                        height: at[2],
                    },
                    key,
                    size * (0.5 + 0.5 * glow),
                    rgb.map(|c| colour(c, alpha)),
                    projection,
                    box_height,
                )
            };
            draws.push(hot([0xff9a30, 0xe86a1c, 0xb84a14], EMBER_SIZE));
            draws.push(hot([0xfff0b0, 0xffd870, 0xffc050], CORE_SIZE));
        }
        for spark in &self.sparks {
            let alpha = fade(spark.age_ms, spark.life_ms) as f32;
            let shrink = 1.0 - 0.5 * (spark.age_ms / spark.life_ms);
            let key = sort_key(
                &FireSpot {
                    x: spark.x,
                    y: spark.y,
                    ground: spark.floor,
                    light: 1.0,
                    steady: false,
                },
                projection,
            );
            draws.push(voxel_draw(
                VoxelAt {
                    x: spark.x,
                    y: spark.y,
                    height: spark.z,
                },
                key,
                spark.size * shrink,
                [0xffe58au32, 0xffb040, 0xe57a20].map(|c| colour(c, alpha)),
                projection,
                box_height,
            ));
        }
    }

    /// Sheds the sparks of the trail off every shot still moving.
    fn trail(&mut self, dt: f64, ground: &dyn Fn(i32, i32) -> Option<Floor>) {
        self.carry += TRAIL_RATE * dt;
        let moving: Vec<[f64; 3]> = self
            .flights
            .iter()
            .filter(|flight| !flight.body.resting)
            .map(|flight| flight.body.at)
            .collect();
        while self.carry >= 1.0 {
            self.carry -= 1.0;
            for at in &moving {
                self.shed(*at, 0.5, 0.3, ground);
            }
        }
    }

    /// The sparks a shot throws where it struck: more and harder than the trail's.
    fn burst(&mut self, at: [f64; 3], impact: Impact, ground: &dyn Fn(i32, i32) -> Option<Floor>) {
        let (fling, lift) = match impact {
            Impact::Ground => (1.6, 2.4),
            Impact::Wall => (2.4, 1.6),
        };
        for _ in 0..BURST {
            self.shed(at, fling, lift, ground);
        }
    }

    fn shed(
        &mut self,
        at: [f64; 3],
        fling: f64,
        lift: f64,
        ground: &dyn Fn(i32, i32) -> Option<Floor>,
    ) {
        if self.sparks.len() >= MAX_SPARKS {
            return;
        }
        let floor = ground(at[0].floor() as i32, at[1].floor() as i32).map_or(at[2], |f| f.top);
        let angle = self.rng.roll() * std::f64::consts::TAU;
        let push = self.rng.roll() * fling;
        let spark = Spark {
            x: at[0],
            y: at[1],
            z: at[2],
            vx: push * angle.cos(),
            vy: push * angle.sin(),
            vz: 0.2 + self.rng.roll() * lift,
            floor,
            age_ms: 0.0,
            life_ms: 300.0 + self.rng.roll() * 500.0,
            size: 0.02 + self.rng.roll() * 0.026,
        };
        self.sparks.push(spark);
    }
}

#[cfg(test)]
#[path = "view.test.rs"]
mod tests;
