//! The clay blob every particle is drawn as: a soft rounded lump inside the box of a voxel.

use iso::player::VoxelFaces;
use macroquad::prelude::Color;

/// Corners round the rim of a blob.
pub(crate) const SEGMENTS: usize = 14;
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
    let place = |across: f32, down: f32| Corner {
        at: (centre.0 + across * radius.0, centre.1 + down * radius.1),
        weights: weights(across, down),
    };
    let mut corners = vec![place(HIGHLIGHT.0, HIGHLIGHT.1)];
    for ring in [INNER, 1.0] {
        for step in 0..SEGMENTS {
            let angle = std::f32::consts::TAU * step as f32 / SEGMENTS as f32;
            corners.push(place(ring * angle.cos(), ring * angle.sin()));
        }
    }
    let segments = SEGMENTS as u16;
    let mut indices = Vec::new();
    for step in 0..segments {
        let next = (step + 1) % segments;
        let (inner, inner_next) = (1 + step, 1 + next);
        let (outer, outer_next) = (1 + segments + step, 1 + segments + next);
        indices.extend_from_slice(&[0, inner, inner_next]);
        indices.extend_from_slice(&[inner, outer, outer_next]);
        indices.extend_from_slice(&[inner, outer_next, inner_next]);
    }
    Blob { corners, indices }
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
