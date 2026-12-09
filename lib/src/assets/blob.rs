//! The clay blob every particle is drawn as: a soft rounded lump inside the box of a voxel.

use std::sync::OnceLock;

use iso::player::VoxelFaces;
use macroquad::prelude::Color;

/// Corners round the rim of a blob.
pub(crate) const SEGMENTS: usize = 10;
/// Corners round the rim of a cloud, enough to follow its lobes.
pub(crate) const CLOUD_SEGMENTS: usize = 18;
/// How many different clouds a seed can pick: the shapes are grown once and shared, so a puff of
/// smoke costs a copy and not a few hundred sines.
const CLOUD_VARIANTS: u32 = 32;
/// Where the inner ring sits, as a share of the rim's radius.
const INNER: f32 = 0.55;
/// How far the highlight sits off the middle, up and to the left, as a share of the radius.
const HIGHLIGHT: (f32, f32) = (-0.18, -0.3);

/// One corner of a blob: where it is, and how much it faces each of the box's three faces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Corner {
    pub(crate) at: (f32, f32),
    /// Shares of the top, the left and the right face; they add up to 1.
    pub(crate) weights: [f32; 3],
}

/// A blob's corners and the triangles between them.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Blob {
    pub(crate) corners: Vec<Corner>,
    pub(crate) indices: Vec<u16>,
}

/// How much of the three faces a point `(across, down)` of the blob (each in `-1..=1`) shows:
/// the top up high, the two sides split by which way it leans.
fn weights(across: f32, down: f32) -> [f32; 3] {
    let smooth = |t: f32| t * t * (3.0 - 2.0 * t);
    let top = smooth(((0.15 - down) / 1.15).clamp(0.0, 1.0));
    let right = (1.0 - top) * (0.5 + 0.5 * across).clamp(0.0, 1.0);
    [top, 1.0 - top - right, right]
}

/// The blob that fills the box `faces` outlines: an ellipse as wide and tall as the voxel, with a
/// middle point pulled towards the light and two rings of corners.
pub(crate) fn blob(faces: &VoxelFaces) -> Blob {
    static UNIT: OnceLock<Blob> = OnceLock::new();
    fit(UNIT.get_or_init(|| shape(SEGMENTS, &|_| 1.0)), faces)
}

/// A little cloud in the same box: round lobes bunched together, as one outline so a see-through
/// cloud never darkens where its lobes overlap.
pub(crate) fn cloud(faces: &VoxelFaces) -> Blob {
    static UNIT: OnceLock<Blob> = OnceLock::new();
    fit(
        UNIT.get_or_init(|| shape(CLOUD_SEGMENTS, &cloud_radius)),
        faces,
    )
}

/// A cloud of its own shape: `seed` picks how many lobes it has, where they bunch and how big
/// each is, so no two puffs of smoke look alike. Seed 0 is the plain [`cloud`].
pub(crate) fn cloud_of(faces: &VoxelFaces, seed: u32) -> Blob {
    if seed == 0 {
        return cloud(faces);
    }
    static UNITS: OnceLock<Vec<Blob>> = OnceLock::new();
    let units = UNITS.get_or_init(|| {
        (1..=CLOUD_VARIANTS)
            .map(|seed| {
                let lobes = lobes_for(seed);
                shape(CLOUD_SEGMENTS, &|angle| reach_of(&lobes, angle))
            })
            .collect()
    });
    fit(&units[((seed - 1) % CLOUD_VARIANTS) as usize], faces)
}

/// The lobes a seed grows: a heavy middle one and four to six around it, the upper ones bigger
/// (a cauliflower top, a thinner underside), each pushed and sized at random.
fn lobes_for(seed: u32) -> Vec<(f32, f32, f32)> {
    let mut state = seed.wrapping_mul(0x9E37_79B9) | 1;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state as f32 / u32::MAX as f32
    };
    let count = 4 + (next() * 3.0) as usize;
    let mut lobes = vec![(next() * 0.2 - 0.1, next() * 0.2 - 0.05, 0.5 + next() * 0.16)];
    let turn = next() * std::f32::consts::TAU;
    for index in 0..count {
        let angle = turn + std::f32::consts::TAU * (index as f32 + next() * 0.7) / count as f32;
        let far = 0.3 + next() * 0.28;
        let (across, down) = (far * angle.cos(), far * angle.sin());
        let upper = if down < 0.0 { 0.08 } else { -0.04 };
        lobes.push((across, down, 0.34 + next() * 0.2 + upper));
    }
    lobes
}

/// Lobes `(across, down, radius)` of a cloud, in the unit ellipse; each holds the centre.
const LOBES: [(f32, f32, f32); 6] = [
    (0.0, 0.05, 0.62),
    (-0.45, 0.18, 0.52),
    (0.47, 0.2, 0.54),
    (-0.12, -0.36, 0.5),
    (-0.05, 0.4, 0.5),
    (0.26, -0.3, 0.44),
];
/// How far the cloud's outline reaches along `angle`: the farthest edge of any lobe.
fn cloud_radius(angle: f32) -> f32 {
    reach_of(&LOBES, angle)
}

/// The same for any set of `lobes`.
fn reach_of(lobes: &[(f32, f32, f32)], angle: f32) -> f32 {
    let (sin, cos) = angle.sin_cos();
    let mut reach = 0.0_f32;
    for &(across, down, radius) in lobes {
        let along = cos * across + sin * down;
        let room = along * along - (across * across + down * down) + radius * radius;
        if room >= 0.0 {
            reach = reach.max(along + room.sqrt());
        }
    }
    reach
}

/// Fans a middle point and two rings of `segments` corners out to `radius_at(angle)` of a unit
/// box, centred on the origin.
fn shape(segments: usize, radius_at: &dyn Fn(f32) -> f32) -> Blob {
    let place = |across: f32, down: f32| Corner {
        at: (across, down),
        weights: weights(across, down),
    };
    let mut corners = vec![place(HIGHLIGHT.0, HIGHLIGHT.1)];
    for ring in [INNER, 1.0] {
        for step in 0..segments {
            let angle = std::f32::consts::TAU * step as f32 / segments as f32;
            let reach = ring * radius_at(angle);
            corners.push(place(reach * angle.cos(), reach * angle.sin()));
        }
    }
    let count = segments as u16;
    let mut indices = Vec::new();
    for step in 0..count {
        let next = (step + 1) % count;
        let (inner, inner_next) = (1 + step, 1 + next);
        let (outer, outer_next) = (1 + count + step, 1 + count + next);
        indices.extend_from_slice(&[0, inner, inner_next]);
        indices.extend_from_slice(&[inner, outer, outer_next]);
        indices.extend_from_slice(&[inner, outer_next, inner_next]);
    }
    Blob { corners, indices }
}

/// The unit blob stretched over the box `faces` outline.
fn fit(unit: &Blob, faces: &VoxelFaces) -> Blob {
    let points = faces.top.iter().chain(&faces.left).chain(&faces.right);
    let (mut left, mut right) = (f64::MAX, f64::MIN);
    let (mut top, mut bottom) = (f64::MAX, f64::MIN);
    for point in points {
        left = left.min(point.0);
        right = right.max(point.0);
        top = top.min(point.1);
        bottom = bottom.max(point.1);
    }
    let centre = (((left + right) / 2.0) as f32, ((top + bottom) / 2.0) as f32);
    let radius = (((right - left) / 2.0) as f32, ((bottom - top) / 2.0) as f32);
    Blob {
        corners: unit
            .corners
            .iter()
            .map(|corner| Corner {
                at: (
                    centre.0 + corner.at.0 * radius.0,
                    centre.1 + corner.at.1 * radius.1,
                ),
                weights: corner.weights,
            })
            .collect(),
        indices: unit.indices.clone(),
    }
}

/// A corner's colour when nothing lights it: the three faces' colours mixed by its weights.
pub(crate) fn shaded(corner: &Corner, colours: &[Color; 3]) -> Color {
    let mix = |channel: fn(&Color) -> f32| {
        corner
            .weights
            .iter()
            .zip(colours)
            .map(|(weight, colour)| weight * channel(colour))
            .sum::<f32>()
    };
    Color::new(mix(|c| c.r), mix(|c| c.g), mix(|c| c.b), mix(|c| c.a))
}

#[cfg(test)]
#[path = "blob.test.rs"]
mod tests;
