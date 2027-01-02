//! Tests for the blocks with round edges.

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

/// The area of the outline of `points`.
fn outline(mut points: Vec<(f64, f64)>) -> f64 {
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
    (0..hull.len())
        .map(|i| {
            let (a, b) = (hull[i], hull[(i + 1) % hull.len()]);
            a.0 * b.1 - b.0 * a.1
        })
        .sum::<f64>()
        .abs()
        / 2.0
}

#[test]
fn its_edges_are_as_round_as_a_block_of_leaves() {
    for solid in [&*BLOCK, &*SMOOTH] {
        assert!(solid.corners.len() <= CORNERS);
        for corner in &solid.corners {
            let inner: Spot =
                std::array::from_fn(|axis| corner.spot[axis] - corner.looks[axis] * ROUND);
            assert!(
                inner
                    .iter()
                    .all(|far| (far.abs() - (1.0 - ROUND)).abs() < 1e-9)
            );
        }
    }
    assert_eq!((CUBE.corners.len(), CUBE.facets.len()), (24, 6));
    assert_eq!((BLOCK.corners.len(), BLOCK.facets.len()), (56, 54));
    assert_eq!((SMOOTH.corners.len(), SMOOTH.facets.len()), (152, 150));
}

#[test]
fn what_it_shows_covers_it_once_and_leaves_no_holes() {
    for size in [0.05, 0.3, 1.0] {
        let quads = quads_of(&chunk(size)).concat();
        let mut shown: Vec<GlowQuad> = Vec::new();
        for quad in quads {
            if !shown.iter().any(|one| one.corners == quad.corners) {
                shown.push(quad);
            }
        }
        let whole: f64 = shown.iter().map(area).sum();
        let around = outline(shown.iter().flat_map(|quad| quad.corners).collect());
        assert!(
            (whole / around - 1.0).abs() < 0.03,
            "{size}: {whole} {around}"
        );
    }
}

#[test]
fn every_part_of_it_has_a_tone_that_hides_what_is_behind() {
    let quads = quads_of(&chunk(1.0)).concat();
    for quad in &quads {
        let solid = |one: &GlowQuad| one.corners == quad.corners && one.alphas == [1.0; 4];
        assert!(quads.iter().any(solid));
    }
}

#[test]
fn its_tones_run_into_each_other() {
    assert_eq!(shares(1.0), [1.0; 3]);
    assert_eq!(shares(-1.0), [0.0; 3]);
    let [light, mid, dark] = shares((STEPS[1] + STEPS[2]) / 2.0);
    assert!(light == 0.0 && (mid - 0.5).abs() < 1e-6 && dark == 1.0);
}

#[test]
fn a_spent_one_is_nothing() {
    assert!(quads_of(&chunk(0.0)).is_empty());
}

#[test]
fn heat_goes_from_white_through_red_to_pale_ash() {
    let [hot, orange, red, coal] = [0.0, 0.5, 0.68, 1.0].map(|cold| heat_tones(cold, 0.0)[1]);
    assert!(hot.g > 0.9 && orange.g > red.g && red.r > 2.0 * red.g);
    assert!((coal.r - coal.b).abs() < 0.1 && coal.r > 0.55);
    assert_eq!(heat_tones(-1.0, 0.0), heat_tones(0.0, 0.0));
    assert_eq!(heat_tones(2.0, 0.0), heat_tones(1.0, 0.0));
}

#[test]
fn the_night_darkens_what_is_cold_and_spares_the_fire() {
    assert_eq!(heat_tones(0.4, 1.0), heat_tones(0.4, 0.0));
    assert!(heat_tones(1.0, 1.0)[0].r < heat_tones(1.0, 0.0)[0].r * 0.6);
    assert!(clay_tones(0x8a6a4a)[0].r > clay_tones(0x8a6a4a)[3].r);
}

#[test]
fn what_shines_goes_from_its_core_to_its_body_and_dims() {
    let (core, body) = (0xeef8ff, 0x86c6ff);
    let (new, old) = (
        shine_tones((core, body), 0.0),
        shine_tones((core, body), 1.0),
    );
    assert_eq!(new[0], tone(core, 1.0));
    assert!((0..TONES).all(|index| old[index].r < new[index].r));
    assert!(old[3].b > old[3].r, "it keeps its colour");
}
