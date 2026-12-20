//! Dappled light under the trees: soft spots of sun that slip through the canopy onto the shade on
//! the ground, drifting and twinkling as the wind stirs the leaves. Sunny phases only.

use iso::lighting::BakePhase;
use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};

use crate::assets::sprites::{SpriteDraw, ground_key};
use crate::effects::fire::colour;
use crate::effects::flame::dot;
use crate::lighting::shadow_view::GROUND_SHADOW_LAYER;

/// A tree with leaves overhead, standing at the middle of its cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Canopy {
    pub x: f64,
    pub y: f64,
    /// The ground under it, in blocks.
    pub ground: f64,
}

/// Whether an entity of `kind` has a canopy of leaves that dapples the light under it.
pub fn has_canopy(kind: &str) -> bool {
    let leafy = ["tree", "pine", "fir", "birch", "palm"]
        .iter()
        .any(|word| kind.contains(word));
    let bare = ["dead", "bare", "sprout"]
        .iter()
        .any(|word| kind.contains(word));
    leafy && !bare
}

/// How strongly the dapples show in a phase: under a high sun, faint at dawn and sunset, none in
/// the dark.
pub fn strength_for(phase: BakePhase) -> f32 {
    match phase {
        BakePhase::Morning | BakePhase::Day | BakePhase::Afternoon => 1.0,
        BakePhase::Dawn | BakePhase::Sunset => 0.5,
        BakePhase::Dusk | BakePhase::Night => 0.0,
    }
}

/// Tiles along the shadow, per tile its light falls, the dapples' patch sits from the trunk.
const REACH: f64 = 0.45;
/// The farthest the patch sits from the trunk, in tiles.
const MAX_REACH: f64 = 1.6;
/// Dapples one canopy scatters, before those on a cell's edge are left out.
const COUNT: u32 = 24;
/// Radius of the patch they scatter over, in tiles.
const PATCH: f64 = 0.6;
/// How close to its cell's edge a dapple may lie, as a share of the cell.
const EDGE: f64 = 0.14;
/// Radius of a dapple across, as a share of a tile's width.
const RADIUS: f64 = 0.038;
/// Opacity of a dapple at full strength, and the warm tone of the sun in it.
const ALPHA: f32 = 0.55;
const TONE: u32 = 0xffe89a;

/// Where the dapples of `canopy` gather: a little down its shadow, `dir` the way shadows fall on
/// the ground and `stretch` how long they are.
pub fn patch_centre(canopy: Canopy, dir: (f64, f64), stretch: f64) -> (f64, f64) {
    let reach = (REACH * stretch).min(MAX_REACH);
    (canopy.x + dir.0 * reach, canopy.y + dir.1 * reach)
}

/// A hash of a canopy and a dapple of it, the same every frame.
fn dapple_hash(centre: (f64, f64), n: u32) -> u32 {
    let (x, y) = ((centre.0 * 7.0) as i32, (centre.1 * 7.0) as i32);
    let mut h = (x as u32).wrapping_mul(0x8DA6_B343)
        ^ (y as u32).wrapping_mul(0xD816_3841)
        ^ n.wrapping_mul(0x9E37_79B9);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5BD1_E995);
    h ^ (h >> 15)
}

/// One spot of light: the cell it lies on, where on it (`0..1` both ways), how bright it is now
/// and the share of [`RADIUS`] it is drawn at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dapple {
    pub cell: (i32, i32),
    pub at: (f64, f64),
    pub level: f32,
    pub size: f64,
}

/// The dapples round `centre` at `time_ms`: scattered over a disc of [`PATCH`] tiles, each drifting
/// a little and twinkling as the leaves move. One that would cross the edge of its cell is left out,
/// so the cells drawn after it never cut one off.
pub fn dapples(centre: (f64, f64), time_ms: f64) -> Vec<Dapple> {
    let mut out = Vec::new();
    for n in 0..COUNT {
        let h = dapple_hash(centre, n);
        let unit = |shift: u32| f64::from((h >> shift) & 0xFF) / 255.0;
        let phase = unit(0) * std::f64::consts::TAU;
        let reach = PATCH * unit(8).sqrt();
        let angle = unit(16) * std::f64::consts::TAU;
        let drift = 0.04 * (time_ms / 1900.0 + phase).sin();
        let (x, y) = (
            centre.0 + reach * angle.cos() + drift,
            centre.1 + reach * angle.sin() - drift,
        );
        let at = (x - x.floor(), y - y.floor());
        let inside = |v: f64| (EDGE..=1.0 - EDGE).contains(&v);
        if !inside(at.0) || !inside(at.1) {
            continue;
        }
        let near = (1.0 - reach / PATCH).max(0.0).sqrt();
        let twinkle =
            0.6 + 0.4 * ((time_ms / 520.0 + phase).sin() * (time_ms / 1330.0 + 2.0 * phase).sin());
        out.push(Dapple {
            cell: (x.floor() as i32, y.floor() as i32),
            at,
            level: ((0.35 + 0.65 * near) * twinkle) as f32,
            size: 0.6 + 0.8 * unit(24),
        });
    }
    out
}

/// Queues the dapples under `canopies` into the scene, each over the ground of its cell
/// (`ground_at`, in blocks) and under whatever stands on it.
pub fn collect(
    canopies: &[Canopy],
    (dir, stretch, strength): ((f64, f64), f64, f32),
    time_ms: f64,
    projection: ProjectionConfig,
    ground_at: &dyn Fn(i32, i32) -> Option<f64>,
    draws: &mut Vec<SpriteDraw>,
) {
    if strength <= 0.0 {
        return;
    }
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let radius = RADIUS * projection.tile_width;
    for canopy in canopies {
        for dapple in dapples(patch_centre(*canopy, dir, stretch), time_ms) {
            let Some(ground) = ground_at(dapple.cell.0, dapple.cell.1) else {
                continue;
            };
            let (x, y) = (
                f64::from(dapple.cell.0) + dapple.at.0,
                f64::from(dapple.cell.1) + dapple.at.1,
            );
            let screen = project_grid_point(GridPoint { x, y }, projection);
            let centre = (screen.x, screen.y - ground * box_height);
            let r = radius * dapple.size;
            let key = ground_key(
                f64::from(dapple.cell.0) + 0.5,
                f64::from(dapple.cell.1) + 0.5,
                ground,
                GROUND_SHADOW_LAYER,
                projection.tile_height,
            );
            draws.push(SpriteDraw::glow(
                key,
                dot(centre, (r, r * 0.5)),
                colour(TONE, ALPHA * strength * dapple.level),
            ));
        }
    }
}

#[cfg(test)]
#[path = "dapples.test.rs"]
mod tests;
