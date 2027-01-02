use std::sync::LazyLock;

use iso::projection::ProjectionConfig;
use iso::scene_order::DrawKey;
use iso_engine::particles::{AirPoint, push_glow, tone};
use macroquad::prelude::Color;

use crate::assets::sprites::{GlowQuad, SpriteDraw};

/// Tones of a chunk, from the facets the light meets head on to those that turn away from it.
pub(crate) const TONES: usize = 4;
/// Where the light of a chunk comes from: columns along x and y, and blocks up.
const LIGHT: [f64; 3] = [-0.16, -0.5, 0.85];
/// How much a facet has to look at the light to take each tone but the last.
const STEPS: [f64; TONES - 1] = [0.8, 0.46, 0.08];
/// How far out its corners are cut, as a share of half its side, and how uneven they are.
const BEVEL: f64 = 0.5;
const UNEVEN: f64 = 0.05;
/// How much taller than wide it stands, to look as tall as it is wide from above.
const TALL: f64 = 1.22;
/// The corners of a cut cube.
const CORNERS: usize = 24;
/// Pixels under which a chunk is a plain cube.
const PLAIN: f64 = 20.0;
/// From how cold, out of 1, the night starts to darken a chunk, and what it leaves of its colour when it is cold.
const DIM: f64 = 0.62;
const NIGHT: [f32; 3] = [0.4, 0.42, 0.66];
/// How cold something is and its tones then, `0xRRGGBB`: white hot, yellow, orange, red, maroon and charcoal.
const HEAT: [(f64, [u32; TONES]); 6] = [
    (0.0, [0xfffde0, 0xfff7a8, 0xffec6e, 0xffd24a]),
    (0.26, [0xfff25a, 0xffe03a, 0xffb52a, 0xff8f1e]),
    (0.5, [0xffb02c, 0xff8a20, 0xf0641a, 0xcf4614]),
    (0.68, [0xf8622c, 0xdd4522, 0xa92f1c, 0x7a2018]),
    (0.84, [0x6c3c36, 0x542d2b, 0x3e2223, 0x2e1b1c]),
    (1.0, [0x575250, 0x46423f, 0x363231, 0x282524]),
];
/// How much each tone of a chunk of clay keeps of its colour.
const CLAY: [f32; TONES] = [1.12, 0.94, 0.72, 0.54];

/// A lump with cut corners, such as a rock, a puff of fire or one of its coals.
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

/// A shape once and for all: its corners and, for each facet, which ones it has, the last one twice in a triangle.
struct Solid {
    corners: Vec<Spot>,
    facets: Vec<[usize; 4]>,
}

/// A cube with its edges and corners cut, and a plain one.
static CUT: LazyLock<Solid> = LazyLock::new(|| Solid::cut(BEVEL));
static CUBE: LazyLock<Solid> = LazyLock::new(|| Solid::cut(1.0));

impl Solid {
    /// The cube cut at `cut` of half its side; at 1 only its six sides are left.
    fn cut(cut: f64) -> Self {
        let mut corners: Vec<Spot> = Vec::new();
        let mut facets = Vec::new();
        for way in ways() {
            if cut >= 1.0 && way.iter().filter(|axis| **axis != 0).count() > 1 {
                continue;
            }
            let own: Vec<usize> = facet(way, cut)
                .into_iter()
                .map(|spot| {
                    corners
                        .iter()
                        .position(|one| *one == spot)
                        .unwrap_or_else(|| {
                            corners.push(spot);
                            corners.len() - 1
                        })
                })
                .collect();
            facets.push(std::array::from_fn(|index| own[index.min(own.len() - 1)]));
        }
        Self { corners, facets }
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

/// The corners of a facet of the cube cut by its edges: a side, an edge or a corner, as `way` has 1, 2 or 3 axes.
fn facet(way: [i32; 3], cut: f64) -> Vec<Spot> {
    let flat: Vec<usize> = (0..3).filter(|axis| way[*axis] == 0).collect();
    let out: Vec<usize> = (0..3).filter(|axis| way[*axis] != 0).collect();
    let corner = |far: usize, signs: [f64; 2]| {
        let mut spot = [0.0; 3];
        for axis in &out {
            spot[*axis] = f64::from(way[*axis]) * if *axis == far { 1.0 } else { cut };
        }
        for (axis, sign) in flat.iter().zip(signs) {
            spot[*axis] = sign * cut;
        }
        spot
    };
    match out.len() {
        1 => [[1.0, 1.0], [1.0, -1.0], [-1.0, -1.0], [-1.0, 1.0]]
            .map(|signs| corner(out[0], signs))
            .to_vec(),
        2 => vec![
            corner(out[0], [1.0, 0.0]),
            corner(out[0], [-1.0, 0.0]),
            corner(out[1], [-1.0, 0.0]),
            corner(out[1], [1.0, 0.0]),
        ],
        _ => out.iter().map(|far| corner(*far, [0.0; 2])).collect(),
    }
}

/// Each way a facet can look: along 1, 2 or 3 axes.
fn ways() -> impl Iterator<Item = [i32; 3]> {
    (0..27)
        .map(|index| [index % 3 - 1, index / 3 % 3 - 1, index / 9 - 1])
        .filter(|way| *way != [0; 3])
}

fn dot(a: Spot, b: Spot) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The way the plane of `a`, `b` and `c` looks, out of the middle of the chunk, one long.
fn outward([a, b, c]: [Spot; 3]) -> Spot {
    let less = |to: Spot, from: Spot| -> Spot { std::array::from_fn(|axis| to[axis] - from[axis]) };
    let (u, v) = (less(b, a), less(c, b));
    let normal = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let long = dot(normal, normal).sqrt().max(1e-9);
    normal.map(|share| share / long.copysign(dot(normal, a)))
}

/// The way from the scene to the viewer, the one `projection` flattens.
fn viewer(projection: ProjectionConfig) -> Spot {
    let on = |x: f64, y: f64, height: f64| AirPoint { x, y, height }.on_screen(projection).1;
    let from = on(0.0, 0.0, 0.0);
    let (along, up) = (on(1.0, 1.0, 0.0) - from, on(0.0, 0.0, 1.0) - from);
    let near = if along > 0.0 { 1.0 } else { -1.0 };
    [near, near, -near * along / up]
}

impl Chunk {
    /// Where the corners of `solid` are from its middle once it is uneven and has turned.
    fn placed(&self, solid: &Solid) -> [Spot; CORNERS] {
        let ((sin, cos), (dip, flat)) = (self.turn.0.sin_cos(), self.turn.1.sin_cos());
        let half = self.size / 2.0;
        let long = 1.0 + UNEVEN * uneven(self.seed, CORNERS);
        let mut placed = [[0.0; 3]; CORNERS];
        for (index, (at, spot)) in placed.iter_mut().zip(&solid.corners).enumerate() {
            let swell = half * (1.0 + UNEVEN * uneven(self.seed, index));
            let [x, y, z] = spot.map(|axis| axis * swell);
            let (x, y, z) = (x * long, y * flat - z * dip, y * dip + z * flat);
            *at = [x * cos - y * sin, x * sin + y * cos, z * TALL];
        }
        placed
    }

    /// Queues it in `tones`, one flat light for each, in front of what sorts before `key`.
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
        let plain = self.size * projection.tile_width < PLAIN;
        let solid: &Solid = if plain { &CUBE } else { &CUT };
        let corners = self.placed(solid);
        let middle = self.at.on_screen(projection);
        let [east, south, up] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|way| {
            let at = self.at.moved(way[0], way[1], way[2]).on_screen(projection);
            (at.0 - middle.0, at.1 - middle.1)
        });
        let on = |index: usize| {
            let [x, y, z] = corners[index];
            (
                middle.0 + x * east.0 + y * south.0 + z * up.0,
                middle.1 + x * east.1 + y * south.1 + z * up.1,
            )
        };
        let towards = viewer(projection);
        let strong = dot(LIGHT, LIGHT).sqrt();
        let mut lit: [Vec<GlowQuad>; TONES] = Default::default();
        for facet in &solid.facets {
            let normal = outward([corners[facet[0]], corners[facet[1]], corners[facet[2]]]);
            if dot(normal, towards) <= 0.0 {
                continue;
            }
            let bright = dot(normal, LIGHT) / strong;
            let step = STEPS
                .iter()
                .position(|least| bright > *least)
                .unwrap_or(TONES - 1);
            lit[step].push(GlowQuad {
                corners: facet.map(on),
                alphas: [1.0; 4],
            });
        }
        for (quads, tone) in lit.into_iter().zip(tones) {
            if !quads.is_empty() {
                push_glow(key, quads, tone, out);
            }
        }
    }
}

#[cfg(test)]
#[path = "chunk.test.rs"]
mod tests;
