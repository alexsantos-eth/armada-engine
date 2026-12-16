//! A soft spot of light drawn over the graded scene: a fan of flat quads whose alpha falls from
//! the middle to nothing at the rim, so it has no edge. The fireflies, the bioluminescence of the
//! plants and anything else that glows without a shape of its own use it.

use macroquad::prelude::Color;

use crate::assets::sprites::GlowQuad;

/// Triangles round the spot: enough for the rim to read as round.
const SEGMENTS: usize = 10;
/// The rings of the fan as `(share of the radius, share of the alpha)`; the rim, at the end, is
/// always clear.
const RINGS: [(f64, f32); 2] = [(0.5, 0.3), (1.0, 0.0)];

/// The quads of a spot of light at `centre` on screen, `radii` wide and tall, opaque at `alpha` in
/// the middle.
pub fn spot(centre: (f64, f64), radii: (f64, f64), alpha: f32) -> Vec<GlowQuad> {
    let point = |ring: f64, segment: usize| {
        let angle = segment as f64 / SEGMENTS as f64 * std::f64::consts::TAU;
        (
            centre.0 + radii.0 * ring * angle.cos(),
            centre.1 + radii.1 * ring * angle.sin(),
        )
    };
    let mut quads = Vec::with_capacity(SEGMENTS * RINGS.len());
    for segment in 0..SEGMENTS {
        let next = (segment + 1) % SEGMENTS;
        let (inner, share) = RINGS[0];
        quads.push(GlowQuad {
            corners: [centre, point(inner, segment), point(inner, next), centre],
            alphas: [alpha, alpha * share, alpha * share, alpha],
        });
        for pair in RINGS.windows(2) {
            let ((from, from_share), (to, to_share)) = (pair[0], pair[1]);
            quads.push(GlowQuad {
                corners: [
                    point(from, segment),
                    point(to, segment),
                    point(to, next),
                    point(from, next),
                ],
                alphas: [
                    alpha * from_share,
                    alpha * to_share,
                    alpha * to_share,
                    alpha * from_share,
                ],
            });
        }
    }
    quads
}

/// An `0xRRGGBB` tone as an opaque colour.
pub fn tone(rgb: u32) -> Color {
    crate::effects::fire::colour(rgb, 1.0)
}
