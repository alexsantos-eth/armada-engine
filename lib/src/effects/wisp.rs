use iso::projection::ProjectionConfig;
use iso_engine::particles::{AirPoint, Births, Flight, Mote, Scatter, Swarm, light_by_day};

use crate::assets::sprites::SpriteDraw;
use crate::effects::chunk::{Chunk, heat_tones};
use crate::effects::fire::{FireSpot, sort_key};
use crate::effects::flame::{SHINE, cinder_tones, flames, push_cinder};

/// Blocks above the player's feet the wisp floats around: about its head.
pub const WISP_HEAD: f64 = 0.45;
/// Sparks alive at once.
pub const MAX_SPARKS: usize = 120;
/// How much of a campfire's light the wisp throws at rest.
pub const WISP_LIGHT: f32 = 0.85;
/// Sparks per second it sheds while it drifts.
const TRAIL_RATE: f64 = 30.0;
/// Seconds one lap around the player takes, and how wide it is, in columns.
const LAP_SECONDS: f64 = 3.0;
const LAP_RADIUS: f64 = 0.5;
/// Milliseconds between one lap or dart and the next, from the end of the last.
const NEXT_EVENT_MS: (f64, f64) = (5000.0, 10000.0);
/// Columns per second under which the player counts as standing still for the wisp's antics.
const CALM_SPEED: f64 = 0.45;
/// How soon after the player stops the wisp may start one, at the earliest, in milliseconds.
const SETTLE_MS: f64 = 2500.0;
/// Scale of the flame next to a campfire's.
const FLAME_SCALE: f64 = 0.55;
/// A step longer than this is cut, so a stalled frame never flings the wisp.
const MAX_STEP_MS: f64 = 50.0;
/// Past this many columns from its target it jumps there instead of chasing.
const SNAP_DISTANCE: f64 = 4.0;
/// How hard it is pulled to where it fights, and the share of the swing it keeps there.
const HUNT_PULL: (f64, f64) = (620.0, 0.9);
/// Sparks per second it sheds while it fights.
const HUNT_RATE: f64 = 130.0;
/// How fast its flame swells and calms down, a second.
const HEAT_RATE: f64 = 14.0;

/// Where the player is: its column point and the blocks above elevation zero of its head.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Anchor {
    pub x: f64,
    pub y: f64,
    pub head: f64,
}

/// Where the wisp goes while it fights: a point in columns and blocks, and how big its flame burns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hunt {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub heat: f64,
}

/// What the wisp is up to: mostly it trails behind the player.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Mode {
    Follow,
    /// One slow lap around the player, from angle `start`, `progress` of the way round.
    Lap {
        start: f64,
        progress: f64,
    },
    Dart,
    /// A few small bounces towards `dir`, as if calling the player that way.
    Hop {
        dir: (f64, f64),
        left: u8,
        next_ms: f64,
    },
}

/// How its sparks sink.
const SPARK_FALL: Flight = Flight {
    gravity: 0.25,
    ..Flight::DEFAULT
};
/// How much wider than a campfire's its flames are for their height.
const STOUT: f64 = 1.3;
/// Its heart: how wide it is next to its flames, how cold, and how fast it turns, in radians a second.
const HEART: (f64, f64, f64) = (0.12, 0.4, 1.1);

/// The wisp and its trail. View state: real time, never saved.
#[derive(Clone, Debug)]
pub struct Wisp {
    x: f64,
    y: f64,
    z: f64,
    vx: f64,
    vy: f64,
    vz: f64,
    heading: (f64, f64),
    speed: f64,
    last_anchor: Option<(f64, f64)>,
    mode: Mode,
    clock_ms: f64,
    event_in_ms: f64,
    dart_left_ms: f64,
    dart_to: (f64, f64, f64),
    ground: f64,
    born: bool,
    /// Its sparks, by their width in tiles.
    sparks: Swarm<f64>,
    /// Where it fights this frame, if it does.
    hunt: Option<Hunt>,
    /// How big its flame burns against its usual size.
    heat: f64,
    births: Births,
    scatter: Scatter,
}

impl Default for Wisp {
    fn default() -> Self {
        Self::new(0x57A1_F00D_0000_0001)
    }
}

impl Wisp {
    pub fn new(seed: u64) -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            vx: 0.0,
            vy: 0.0,
            vz: 0.0,
            heading: (0.7, 0.7),
            speed: 0.0,
            last_anchor: None,
            mode: Mode::Follow,
            clock_ms: 0.0,
            event_in_ms: 4000.0,
            dart_left_ms: 0.0,
            dart_to: (0.0, 0.0, 0.0),
            ground: 0.0,
            born: false,
            sparks: Swarm::new(MAX_SPARKS),
            hunt: None,
            heat: 1.0,
            births: Births::default(),
            scatter: Scatter::new(seed),
        }
    }

    /// The lamp it is: constant, with no pulse and no boost when it darts.
    pub fn lamp(&self) -> FireSpot {
        FireSpot {
            x: self.x,
            y: self.y,
            ground: self.z - 0.28,
            light: WISP_LIGHT,
            steady: true,
            cold: false,
        }
    }

    /// Sends the wisp to fight, or back to the player with `None`; it holds until the next call.
    pub fn send(&mut self, hunt: Option<Hunt>) {
        self.hunt = hunt;
        if hunt.is_some() {
            self.mode = Mode::Follow;
            self.event_in_ms = self.event_in_ms.max(SETTLE_MS);
        }
    }

    /// Moves the wisp and its sparks by `elapsed_ms` of real time, chasing `anchor`.
    pub fn update(&mut self, elapsed_ms: f64, anchor: Anchor) {
        let elapsed = elapsed_ms.clamp(0.0, MAX_STEP_MS);
        let dt = elapsed / 1000.0;
        self.ground = anchor.head;
        let far = (self.x - anchor.x).hypot(self.y - anchor.y) > SNAP_DISTANCE;
        if !self.born || far && self.hunt.is_none() {
            self.born = true;
            self.x = anchor.x;
            self.y = anchor.y;
            self.z = anchor.head + 0.25;
            self.vx = 0.0;
            self.vy = 0.0;
            self.vz = 0.0;
        }
        self.clock_ms += elapsed;
        let t = self.clock_ms / 1000.0;
        self.steer(anchor, dt);
        let behind = (
            anchor.x - self.heading.0 * 0.5,
            anchor.y - self.heading.1 * 0.5,
        );
        let sway = 0.09 * (t * 1.3).sin();
        let bob = anchor.head + 0.2 + 0.08 * (t * 2.1 + 1.0).sin() + 0.03 * (t * 4.7).sin();
        let mut target = (
            behind.0 - self.heading.1 * sway,
            behind.1 + self.heading.0 * sway,
            bob,
        );
        let mut stiffness = 9.0;
        let calm = self.speed < CALM_SPEED;
        if calm {
            self.event_in_ms -= elapsed;
        } else {
            self.event_in_ms = self.event_in_ms.max(SETTLE_MS);
            if self.mode != Mode::Follow {
                self.mode = Mode::Follow;
            }
        }
        match self.mode {
            Mode::Follow => {
                if self.event_in_ms <= 0.0 {
                    match self.scatter.unit() {
                        r if r < 0.4 => self.start_lap(),
                        r if r < 0.65 => self.start_dart(),
                        _ => self.start_hops(),
                    }
                }
            }
            Mode::Hop { dir, left, next_ms } => {
                target.0 += dir.0 * 0.22;
                target.1 += dir.1 * 0.22;
                let next_ms = next_ms - elapsed;
                self.mode = if next_ms > 0.0 {
                    Mode::Hop { dir, left, next_ms }
                } else if left > 0 {
                    self.vz += 1.9;
                    self.vx += dir.0 * 0.5;
                    self.vy += dir.1 * 0.5;
                    for _ in 0..3 {
                        self.spawn(0.5);
                    }
                    Mode::Hop {
                        dir,
                        left: left - 1,
                        next_ms: 330.0,
                    }
                } else {
                    self.event_in_ms = self.scatter.range(NEXT_EVENT_MS.0, NEXT_EVENT_MS.1);
                    Mode::Follow
                };
            }
            Mode::Lap { start, progress } => {
                let progress = progress + dt / LAP_SECONDS;
                let angle = start + progress * std::f64::consts::TAU;
                target = (
                    anchor.x + LAP_RADIUS * angle.cos(),
                    anchor.y + LAP_RADIUS * angle.sin(),
                    bob + 0.05,
                );
                stiffness = 11.0;
                self.mode = if progress >= 1.0 {
                    self.event_in_ms = self.scatter.range(NEXT_EVENT_MS.0, NEXT_EVENT_MS.1);
                    Mode::Follow
                } else {
                    Mode::Lap { start, progress }
                };
            }
            Mode::Dart => {
                self.dart_left_ms -= elapsed;
                target = self.dart_to;
                stiffness = 26.0;
                if self.dart_left_ms <= 0.0 {
                    self.event_in_ms = self.scatter.range(NEXT_EVENT_MS.0, NEXT_EVENT_MS.1);
                    self.mode = Mode::Follow;
                }
            }
        }
        let mut swing = 0.42;
        if let Some(hunt) = self.hunt {
            target = (hunt.x, hunt.y, hunt.z);
            (stiffness, swing) = HUNT_PULL;
        }
        let heat = self.hunt.map_or(1.0, |hunt| hunt.heat);
        self.heat += (heat - self.heat) * (HEAT_RATE * dt).min(1.0);
        let damping = 2.0 * f64::sqrt(stiffness) * swing;
        let pull = |to: f64, at: f64, v: f64| stiffness * (to - at) - damping * v;
        self.vx += pull(target.0, self.x, self.vx) * dt;
        self.vy += pull(target.1, self.y, self.vy) * dt;
        self.vz += pull(target.2, self.z, self.vz) * dt;
        self.x += self.vx * dt;
        self.y += self.vy * dt;
        self.z += self.vz * dt;
        self.shed(dt);
        self.sparks.fly(elapsed, &SPARK_FALL);
    }

    /// Queues the flame, its glow and the sparks as light: in the scene by day.
    pub fn collect(
        &self,
        time_ms: f64,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        if !self.born {
            return;
        }
        let from = emissive.len();
        let key = sort_key(
            &FireSpot {
                x: self.x,
                y: self.y,
                ground: self.ground,
                light: 1.0,
                steady: false,
                cold: false,
            },
            projection,
        );
        let glow = 0.75 + 0.25 * (self.clock_ms / 60.0).sin();
        let middle = AirPoint {
            x: self.x,
            y: self.y,
            height: self.z,
        };
        let centre = middle.moved(0.0, 0.0, 0.08).on_screen(projection);
        let radius = 0.06 * projection.tile_width;
        SHINE.push_halo(key, (centre, radius), glow as f32, emissive);
        let scale = FLAME_SCALE * self.heat;
        for spark in &self.sparks {
            let spent = spark.spent();
            let look = (cinder_tones(spent), spark.phase);
            let size = (spark.kind, spent);
            push_cinder((key, spark.at), size, look, projection, emissive);
        }
        let mut push = |at: AirPoint, size: f64, turn: (f64, f64), cold: f64| {
            let chunk = Chunk {
                at,
                size: size * scale * STOUT,
                turn,
                seed: 0.37,
            };
            chunk.push(key, heat_tones(cold, 0.0), projection, emissive);
        };
        let turned = self.clock_ms / 1000.0 * HEART.2;
        push(middle, HEART.0, (turned, 0.3 * turned.sin()), HEART.1);
        for flame in flames(time_ms, 0.37) {
            let rise = flame.height * scale - 0.08;
            let at = middle.moved(flame.dx * scale, flame.dy * scale, rise);
            push(at, flame.size, flame.turn, flame.cold);
        }
        light_by_day((draws, emissive), from, night);
    }

    /// Picks where the next dart goes, a short way off, and nudges the wisp towards it.
    fn start_dart(&mut self) {
        let angle = self.scatter.angle();
        let reach = self.scatter.range(0.12, 0.25);
        self.dart_to = (
            self.x + reach * angle.cos(),
            self.y + reach * angle.sin(),
            self.z + self.scatter.range(0.0, 0.12),
        );
        self.dart_left_ms = self.scatter.range(320.0, 480.0);
        self.mode = Mode::Dart;
        self.vx += 0.7 * angle.cos();
        self.vy += 0.7 * angle.sin();
        for _ in 0..4 {
            self.spawn(0.5);
        }
    }

    /// Starts two or three little hops towards a direction, to call the player that way.
    fn start_hops(&mut self) {
        let angle = self.scatter.angle();
        let left = 1 + (self.scatter.unit() * 2.0) as u8;
        self.mode = Mode::Hop {
            dir: (angle.cos(), angle.sin()),
            left,
            next_ms: 0.0,
        };
    }

    /// Starts one calm lap around the player, from where the wisp is now.
    fn start_lap(&mut self) {
        let anchor = self.last_anchor.unwrap_or((self.x, self.y));
        let start = (self.y - anchor.1).atan2(self.x - anchor.0);
        self.mode = Mode::Lap {
            start,
            progress: 0.0,
        };
    }

    /// Follows which way the player is heading, so the wisp can keep to its back.
    fn steer(&mut self, anchor: Anchor, dt: f64) {
        if let Some(last) = self.last_anchor {
            let (dx, dy) = (anchor.x - last.0, anchor.y - last.1);
            let moved = dx.hypot(dy);
            if dt > 0.0 {
                self.speed += (moved / dt - self.speed) * 0.15;
            }
            if moved > 0.003 {
                let blend = 0.08;
                let heading = (
                    self.heading.0 + (dx / moved - self.heading.0) * blend,
                    self.heading.1 + (dy / moved - self.heading.1) * blend,
                );
                let length = heading.0.hypot(heading.1).max(1e-6);
                self.heading = (heading.0 / length, heading.1 / length);
            }
        }
        self.last_anchor = Some((anchor.x, anchor.y));
    }

    /// Lets the wisp shed its share of trail sparks over `dt` seconds.
    fn shed(&mut self, dt: f64) {
        let rate = if self.hunt.is_some() {
            HUNT_RATE
        } else {
            TRAIL_RATE
        };
        self.births.owe(rate * dt);
        while self.births.take() {
            self.spawn(0.35);
        }
    }

    /// Throws one spark off the wisp, flung at up to `speed` columns per second.
    fn spawn(&mut self, speed: f64) {
        if self.sparks.is_full() {
            return;
        }
        let chance = &mut self.scatter;
        let angle = chance.angle();
        let fling = chance.unit() * speed;
        let at = AirPoint {
            x: self.x + chance.range(-0.02, 0.02),
            y: self.y + chance.range(-0.02, 0.02),
            height: self.z + chance.range(-0.02, 0.1),
        };
        let speed = [
            self.vx * 0.2 + fling * angle.cos(),
            self.vy * 0.2 + fling * angle.sin(),
            chance.range(0.05, 0.4),
        ];
        let life_ms = chance.range(350.0, 900.0);
        self.sparks.throw(Mote {
            kind: chance.range(0.022, 0.046),
            at,
            speed,
            age_ms: 0.0,
            life_ms,
            phase: chance.unit(),
        });
    }
}

#[cfg(test)]
#[path = "wisp.test.rs"]
mod tests;
