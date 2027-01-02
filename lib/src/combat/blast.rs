use std::f64::consts::TAU;

use iso::projection::ProjectionConfig;
use iso_engine::particles::{AirPoint, Scatter, push_glow, tone as colour};
use macroquad::prelude::Color;

use crate::assets::sprites::{GlowQuad, SpriteDraw};
use crate::effects::chunk::{Chunk, clay_tones, darkened, heat_tones};
use crate::effects::flame::{SHAPES, push_fire};

use super::fx::key_of;

/// Milliseconds until nothing is left of a blast, its mark on the ground included.
const LIFE_MS: f64 = 3400.0;
/// Blocks a second squared its stones fall at.
const GRAVITY: f64 = 9.0;
/// How wide it looks against the columns it reaches, and the widest it gets, in columns.
const LOOKS: f64 = 0.74;
const WIDEST: f64 = 2.0;
/// The spikes of light it opens with, how long they last and how long they take to open, in milliseconds.
const RAYS: usize = 17;
const RAY_MS: (f64, f64) = (270.0, 70.0);
/// The tones of a spike, from its edge to its heart.
const RAY_TONES: [(u32, f64); 2] = [(0xffee7a, 1.0), (0xfffdec, 0.5)];
/// The big puffs of fire, the lumps stuck to each and the low ones that burn the longest.
const PUFFS: usize = 4;
const LUMPS: usize = 2;
const COALS: usize = 8;
/// Milliseconds a puff takes to swell, and how fast it runs out, as the time it takes to lose its speed.
const SWELL_MS: f64 = 190.0;
const SPENT_MS: f64 = 170.0;
/// Blocks a second the smoke climbs once it has lost its speed.
const CLIMB: f64 = 0.16;
/// The rocks the ground throws up around it, how long they take to get there and the brown they come out with.
const ROCKS: usize = 15;
const ROCK_MS: f64 = 130.0;
const ROCK_TONE: u32 = 0x8d6548;
const COAL_TONE: u32 = 0x524d4a;
/// The stones that fly off burning, the milliseconds between two beads of their trail and how long a bead lasts.
const STONES: usize = 7;
const BEAD_MS: f64 = 54.0;
const BEAD_LIFE: f64 = 620.0;
/// Milliseconds a stone goes on burning where it lands.
const BURNS_MS: f64 = 1100.0;
/// The bits of rock that fly off cold.
const BITS: usize = 11;
/// The dark streaks burnt into the ground, their tone and how dark they are.
const STREAKS: usize = 34;
const BURNT: (u32, f32) = (0x2f2c10, 0.42);
/// The longest piece of a streak, in columns: each one sorts where it is.
const PIECE: f64 = 0.45;
/// When the ground shows its burn, when it starts to go and when the heat in its middle is out, in milliseconds.
const BURN_MS: (f64, f64, f64) = (160.0, 1900.0, 1050.0);

/// A puff of fire that turns to smoke.
#[derive(Clone, Copy, Debug)]
struct Puff {
    /// Columns along x and y and blocks up it ends from the middle.
    way: [f64; 3],
    size: f64,
    /// When it comes out, when it starts to cool and for how long it cools, in milliseconds.
    born: f64,
    cools: (f64, f64),
    life: f64,
    turn: (f64, f64),
    seed: f64,
}

/// A stone thrown off: its speed in columns and blocks a second.
#[derive(Clone, Copy, Debug)]
struct Stone {
    speed: [f64; 3],
    size: f64,
    seed: f64,
}

/// A rock of the ring: where it stops, in columns from the middle.
#[derive(Clone, Copy, Debug)]
struct Rock {
    way: (f64, f64),
    size: f64,
    life: f64,
    seed: f64,
}

/// A spike of light on the screen, or a streak on the ground: its angle, its length and its width.
#[derive(Clone, Copy, Debug)]
struct Spike {
    angle: f64,
    long: f64,
    wide: f64,
}

/// An explosion, all of it settled as it starts: every part is where its age says.
#[derive(Clone, Debug)]
pub(crate) struct Blast {
    at: AirPoint,
    radius: f64,
    age_ms: f64,
    rays: Vec<Spike>,
    puffs: Vec<Puff>,
    rocks: Vec<Rock>,
    stones: Vec<Stone>,
    bits: Vec<Stone>,
    streaks: Vec<Spike>,
}

/// From 0 to 1 as `age` goes from `from` to `to`, without corners.
fn ease(age: f64, from: f64, to: f64) -> f64 {
    let share = ((age - from) / (to - from)).clamp(0.0, 1.0);
    share * share * (3.0 - 2.0 * share)
}

/// The share of its way something thrown has gone `age` milliseconds later, when the air stops it in `spent`.
fn run(age: f64, spent: f64) -> f64 {
    1.0 - (-age.max(0.0) / spent).exp()
}

impl Stone {
    /// Where it is `seconds` after it left `from`, and whether it is down on `floor`.
    fn flight(&self, from: AirPoint, floor: f64, seconds: f64) -> (AirPoint, bool) {
        let lands = self.lands(from.height - floor);
        let flown = seconds.min(lands);
        let rise = self.speed[2] * flown - GRAVITY * flown * flown / 2.0;
        let at = from.moved(self.speed[0] * flown, self.speed[1] * flown, rise);
        (at, seconds >= lands)
    }

    /// Seconds it takes to come down from `high` blocks over the floor.
    fn lands(&self, high: f64) -> f64 {
        let up = self.speed[2];
        (up + (up * up + 2.0 * GRAVITY * high.max(0.0)).sqrt()) / GRAVITY
    }
}

impl Blast {
    /// A blast of `radius` columns over the ground at `at`.
    pub(crate) fn new(at: AirPoint, radius: f64, chance: &mut Scatter) -> Self {
        let radius = (radius * LOOKS).min(WIDEST);
        Self {
            at,
            radius,
            age_ms: 0.0,
            rays: rays(chance),
            puffs: puffs(chance),
            rocks: rocks(chance),
            stones: stones(chance, STONES, (0.12, 0.17), (1.1, 1.7)),
            bits: stones(chance, BITS, (0.07, 0.14), (0.7, 2.0)),
            streaks: streaks(chance),
        }
    }

    /// Ages it by `elapsed_ms`; says whether anything is left of it.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) -> bool {
        self.age_ms += elapsed_ms;
        self.age_ms < LIFE_MS
    }

    /// Queues what is left of it: its burn with the scene and the rest with the lights, so that it sorts as one.
    pub(crate) fn collect(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        self.collect_ground(projection, (draws, &mut *emissive), night);
        self.collect_rays(projection, emissive);
        self.collect_core(projection, emissive);
        let mut push = |chunk: Chunk, cold: f64, clay: Option<u32>| {
            let key = key_of(chunk.at, chunk.size, projection);
            let tones = match clay {
                Some(clay) => clay_tones(clay).map(|tone| darkened(tone, night)),
                None => heat_tones(cold, night),
            };
            chunk.push(key, tones, projection, emissive);
        };
        self.each_rock(&mut push);
        self.each_puff(&mut push);
        self.each_stone(&mut push);
        for (at, left, phase) in self.embers() {
            let key = key_of(at, 0.3, projection);
            let scale = (left * self.girth() * 0.8, left * self.girth() * 0.9);
            push_fire(key, at, scale, (self.age_ms, phase), projection, emissive);
        }
    }

    /// How thick its stones and bits are against the ones its numbers tell.
    fn girth(&self) -> f64 {
        0.6 + 0.36 * self.radius
    }

    /// Gives `push` the ring of rocks: where each one is, and brown until the fire blackens it.
    fn each_rock(&self, push: &mut impl FnMut(Chunk, f64, Option<u32>)) {
        for rock in &self.rocks {
            let out = (0.25 + 0.75 * run(self.age_ms, ROCK_MS)) * self.radius;
            let left = ease(self.age_ms, 0.0, 90.0) * (1.0 - ease(self.age_ms, rock.life, 1700.0));
            let size = rock.size * self.radius * left;
            let hop = 0.5 * self.radius * ease(self.age_ms, 0.0, 110.0);
            let hop = hop * (1.0 - ease(self.age_ms, 110.0, 330.0));
            let turned = run(self.age_ms, 190.0) * 2.0;
            let chunk = Chunk {
                at: self.at.moved(
                    rock.way.0 * out,
                    rock.way.1 * out,
                    size * 0.3 + hop * rock.seed,
                ),
                size,
                turn: (rock.seed * TAU + turned, turned * 0.4),
                seed: rock.seed,
            };
            push(chunk, 1.0, Some(blackened(ease(self.age_ms, 200.0, 520.0))));
        }
    }

    /// Gives `push` the puffs, as hot as their age leaves them.
    fn each_puff(&self, push: &mut impl FnMut(Chunk, f64, Option<u32>)) {
        for puff in &self.puffs {
            let age = self.age_ms - puff.born;
            if age <= 0.0 {
                continue;
            }
            let swell = ease(age, 0.0, SWELL_MS) * (1.0 + 0.12 * ease(age, SWELL_MS, 900.0));
            let size = puff.size * self.radius * swell * (1.0 - ease(age, puff.life, 1950.0));
            let gone = (0.3 + 0.7 * run(age, SPENT_MS)) * self.radius;
            let climb = CLIMB * age / 1000.0;
            let chunk = Chunk {
                at: self.at.moved(
                    puff.way[0] * gone,
                    puff.way[1] * gone,
                    puff.way[2] * gone + climb,
                ),
                size,
                turn: (puff.turn.0 + 0.5 * run(age, 500.0), puff.turn.1),
                seed: puff.seed,
            };
            let (from, long) = puff.cools;
            let warm = 0.3 * ease(self.age_ms, 120.0, from);
            let cold = warm + 0.7 * ((self.age_ms - from) / long).clamp(0.0, 1.0);
            push(chunk, cold, None);
        }
    }

    /// Gives `push` the burning stones with the beads they leave hanging, and the cold bits.
    fn each_stone(&self, push: &mut impl FnMut(Chunk, f64, Option<u32>)) {
        let from = self.at.moved(0.0, 0.0, 0.25);
        let (seconds, girth) = (self.age_ms / 1000.0, self.girth());
        for stone in &self.stones {
            let lands = stone.lands(from.height - self.at.height) * 1000.0;
            let last = (self.age_ms.min(lands) / BEAD_MS) as u32;
            let first = ((self.age_ms - BEAD_LIFE) / BEAD_MS).ceil().max(1.0) as u32;
            for bead in first..=last {
                let born = f64::from(bead) * BEAD_MS;
                let spent = (self.age_ms - born) / BEAD_LIFE;
                let (at, _) = stone.flight(from, self.at.height, born / 1000.0);
                let chunk = Chunk {
                    at,
                    size: stone.size * girth * (1.0 - spent.powi(3)),
                    turn: (stone.seed * TAU + f64::from(bead), f64::from(bead) * 0.7),
                    seed: stone.seed + f64::from(bead),
                };
                push(chunk, 0.06 + 1.3 * spent, None);
            }
        }
        for bit in &self.bits {
            let (at, down) = bit.flight(from, self.at.height, seconds);
            let rested = self.age_ms - bit.lands(from.height - self.at.height) * 1000.0;
            let left = if down {
                1.0 - ease(rested, 0.0, 500.0)
            } else {
                1.0
            };
            let spin = if down { 0.0 } else { seconds * 9.0 };
            let chunk = Chunk {
                at,
                size: bit.size * girth * left,
                turn: (bit.seed * TAU + spin, spin * 0.8),
                seed: bit.seed,
            };
            push(chunk, 1.0, Some(blackened(0.45 + 0.55 * bit.seed)));
        }
    }

    /// The little fires the stones leave where they land: where, how much is left of each and its phase.
    fn embers(&self) -> Vec<(AirPoint, f64, f64)> {
        let from = self.at.moved(0.0, 0.0, 0.25);
        self.stones
            .iter()
            .filter_map(|stone| {
                let (at, down) = stone.flight(from, self.at.height, self.age_ms / 1000.0);
                let rested = self.age_ms - stone.lands(from.height - self.at.height) * 1000.0;
                let left = ease(rested, -60.0, 60.0) * (1.0 - ease(rested, 300.0, BURNS_MS));
                (down && left > 0.0).then_some((at, left, stone.seed))
            })
            .collect()
    }

    /// Queues the spikes of light it opens with.
    fn collect_rays(&self, projection: ProjectionConfig, emissive: &mut Vec<SpriteDraw>) {
        let (life, opens) = RAY_MS;
        if self.age_ms >= life {
            return;
        }
        let open = 0.35 + 0.65 * ease(self.age_ms, 0.0, opens);
        let gone = ease(self.age_ms, opens, life);
        let middle = self.at.moved(0.0, 0.0, 0.2 * self.radius);
        let centre = middle.on_screen(projection);
        let scale = self.radius * projection.tile_width;
        for (tone, share) in RAY_TONES {
            for ray in &self.rays {
                let (sin, cos) = ray.angle.sin_cos();
                let on = |out: f64, side: f64| {
                    let (out, side) = (out * scale, side * scale);
                    (
                        centre.0 + cos * out - sin * side,
                        centre.1 + (sin * out + cos * side) * 0.92,
                    )
                };
                let (tip, foot) = (ray.long * open, ray.long * 0.75 * gone);
                let waist = foot + (tip - foot) * 0.36;
                let wide = ray.wide * share * (1.0 - gone);
                let end = foot + (tip - foot) * (0.55 + 0.45 * share.sqrt());
                let quad = GlowQuad {
                    corners: [
                        on(foot, 0.0),
                        on(waist, wide),
                        on(end, 0.0),
                        on(waist, -wide),
                    ],
                    alphas: [1.0, 1.0, 0.75, 1.0],
                };
                let down = (on(tip, 0.0).1 - centre.1).max(0.0) / projection.tile_height;
                let key = key_of(middle, self.radius * 2.0 + down * 2.0, projection);
                push_glow(key, vec![quad], colour(tone, 1.0), emissive);
            }
        }
    }

    /// Queues the white heat in its middle and the light around it.
    fn collect_core(&self, projection: ProjectionConfig, emissive: &mut Vec<SpriteDraw>) {
        let left = 1.0 - ease(self.age_ms, 130.0, 460.0);
        if left <= 0.0 {
            return;
        }
        let middle = self.at.moved(0.0, 0.0, 0.24 * self.radius);
        let centre = middle.on_screen(projection);
        let wide = self.radius * projection.tile_width * (0.7 + 0.3 * run(self.age_ms, 70.0));
        for (reach, tone, alpha) in [
            (1.25, 0xffd84a, 0.5),
            (0.62, 0xfff3a0, 0.95),
            (0.34, 0xffffff, 1.0),
        ] {
            let tall = wide * reach * 0.9;
            let key = key_of(middle, 2.0 * tall / projection.tile_height, projection);
            let spot = SHAPES.spot(centre, (wide * reach, tall), 1.0);
            push_glow(key, spot, colour(tone, (alpha * left) as f32), emissive);
        }
    }

    /// Queues what it does to the ground: the light on it, the burnt streaks and the heat in their middle.
    fn collect_ground(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let (shows, goes, cools) = BURN_MS;
        let burnt =
            ease(self.age_ms, shows, shows + 160.0) * (1.0 - ease(self.age_ms, goes, LIFE_MS));
        let hot = ease(self.age_ms, shows, 380.0) * (1.0 - ease(self.age_ms, 480.0, cools));
        let lit = ease(self.age_ms, 0.0, 50.0) * (1.0 - ease(self.age_ms, 120.0, 620.0));
        for streak in &self.streaks {
            let (long, half) = (streak.long * self.radius, streak.wide * self.radius);
            if burnt > 0.0 {
                let tone = colour(BURNT.0, BURNT.1 * (burnt * (1.0 - 0.75 * hot)) as f32);
                self.wedge((streak.angle, 0.0), (long, half), (tone, projection), draws);
            }
            if hot > 0.0 {
                let tone = colour(0xff6a1c, 0.5 * hot as f32);
                let size = (long * 0.62, half);
                self.wedge((streak.angle, 0.3), size, (tone, projection), emissive);
            }
            if lit > 0.0 {
                let tone = colour(0xfff06a, 0.1 * lit as f32 * (1.0 - 0.45 * night));
                let size = (self.radius * 2.4, self.radius * 0.42);
                self.wedge((streak.angle, 0.3), size, (tone, projection), emissive);
            }
        }
    }

    /// Queues a wedge of `tone` on the ground out of its middle, in lengths that sort each on its own, `over` what is under it.
    fn wedge(
        &self,
        (angle, over): (f64, f64),
        (long, half): (f64, f64),
        (tone, projection): (Color, ProjectionConfig),
        out: &mut Vec<SpriteDraw>,
    ) {
        let (sin, cos) = angle.sin_cos();
        let on = |far: f64, side: f64| {
            let (far, side) = (far * long, side * half * (1.0 - (2.0 * far - 1.0).abs()));
            self.at
                .moved(cos * far - sin * side, sin * far + cos * side, 0.02)
        };
        let pieces = (long / PIECE).ceil().max(2.0) as usize;
        for piece in 0..pieces {
            let share = |step: usize| step as f64 / pieces as f64;
            let (from, to) = (share(piece), share(piece + 1));
            let light = |far: f64| (1.0 - far * far) as f32;
            let quad = GlowQuad {
                corners: [on(from, 1.0), on(to, 1.0), on(to, -1.0), on(from, -1.0)]
                    .map(|corner| corner.on_screen(projection)),
                alphas: [light(from), light(to), light(to), light(from)],
            };
            let reach = long / pieces as f64 + half * 2.0 + over;
            let key = key_of(on((from + to) / 2.0, 0.0), reach, projection);
            push_glow(key, vec![quad], tone, out);
        }
    }
}

/// The colour of a rock, `share` of the way from the brown of the ground to charcoal.
fn blackened(share: f64) -> u32 {
    [16, 8, 0].into_iter().fold(0, |whole, shift| {
        let channel = |tone: u32| f64::from((tone >> shift) & 0xff);
        let (brown, coal) = (channel(ROCK_TONE), channel(COAL_TONE));
        whole | (((brown + (coal - brown) * share) as u32) << shift)
    })
}

/// The spikes of light: most of them upwards, the ones along the ground shorter.
fn rays(chance: &mut Scatter) -> Vec<Spike> {
    (0..RAYS)
        .map(|index| {
            let angle = TAU * (index as f64 + chance.range(-0.32, 0.32)) / RAYS as f64;
            let up = (-angle.sin()).max(0.0);
            let even = if index % 2 == 0 { 1.0 } else { 0.68 };
            Spike {
                angle,
                long: (0.74 + 0.5 * up - 0.3 * angle.sin().max(0.0))
                    * even
                    * chance.range(0.85, 1.15),
                wide: chance.range(0.055, 0.1),
            }
        })
        .collect()
}

/// The puffs: a crown of big ones, each with lumps stuck to it, and the coals under them.
fn puffs(chance: &mut Scatter) -> Vec<Puff> {
    let mut puffs = Vec::with_capacity(PUFFS * (LUMPS + 1) + COALS);
    let start = chance.angle();
    for index in 0..PUFFS {
        let angle = start + TAU * index as f64 / PUFFS as f64;
        let top = index == 0;
        let out = if top { 0.05 } else { chance.range(0.4, 0.52) };
        let high = if top {
            chance.range(1.5, 1.65)
        } else {
            chance.range(0.8, 1.15)
        };
        let way = [angle.cos() * out, angle.sin() * out, high];
        let born = chance.range(50.0, 110.0);
        let cools = (580.0 - 110.0 * high + chance.range(0.0, 110.0), 330.0);
        let (size, life) = (chance.range(0.33, 0.41), chance.range(1050.0, 1350.0));
        puffs.push(puff(chance, (way, size), (born, cools, life)));
        for _ in 0..LUMPS {
            let turn = chance.angle();
            let aside = size * 0.46;
            let lump = [
                way[0] + turn.cos() * aside,
                way[1] + turn.sin() * aside,
                way[2] + chance.range(-0.75, 0.3) * aside,
            ];
            let share = size * chance.range(0.5, 0.72);
            let late = (cools.0 + chance.range(-20.0, 90.0), cools.1);
            puffs.push(puff(chance, (lump, share), (born + 20.0, late, life)));
        }
    }
    for index in 0..COALS {
        let angle = start + TAU * index as f64 / COALS as f64;
        let out = chance.range(0.1, 0.36);
        let way = [
            angle.cos() * out,
            angle.sin() * out,
            chance.range(0.16, 0.66),
        ];
        let cools = (chance.range(620.0, 800.0), 380.0);
        let (size, life) = (chance.range(0.22, 0.32), chance.range(800.0, 1100.0));
        puffs.push(puff(chance, (way, size), (40.0, cools, life)));
    }
    puffs
}

/// A puff that goes `way` and is `size` wide, with its own turn and its own shape.
fn puff(
    chance: &mut Scatter,
    (way, size): ([f64; 3], f64),
    (born, cools, life): (f64, (f64, f64), f64),
) -> Puff {
    Puff {
        way,
        size,
        born,
        cools,
        life,
        turn: (chance.angle(), chance.range(-0.35, 0.35)),
        seed: chance.unit(),
    }
}

/// The ring of rocks around it.
fn rocks(chance: &mut Scatter) -> Vec<Rock> {
    (0..ROCKS)
        .map(|index| {
            let angle = TAU * (index as f64 + chance.range(-0.25, 0.25)) / ROCKS as f64;
            let out = chance.range(0.78, 0.94);
            Rock {
                way: (angle.cos() * out, angle.sin() * out),
                size: chance.range(0.2, 0.29),
                life: chance.range(700.0, 1100.0),
                seed: chance.unit(),
            }
        })
        .collect()
}

/// `count` stones thrown all around, as big as `sizes` says and as hard as `pushes` does.
fn stones(chance: &mut Scatter, count: usize, sizes: (f64, f64), pushes: (f64, f64)) -> Vec<Stone> {
    let start = chance.unit();
    (0..count)
        .map(|index| {
            let angle = TAU * (index as f64 + start + chance.range(-0.3, 0.3)) / count as f64;
            let out = chance.range(pushes.0, pushes.1);
            Stone {
                speed: [angle.cos() * out, angle.sin() * out, chance.range(3.2, 5.6)],
                size: chance.range(sizes.0, sizes.1),
                seed: chance.unit(),
            }
        })
        .collect()
}

/// The streaks burnt into the ground.
fn streaks(chance: &mut Scatter) -> Vec<Spike> {
    (0..STREAKS)
        .map(|index| Spike {
            angle: TAU * (index as f64 + chance.range(-0.4, 0.4)) / STREAKS as f64,
            long: chance.range(0.62, 1.2),
            wide: chance.range(0.06, 0.13),
        })
        .collect()
}

#[cfg(test)]
#[path = "blast.test.rs"]
mod tests;
