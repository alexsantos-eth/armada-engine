use iso::projection::ProjectionConfig;
use iso::scene_order::DrawKey;
use iso_engine::particles::{AirPoint, BallStyle, GlowShapes, ShineStyle, tone};
use macroquad::prelude::Color;

use crate::assets::sprites::SpriteDraw;

/// How the lights of the effects are cut.
pub(crate) const SHAPES: GlowShapes = GlowShapes::DEFAULT;
/// How a tongue of flame is drawn.
pub(crate) const TONGUE: BallStyle = BallStyle::DEFAULT;
/// How what shines on its own, a lantern's glass or the wisp, is drawn.
pub(crate) const SHINE: ShineStyle = ShineStyle::DEFAULT;

/// One tongue of flame: where it stands in the cell, how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flame {
    /// Columns east of the cell centre.
    pub dx: f64,
    /// Columns south of the cell centre.
    pub dy: f64,
    /// Blocks above the ground the tongue's foot is.
    pub height: f64,
    /// Width of the tongue, in tiles.
    pub size: f64,
    /// The tones of its crown and of its body, as `0xRRGGBB`.
    pub colours: (u32, u32),
}

impl Flame {
    /// The colours of its crown and of its body.
    pub(crate) fn tones(&self) -> (Color, Color) {
        opaque(self.colours)
    }
}

/// Two tones `0xRRGGBB` as opaque colours.
pub(crate) fn opaque((crown, body): (u32, u32)) -> (Color, Color) {
    (tone(crown, 1.0), tone(body, 1.0))
}

/// The flames of a fire at `time_ms`, from a broad red base to a yellow tip.
pub fn flames(time_ms: f64, phase: f64) -> [Flame; 6] {
    let tau = std::f64::consts::TAU;
    let t = time_ms + phase * 9000.0;
    let wave = |rate: f64, offset: f64| (t / rate + offset * tau).sin();
    let flick = |rate: f64, offset: f64| 0.5 + 0.5 * wave(rate, offset);
    const RED: (u32, u32) = (0xf2461c, 0xd93a14);
    const ORANGE: (u32, u32) = (0xff8a24, 0xf0741a);
    const YELLOW: (u32, u32) = (0xffd84a, 0xf5c038);
    [
        Flame {
            dx: 0.0,
            dy: 0.0,
            height: 0.054,
            size: 0.101,
            colours: RED,
        },
        Flame {
            dx: 0.045 * wave(310.0, 0.1),
            dy: -0.045 * wave(270.0, 0.4),
            height: 0.121 + 0.03 * flick(180.0, 0.2),
            size: 0.074 + 0.015 * flick(230.0, 0.5),
            colours: ORANGE,
        },
        Flame {
            dx: -0.05 * wave(290.0, 0.7),
            dy: 0.05 * wave(330.0, 0.3),
            height: 0.108 + 0.04 * flick(150.0, 0.8),
            size: 0.066 + 0.02 * flick(210.0, 0.1),
            colours: ORANGE,
        },
        Flame {
            dx: 0.02 * wave(240.0, 0.9),
            dy: 0.02 * wave(260.0, 0.6),
            height: 0.203 + 0.07 * flick(130.0, 0.35),
            size: 0.055 + 0.02 * flick(170.0, 0.45),
            colours: ORANGE,
        },
        Flame {
            dx: 0.015 * wave(200.0, 0.2),
            dy: -0.015 * wave(220.0, 0.8),
            height: 0.284 + 0.09 * flick(110.0, 0.0),
            size: 0.037 + 0.02 * flick(140.0, 0.6),
            colours: YELLOW,
        },
        Flame {
            dx: -0.01 * wave(180.0, 0.5),
            dy: 0.012 * wave(160.0, 0.1),
            height: 0.378 + 0.1 * flick(95.0, 0.55),
            size: 0.023 + 0.014 * flick(120.0, 0.9),
            colours: YELLOW,
        },
    ]
}

/// Queues a whole fire at `at` as light: the campfire's flames at `time_ms`, scaled by `(across, up)`.
pub fn push_fire(
    key: DrawKey,
    at: AirPoint,
    (across, up): (f64, f64),
    (time_ms, phase): (f64, f64),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    for flame in flames(time_ms, phase) {
        let blob = at.moved(flame.dx * across, flame.dy * across, flame.height * up);
        let size = flame.size * across;
        TONGUE.push(key, (blob, size), flame.tones(), projection, out);
    }
}

#[cfg(test)]
#[path = "flame.test.rs"]
mod tests;
