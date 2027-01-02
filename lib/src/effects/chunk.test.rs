//! Tests for the lumps with cut corners.

use super::*;
use crate::assets::sprites::DrawKind;

const PROJECTION: ProjectionConfig = ProjectionConfig {
    tile_width: 128.0,
    tile_height: 64.0,
    elevation_step: Some(64.0),
    origin_x: 0.0,
    origin_y: 0.0,
};

const KEY: DrawKey = DrawKey {
    depth: 0.0,
    layer: 0,
};

fn chunk(size: f64) -> Chunk {
    Chunk {
        at: AirPoint::default(),
        size,
        turn: (0.7, 0.2),
        seed: 0.3,
    }
}

/// The quads of each tone `chunk` queues.
fn quads_of(chunk: &Chunk) -> Vec<Vec<GlowQuad>> {
    let mut out = Vec::new();
    chunk.push(KEY, heat_tones(0.3, 0.0), PROJECTION, &mut out);
    out.into_iter()
        .filter_map(|draw| match draw.kind {
            DrawKind::Glow { quads, .. } => Some(quads),
            _ => None,
        })
        .collect()
}

/// The area of a quad on the screen.
fn area(quad: &GlowQuad) -> f64 {
    let c = quad.corners;
    (0..4)
        .map(|i| c[i].0 * c[(i + 1) % 4].1 - c[(i + 1) % 4].0 * c[i].1)
        .sum::<f64>()
        .abs()
        / 2.0
}

#[test]
fn a_chunk_shows_half_its_facets_in_a_few_flat_tones() {
    let tones = quads_of(&chunk(1.0));
    assert!((2..=TONES).contains(&tones.len()), "{}", tones.len());
    let facets: usize = tones.iter().map(Vec::len).sum();
    assert!((9..=17).contains(&facets), "{facets} of 26");
}

#[test]
fn its_facets_cover_it_once_and_leave_no_holes() {
    let quads: Vec<GlowQuad> = quads_of(&chunk(1.0)).concat();
    let whole: f64 = quads.iter().map(area).sum();
    let mut points: Vec<(f64, f64)> = quads.iter().flat_map(|quad| quad.corners).collect();
    points.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    let turn = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| {
        (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)
    };
    let chain = |points: &mut dyn Iterator<Item = (f64, f64)>| {
        let mut hull: Vec<(f64, f64)> = Vec::new();
        for point in points {
            while hull.len() > 1 && turn(hull[hull.len() - 2], hull[hull.len() - 1], point) <= 0.0 {
                hull.pop();
            }
            hull.push(point);
        }
        hull.pop();
        hull
    };
    let mut hull = chain(&mut points.iter().copied());
    hull.extend(chain(&mut points.iter().rev().copied()));
    let around = (0..hull.len())
        .map(|i| {
            let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        .abs()
        / 2.0;
    assert!((whole / around - 1.0).abs() < 0.06, "{whole} {around}");
}

#[test]
fn a_small_one_is_a_plain_cube_and_a_spent_one_is_nothing() {
    let facets: usize = quads_of(&chunk(0.1)).iter().map(Vec::len).sum();
    assert!((1..=3).contains(&facets), "{facets}");
    assert!(quads_of(&chunk(0.0)).is_empty());
}

#[test]
fn heat_goes_from_white_through_red_to_charcoal() {
    let [hot, orange, red, coal] = [0.0, 0.5, 0.68, 1.0].map(|cold| heat_tones(cold, 0.0)[1]);
    assert!(hot.g > 0.9 && orange.g > red.g && red.r > 2.0 * red.g);
    assert!((coal.r - coal.b).abs() < 0.05 && coal.r < 0.35);
    assert_eq!(heat_tones(-1.0, 0.0), heat_tones(0.0, 0.0));
    assert_eq!(heat_tones(2.0, 0.0), heat_tones(1.0, 0.0));
}

#[test]
fn the_night_darkens_what_is_cold_and_spares_the_fire() {
    assert_eq!(heat_tones(0.4, 1.0), heat_tones(0.4, 0.0));
    assert!(heat_tones(1.0, 1.0)[0].r < heat_tones(1.0, 0.0)[0].r * 0.6);
    assert!(clay_tones(0x8a6a4a)[0].r > clay_tones(0x8a6a4a)[3].r);
}
