//! Where one atlas sprite goes on screen, and how big it is drawn.

use crate::assets::ink::InkBox;
use crate::projection::ScreenPoint;

/// Where to draw a frame, in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteLayout {
    /// Left edge of the rectangle the frame is drawn into.
    pub x: f64,
    /// Top edge of that rectangle.
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Places an asset's artwork so that it lands where it was drawn, relative to `ground`: the
/// projected centre of the top face of the cell the asset stands on.
pub fn ink_layout(ground: ScreenPoint, ink: InkBox, tile_width: f64) -> SpriteLayout {
    SpriteLayout {
        x: ground.x + ink.x * tile_width,
        y: ground.y + ink.y * tile_width,
        width: ink.width * tile_width,
        height: ink.height * tile_width,
    }
}

/// One band of a sprite's artwork: the part of it that stands on a single cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpriteBand {
    corners: [(f64, f64); 8],
    uvs: [(f64, f64); 8],
    len: usize,
}

impl SpriteBand {
    pub fn corners(&self) -> &[(f64, f64)] {
        &self.corners[..self.len]
    }

    /// Where each corner reads the whole artwork, as `(along, down)` fractions of the layout's
    /// width and height; a sheared band keeps these un-sheared.
    pub fn uvs(&self) -> &[(f64, f64)] {
        &self.uvs[..self.len]
    }
}

/// The band of a multi-cell sprite that stands on the `index`-th cell of its footprint.
pub fn footprint_band(
    layout: SpriteLayout,
    centre: ScreenPoint,
    step: (f64, f64),
    index: i32,
    cells: i32,
    bleed: f64,
) -> Option<SpriteBand> {
    let mut band = SpriteBand {
        corners: [
            (layout.x, layout.y),
            (layout.x + layout.width, layout.y),
            (layout.x + layout.width, layout.y + layout.height),
            (layout.x, layout.y + layout.height),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
        ],
        uvs: [
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
        ],
        len: 4,
    };
    if cells <= 1 || step.0 == 0.0 {
        return Some(band);
    }
    let sign = step.0.signum();
    let along = move |p: (f64, f64)| (p.0 - centre.x) * sign;
    let cell = step.0.abs();
    if index < cells - 1 {
        band = clip(band, |p| f64::from(index + 1) * cell + bleed - along(p))?;
    }
    if index > 0 {
        band = clip(band, |p| along(p) - f64::from(index) * cell + bleed)?;
    }
    Some(band)
}

/// `layout` as one band, whole: the starting point of a cut.
pub fn whole_band(layout: SpriteLayout) -> SpriteBand {
    let right = layout.x + layout.width;
    let bottom = layout.y + layout.height;
    let mut band = SpriteBand {
        corners: [(0.0, 0.0); 8],
        uvs: [(0.0, 0.0); 8],
        len: 0,
    };
    for (corner, uv) in [
        ((layout.x, layout.y), (0.0, 0.0)),
        ((right, layout.y), (1.0, 0.0)),
        ((right, bottom), (1.0, 1.0)),
        ((layout.x, bottom), (0.0, 1.0)),
    ] {
        band.push(corner, uv);
    }
    band
}

/// The part of `band` between the vertical lines at `left` and `right` (screen `x`, either may be
/// open): how a block of ground loses the tip of a corner that has water on both sides.
pub fn band_columns(band: SpriteBand, left: Option<f64>, right: Option<f64>) -> Option<SpriteBand> {
    let mut band = band;
    if let Some(left) = left {
        band = clip(band, |p| p.0 - left)?;
    }
    if let Some(right) = right {
        band = clip(band, |p| right - p.0)?;
    }
    Some(band)
}

/// The part of `band` between the horizontal lines at `top` and `bottom` (screen `y`, either may be
/// open), each moved out by `bleed`: how a screen column holding several cells of a footprint is
/// cut across, the nearer cell taking the lower part.
pub fn band_rows(
    band: SpriteBand,
    top: Option<f64>,
    bottom: Option<f64>,
    bleed: f64,
) -> Option<SpriteBand> {
    let mut band = band;
    if let Some(top) = top {
        band = clip(band, |p| p.1 - top + bleed)?;
    }
    if let Some(bottom) = bottom {
        band = clip(band, |p| bottom + bleed - p.1)?;
    }
    Some(band)
}

/// The piece of `layout` above (`top`) or below the horizontal line at `cut`, `cut` being a
/// fraction of the height from the top, clamped to `(0, 1)`; `None` when the cut splits off
/// nothing.
pub fn sway_band(layout: SpriteLayout, cut: f64, shear: f64, top: bool) -> Option<SpriteBand> {
    if !cut.is_finite() {
        return None;
    }
    let cut = cut.clamp(0.0, 1.0);
    if cut <= 0.0 || cut >= 1.0 {
        return None;
    }
    let right = layout.x + layout.width;
    let cut_y = layout.y + layout.height * cut;
    let bottom = layout.y + layout.height;
    let (corners, uvs) = if top {
        (
            [
                (layout.x + shear, layout.y),
                (right + shear, layout.y),
                (right, cut_y),
                (layout.x, cut_y),
            ],
            [(0.0, 0.0), (1.0, 0.0), (1.0, cut), (0.0, cut)],
        )
    } else {
        (
            [
                (layout.x, cut_y),
                (right, cut_y),
                (right, bottom),
                (layout.x, bottom),
            ],
            [(0.0, cut), (1.0, cut), (1.0, 1.0), (0.0, 1.0)],
        )
    };
    let mut band = SpriteBand {
        corners: [(0.0, 0.0); 8],
        uvs: [(0.0, 0.0); 8],
        len: 4,
    };
    band.corners[..4].copy_from_slice(&corners);
    band.uvs[..4].copy_from_slice(&uvs);
    Some(band)
}

/// The quad `corners` (top-left, top-right, bottom-right, bottom-left, as a leant or turned body is drawn) cut along a wavy line into thin vertical strips, the
/// pieces above (`top`) or below it. The line sits `cut` of the way down, rising and falling by up to
/// `amplitude` (a fraction of the height) as a wave of `waves` crests across, shifted by `phase`.
pub fn wavy_bands(
    corners: [(f64, f64); 4],
    cut: f64,
    wave: (f64, f64, f64),
    strips: usize,
    top: bool,
) -> Vec<SpriteBand> {
    let (amplitude, waves, phase) = wave;
    let at = |u: f64, v: f64| {
        let upper = (
            corners[0].0 + (corners[1].0 - corners[0].0) * u,
            corners[0].1 + (corners[1].1 - corners[0].1) * u,
        );
        let lower = (
            corners[3].0 + (corners[2].0 - corners[3].0) * u,
            corners[3].1 + (corners[2].1 - corners[3].1) * u,
        );
        (
            upper.0 + (lower.0 - upper.0) * v,
            upper.1 + (lower.1 - upper.1) * v,
        )
    };
    let line = |u: f64| {
        (cut + amplitude * (u * waves * std::f64::consts::TAU + phase).sin()).clamp(0.02, 0.98)
    };
    (0..strips)
        .map(|i| {
            let (u0, u1) = (i as f64 / strips as f64, (i + 1) as f64 / strips as f64);
            let (c0, c1) = (line(u0), line(u1));
            let (v0, v1) = if top { (0.0, 0.0) } else { (c0, c1) };
            let (w0, w1) = if top { (c0, c1) } else { (1.0, 1.0) };
            let points = [at(u0, v0), at(u1, v1), at(u1, w1), at(u0, w0)];
            let mut band = SpriteBand {
                corners: [(0.0, 0.0); 8],
                uvs: [(0.0, 0.0); 8],
                len: 4,
            };
            band.corners[..4].copy_from_slice(&points);
            band.uvs[..4].copy_from_slice(&[(u0, v0), (u1, v1), (u1, w1), (u0, w0)]);
            band
        })
        .collect()
}

/// The part of `band`, a piece of `layout`, above (`top`) or below the horizontal line at `cut`
/// (a fraction of the layout's height from its top). The top part leans sideways by up to `shear`
/// pixels, none at the cut and all of it at the layout's top, so a multi-cell sprite sways whole.
pub fn sway_cut(
    band: SpriteBand,
    layout: SpriteLayout,
    cut: f64,
    shear: f64,
    top: bool,
) -> Option<SpriteBand> {
    if !cut.is_finite() || cut <= 0.0 || cut >= 1.0 {
        return None;
    }
    let cut_y = layout.y + layout.height * cut;
    let mut out = clip(band, |p| if top { cut_y - p.1 } else { p.1 - cut_y })?;
    if top {
        let reach = cut_y - layout.y;
        for corner in &mut out.corners[..out.len] {
            corner.0 += shear * ((cut_y - corner.1) / reach).clamp(0.0, 1.0);
        }
    }
    Some(out)
}

/// Sutherland–Hodgman: the part of a convex polygon where `inside` is not negative.
fn clip(band: SpriteBand, inside: impl Fn((f64, f64)) -> f64) -> Option<SpriteBand> {
    let mut out = SpriteBand {
        corners: [(0.0, 0.0); 8],
        uvs: [(0.0, 0.0); 8],
        len: 0,
    };
    let corners = band.corners();
    for (i, &to) in corners.iter().enumerate() {
        let from = corners[(i + corners.len() - 1) % corners.len()];
        let uv_from = band.uvs()[(i + corners.len() - 1) % corners.len()];
        let uv_to = band.uvs()[i];
        let (d_from, d_to) = (inside(from), inside(to));
        if (d_from < 0.0) != (d_to < 0.0) {
            let t = d_from / (d_from - d_to);
            let corner = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
            let uv = (
                uv_from.0 + (uv_to.0 - uv_from.0) * t,
                uv_from.1 + (uv_to.1 - uv_from.1) * t,
            );
            out.push(corner, uv);
        }
        if d_to >= 0.0 {
            out.push(to, uv_to);
        }
    }
    (out.len >= 3).then_some(out)
}

impl SpriteBand {
    fn push(&mut self, corner: (f64, f64), uv: (f64, f64)) {
        let same = |a: (f64, f64)| (a.0 - corner.0).abs() < 1e-9 && (a.1 - corner.1).abs() < 1e-9;
        if self.len > 0 && (same(self.corners[self.len - 1]) || same(self.corners[0])) {
            return;
        }
        if self.len < self.corners.len() {
            self.corners[self.len] = corner;
            self.uvs[self.len] = uv;
            self.len += 1;
        }
    }
}

#[cfg(test)]
#[path = "layout.test.rs"]
mod tests;
