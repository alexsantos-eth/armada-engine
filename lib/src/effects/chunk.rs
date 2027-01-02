use std::sync::LazyLock;

use iso::projection::ProjectionConfig;
use iso::scene_order::DrawKey;
use iso_engine::particles::{AirPoint, push_glow, tone};
use macroquad::prelude::Color;

use crate::assets::sprites::{GlowQuad, SpriteDraw};

/// Tones of a chunk, from what the light meets head on to what turns away from it.
pub(crate) const TONES: usize = 4;
/// Where the light of a chunk comes from: columns along x and y, and blocks up.
const LIGHT: [f64; 3] = [-0.16, -0.5, 0.85];
/// How much a spot has to look at the light to have each tone; between two, it has some of both.
const STEPS: [f64; TONES] = [0.94, 0.6, 0.2, -0.2];
/// How round its edges are, as a share of half its side: what a block of leaves has, 6 voxels of 13.
const ROUND: f64 = 6.0 / 13.0;
/// How uneven its eight corners are.
const UNEVEN: f64 = 0.07;
/// How much taller than wide it stands, to look as tall as it is wide from above.
const TALL: f64 = 1.22;
/// The most corners a shape has.
const CORNERS: usize = 152;
/// Pixels under which a chunk is a plain cube, and its facets have one tone each; finer from the last.
const PLAIN: f64 = 9.0;
const SMALL: f64 = 26.0;
const FINE: f64 = 76.0;
/// From how cold, out of 1, the night starts to darken a chunk, and what it leaves of its colour once cold.
const DIM: f64 = 0.62;
const NIGHT: [f32; 3] = [0.54, 0.59, 0.84];
/// How cold something is and its tones then, `0xRRGGBB`: white hot, yellow, orange, red, pink and pale ash.
const HEAT: [(f64, [u32; TONES]); 6] = [
    (0.0, [0xfffde0, 0xfff7a8, 0xffec6e, 0xffd24a]),
    (0.26, [0xfff25a, 0xffe03a, 0xffb52a, 0xff8f1e]),
    (0.5, [0xffb02c, 0xff8a20, 0xf0641a, 0xcf4614]),
    (0.68, [0xf8622c, 0xdd4522, 0xa92f1c, 0x7a2018]),
    (0.84, [0xb7857a, 0xa07068, 0x865b57, 0x714c4b]),
    (1.0, [0xb5aba3, 0xa0978f, 0x877e78, 0x726a66]),
];
/// How much each tone of a chunk of clay keeps of its colour.
const CLAY: [f32; TONES] = [1.12, 0.94, 0.72, 0.54];

/// How much of its body and how much dark each tone of a chunk that shines has as it comes out.
const SHINE: [(f32, f32); TONES] = [(0.0, 0.0), (0.45, 0.0), (0.9, 0.04), (1.0, 0.2)];

/// A block with round edges, such as a rock, a puff of fire or one of its coals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Chunk {
    /// Its middle.
    pub(crate) at: AirPoint,
    /// Its side, in tiles.
    pub(crate) size: f64,
    /// How far it has turned on its foot and tipped over, in radians.
    pub(crate) turn: (f64, f64),
    /// What makes it uneven in its own way.
    pub(crate) seed: f64,
}

/// A direction or a corner: columns along x and y, and blocks up.
type Spot = [f64; 3];

/// A corner on the screen and how much of each tone but the last it has.
type Placed = ((f64, f64), [f32; TONES - 1]);

/// A corner of a shape: which of the eight of the cube it goes round, where it is and the way it looks.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Corner {
    octant: usize,
    spot: Spot,
    looks: Spot,
}

/// A shape once and for all: its corners and those of each facet, in the same turn seen from outside.
struct Solid {
    corners: Vec<Corner>,
    facets: Vec<[usize; 4]>,
}

/// A plain cube, one with round edges and one with finer ones.
static CUBE: LazyLock<Solid> = LazyLock::new(|| Solid::rounded(0.0, &[0.0]));
static BLOCK: LazyLock<Solid> = LazyLock::new(|| Solid::rounded(ROUND, &[0.0, 1.0]));
static SMOOTH: LazyLock<Solid> =
    LazyLock::new(|| Solid::rounded(ROUND, &[0.0, std::f64::consts::SQRT_2 - 1.0, 1.0]));

impl Solid {
    /// The cube with its edges rounded by `round` of half its side, each face as far round as `leans` says.
    fn rounded(round: f64, leans: &[f64]) -> Self {
        let line: Vec<(f64, f64)> = leans
            .iter()
            .rev()
            .map(|lean| (-1.0, -lean))
            .chain(leans.iter().map(|lean| (1.0, *lean)))
            .collect();
        let mut whole = Self {
            corners: Vec::new(),
            facets: Vec::new(),
        };
        for face in 0..6 {
            let (axis, side) = (face % 3, if face < 3 { 1.0 } else { -1.0 });
            let mut corner = |across: usize, along: usize| {
                let (u, v) = (line[across], line[along]);
                let place = |far: f64, a: f64, b: f64| {
                    let mut spot = [0.0; 3];
                    spot[axis] = far;
                    spot[(axis + 1) % 3] = a;
                    spot[(axis + 2) % 3] = b;
                    spot
                };
                whole.corner(round, place(side, u.0, v.0), place(side, u.1, v.1))
            };
            let mut facets = Vec::new();
            for (a, b) in (1..line.len()).flat_map(|a| (1..line.len()).map(move |b| (a, b))) {
                let mut turn = [(a - 1, b - 1), (a, b - 1), (a, b), (a - 1, b)];
                if side < 0.0 {
                    turn.reverse();
                }
                facets.push(turn.map(|(a, b)| corner(a, b)));
            }
            whole.facets.extend(facets);
        }
        whole
    }

    /// The index of the corner next to `cube`, one of the cube's, on the side that looks along `way`.
    fn corner(&mut self, round: f64, cube: Spot, way: Spot) -> usize {
        let long = dot(way, way).sqrt();
        let looks = way.map(|axis| axis / long);
        let corner = Corner {
            octant: (0..3)
                .filter(|axis| cube[*axis] > 0.0)
                .map(|axis| 1 << axis)
                .sum(),
            spot: std::array::from_fn(|axis| cube[axis] * (1.0 - round) + looks[axis] * round),
            looks,
        };
        let same = |one: &Corner| one.octant == corner.octant && dot(one.looks, looks) > 1.0 - 1e-9;
        self.corners.iter().position(same).unwrap_or_else(|| {
            self.corners.push(corner);
            self.corners.len() - 1
        })
    }
}

/// The tones of something that cools down, `cold` from 0 to 1: as it stops giving light, `night` darkens it.
pub(crate) fn heat_tones(cold: f64, night: f32) -> [Color; TONES] {
    let cold = cold.clamp(0.0, 1.0);
    let next = HEAT
        .iter()
        .position(|(at, _)| *at >= cold)
        .unwrap_or(HEAT.len() - 1)
        .max(1);
    let ((from, warm), (to, cool)) = (HEAT[next - 1], HEAT[next]);
    let share = ((cold - from) / (to - from)) as f32;
    std::array::from_fn(|index| {
        let (a, b) = (tone(warm[index], 1.0), tone(cool[index], 1.0));
        let mix = |a: f32, b: f32| a + (b - a) * share;
        let mixed = Color::new(mix(a.r, b.r), mix(a.g, b.g), mix(a.b, b.b), 1.0);
        darkened(mixed, night * ((cold - DIM) / (1.0 - DIM)).max(0.0) as f32)
    })
}

/// The tones of something that shines in `(core, body)` and dims as it is `cold` from 0 to 1.
pub(crate) fn shine_tones((core, body): (u32, u32), cold: f64) -> [Color; TONES] {
    let (core, body) = (tone(core, 1.0), tone(body, 1.0));
    SHINE.map(|(own, dim)| {
        let share = (own + cold.clamp(0.0, 1.0) as f32).min(1.0);
        let left = 1.0 - dim - 0.3 * (cold.clamp(0.0, 1.0) as f32);
        let mix = |a: f32, b: f32| (a + (b - a) * share) * left;
        Color::new(
            mix(core.r, body.r),
            mix(core.g, body.g),
            mix(core.b, body.b),
            1.0,
        )
    })
}

/// A colour `share` of the way into the dark of the night.
pub(crate) fn darkened(colour: Color, share: f32) -> Color {
    let [red, green, blue] = NIGHT.map(|left| 1.0 - (1.0 - left) * share);
    Color::new(colour.r * red, colour.g * green, colour.b * blue, colour.a)
}

/// The tones of a chunk of clay of colour `0xRRGGBB`.
pub(crate) fn clay_tones(clay: u32) -> [Color; TONES] {
    let whole = tone(clay, 1.0);
    CLAY.map(|share| {
        let lit = |channel: f32| (channel * share).min(1.0);
        Color::new(lit(whole.r), lit(whole.g), lit(whole.b), 1.0)
    })
}

/// A share from -1 to 1 that is always the same for the same `seed` and `index`.
fn uneven(seed: f64, index: usize) -> f64 {
    let far = (seed + 1.37) * (index as f64 * 7.13 + 3.71) * 9.173;
    far.fract() * 2.0 - 1.0
}

fn dot(a: Spot, b: Spot) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// How far a column along x, one along y and a block up go on the screen.
fn axes(projection: ProjectionConfig) -> [(f64, f64); 3] {
    let on = |x: f64, y: f64, height: f64| AirPoint { x, y, height }.on_screen(projection);
    let from = on(0.0, 0.0, 0.0);
    [on(1.0, 0.0, 0.0), on(0.0, 1.0, 0.0), on(0.0, 0.0, 1.0)].map(|to| less(to, from))
}

/// The sign on the screen of the turn of a facet that looks at the viewer, as the top of a block does.
fn front(projection: ProjectionConfig) -> f64 {
    let [east, south, _] = axes(projection);
    (east.0 * south.1 - east.1 * south.0).signum()
}

/// How much of each tone but the last is laid over the darker ones where `bright` is how much it is lit.
fn shares(bright: f64) -> [f32; TONES - 1] {
    std::array::from_fn(|index| {
        let (full, none) = (STEPS[index], STEPS[index + 1]);
        ((bright - none) / (full - none)).clamp(0.0, 1.0) as f32
    })
}

impl Chunk {
    /// Where each corner of `solid` is on the screen, once uneven and turned, and how lit it is.
    fn placed(&self, solid: &Solid, projection: ProjectionConfig) -> [Placed; CORNERS] {
        let ((sin, cos), (dip, flat)) = (self.turn.0.sin_cos(), self.turn.1.sin_cos());
        let turned = |[x, y, z]: Spot| -> Spot {
            let (y, z) = (y * flat - z * dip, y * dip + z * flat);
            [x * cos - y * sin, x * sin + y * cos, z]
        };
        let middle = self.at.on_screen(projection);
        let [east, south, up] = axes(projection);
        let strong = dot(LIGHT, LIGHT).sqrt();
        let swells: [f64; 8] = std::array::from_fn(|octant| {
            self.size / 2.0 * (1.0 + UNEVEN * uneven(self.seed, octant))
        });
        let mut placed = [((0.0, 0.0), [0.0; TONES - 1]); CORNERS];
        for (place, corner) in placed.iter_mut().zip(&solid.corners) {
            let [x, y, z] = turned(corner.spot.map(|axis| axis * swells[corner.octant]));
            let z = z * TALL;
            let across = middle.0 + x * east.0 + y * south.0 + z * up.0;
            let down = middle.1 + x * east.1 + y * south.1 + z * up.1;
            let bright = dot(turned(corner.looks), LIGHT) / strong;
            *place = ((across, down), shares(bright));
        }
        placed
    }

    /// Queues it in `tones`, each laid over the darker ones, in front of what sorts before `key`.
    pub(crate) fn push(
        &self,
        key: DrawKey,
        tones: [Color; TONES],
        projection: ProjectionConfig,
        out: &mut Vec<SpriteDraw>,
    ) {
        if self.size <= 0.0 {
            return;
        }
        let wide = self.size * projection.tile_width;
        let solid: &Solid = match wide {
            _ if wide < PLAIN => &CUBE,
            _ if wide < FINE => &BLOCK,
            _ => &SMOOTH,
        };
        let corners = self.placed(solid, projection);
        let front = front(projection);
        let mut laid: [Vec<GlowQuad>; TONES] = Default::default();
        for facet in &solid.facets {
            let quad = facet.map(|index| corners[index].0);
            let (a, b) = (less(quad[2], quad[0]), less(quad[3], quad[1]));
            if (a.0 * b.1 - a.1 * b.0) * front <= 0.0 {
                continue;
            }
            if wide < SMALL {
                let lit: f32 = facet.iter().flat_map(|index| corners[*index].1).sum();
                let tone = TONES - 1 - (lit / 4.0).round() as usize;
                laid[tone].push(GlowQuad {
                    corners: quad,
                    alphas: [1.0; 4],
                });
                continue;
            }
            for (tone, quads) in laid.iter_mut().enumerate() {
                let alphas = facet.map(|index| corners[index].1.get(tone).map_or(1.0, |lit| *lit));
                if alphas.iter().any(|alpha| *alpha > 0.0) {
                    quads.push(GlowQuad {
                        corners: quad,
                        alphas,
                    });
                }
                if alphas.iter().all(|alpha| *alpha >= 1.0) {
                    break;
                }
            }
        }
        for (quads, tone) in laid.into_iter().zip(tones).rev() {
            if !quads.is_empty() {
                push_glow(key, quads, tone, out);
            }
        }
    }
}

/// The way from a point of the screen to another.
fn less(to: (f64, f64), from: (f64, f64)) -> (f64, f64) {
    (to.0 - from.0, to.1 - from.1)
}

#[cfg(test)]
#[path = "chunk.test.rs"]
mod tests;
