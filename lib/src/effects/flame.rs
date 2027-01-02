use iso::projection::ProjectionConfig;
use iso::scene_order::DrawKey;
use iso_engine::particles::{AirPoint, GlowShapes, ShineStyle};
use macroquad::prelude::Color;

use crate::assets::sprites::SpriteDraw;
use crate::effects::chunk::{Chunk, TONES, heat_tones};

/// How the lights of the effects are cut.
pub(crate) const SHAPES: GlowShapes = GlowShapes::DEFAULT;
/// How the light around what shines on its own, such as a lantern's glass or a cinder, is drawn.
pub(crate) const SHINE: ShineStyle = ShineStyle::DEFAULT;

/// Red coals at the foot of a fire, and the flames that climb off them at once.
const COALS: usize = 4;
const TONGUES: usize = 9;
/// Milliseconds a flame takes to climb, cool and shrink away.
const CLIMB_MS: f64 = 980.0;
/// Blocks over the ground a flame starts from and how far it climbs.
const CLIMB: (f64, f64) = (0.1, 0.44);
/// How wide a flame gets, in tiles, and by which share of its climb.
const SWELL: (f64, f64) = (0.14, 0.2);
/// How cold a flame is as it starts and as it goes.
const COOLS: (f64, f64) = (0.14, 0.76);
/// How cold a cinder is as it leaves the fire and as it goes.
const CINDER: (f64, f64) = (0.1, 0.72);
/// Radians a cinder turns over in its life.
const TUMBLE: f64 = 5.0;
/// How cold a wisp of ash is as it leaves the fire, and the share of its life it grows for.
const ASH: (f64, f64) = (0.8, 0.25);

/// One block of a fire: where it is from the cell centre and how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flame {
    /// Columns east of the cell centre.
    pub dx: f64,
    /// Columns south of the cell centre.
    pub dy: f64,
    /// Blocks above the ground its middle is.
    pub height: f64,
    /// Its side, in tiles.
    pub size: f64,
    /// How cold it is, from 0 to 1.
    pub cold: f64,
    /// How far it has turned on its foot and tipped over, in radians.
    pub turn: (f64, f64),
}

/// A share from 0 to 1 that is always the same for the same numbers.
fn share(one: f64, other: f64) -> f64 {
    let far = ((one + 1.0) * 12.9898 + other * 78.233).sin() * 43_758.545_3;
    far - far.floor()
}

/// The blocks of a fire at `time_ms`, the hottest last: coals, and flames that climb, cool and shrink away.
pub fn flames(time_ms: f64, phase: f64) -> Vec<Flame> {
    let tau = std::f64::consts::TAU;
    let clock = time_ms / CLIMB_MS + phase * 7.0;
    let mut all: Vec<Flame> = (0..COALS)
        .map(|index| {
            let own = index as f64;
            let angle = (own / COALS as f64 + phase) * tau;
            let beat = (clock * 2.3 + own * 1.7).sin();
            Flame {
                dx: 0.05 * angle.cos(),
                dy: 0.05 * angle.sin(),
                height: 0.06,
                size: 0.085 + 0.006 * beat,
                cold: 0.56 + 0.07 * beat,
                turn: (angle + 0.4, 0.15),
            }
        })
        .collect();
    all.extend((0..TONGUES).map(|index| {
        let turns = clock + index as f64 / TONGUES as f64;
        let (round, done) = (turns.floor(), turns - turns.floor());
        let own = |which: f64| share(round * 3.0 + which, index as f64 + phase);
        let angle = own(0.0) * tau;
        let out = 0.055 * own(1.0).sqrt() * (1.0 - 0.6 * done);
        let sway = 0.022 * done * (clock * 5.0 + own(2.0) * tau).sin();
        let swell = (done / SWELL.1).min(1.0) * (1.0 - done).powf(0.75);
        Flame {
            dx: out * angle.cos() + sway,
            dy: out * angle.sin() - sway,
            height: CLIMB.0 + CLIMB.1 * done * (0.75 + 0.4 * own(3.0)),
            size: SWELL.0 * swell * (0.8 + 0.4 * own(4.0)),
            cold: COOLS.0 + (COOLS.1 - COOLS.0) * done,
            turn: (angle + 1.4 * done, 0.5 * own(2.0) + 0.9 * done),
        }
    }));
    all.sort_by(|a, b| b.cold.total_cmp(&a.cold));
    all
}

/// Queues a whole fire at `at` as light: the campfire's flames at `time_ms`, scaled by `(across, up)`.
pub fn push_fire(
    key: DrawKey,
    at: AirPoint,
    (across, up): (f64, f64),
    (time_ms, phase): (f64, f64),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    for flame in flames(time_ms, phase) {
        let chunk = Chunk {
            at: at.moved(flame.dx * across, flame.dy * across, flame.height * up),
            size: flame.size * across,
            turn: flame.turn,
            seed: phase,
        };
        chunk.push(key, heat_tones(flame.cold, 0.0), projection, out);
    }
}

/// The tones of a cinder that has `spent` that share of its life.
pub(crate) fn cinder_tones(spent: f64) -> [Color; TONES] {
    heat_tones(CINDER.0 + (CINDER.1 - CINDER.0) * spent, 0.0)
}

/// Queues a cinder `size` tiles wide: a tumbling block in `tones`, in its light, that shrinks as it is `spent`.
pub(crate) fn push_cinder(
    (key, at): (DrawKey, AirPoint),
    (size, spent): (f64, f64),
    (tones, seed): ([Color; TONES], f64),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    let left = (1.0 - spent).clamp(0.0, 1.0);
    let size = size * left.sqrt();
    let centre = (at.on_screen(projection), size * projection.tile_width / 2.0);
    SHINE.push_halo(key, centre, left as f32, out);
    let turned = seed * std::f64::consts::TAU + TUMBLE * spent;
    let chunk = Chunk {
        at,
        size,
        turn: (turned, turned * 0.7),
        seed,
    };
    chunk.push(key, tones, projection, out);
}

/// Queues a block of ash up to `size` tiles wide that leaves a fire: it grows, pales and shrinks away.
pub(crate) fn push_ash(
    (key, at): (DrawKey, AirPoint),
    (size, spent): (f64, f64),
    (seed, night): (f64, f32),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    let spent = spent.clamp(0.0, 1.0);
    let swell = (0.4 + 0.6 * spent / ASH.1).min(1.0) * ((1.0 - spent) / (1.0 - ASH.1)).min(1.0);
    let chunk = Chunk {
        at,
        size: size * swell,
        turn: (seed * std::f64::consts::TAU + spent, seed + 1.5 * spent),
        seed,
    };
    let cold = ASH.0 + (1.0 - ASH.0) * (spent * 2.0).min(1.0);
    chunk.push(key, heat_tones(cold, night), projection, out);
}

#[cfg(test)]
#[path = "flame.test.rs"]
mod tests;
