//! Flames as light: tongues of nested colour bands, red at the rim and nearly white at the core,
//! drawn in the emissive pass so night never dims them and what stands in front hides them.

use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};
use iso::scene_order::DrawKey;
use macroquad::prelude::Color;

use crate::assets::sprites::{GlowQuad, SpriteDraw};
use crate::effects::fire::{VoxelAt, colour};
use crate::effects::soft_glow;

/// Points round one band's outline.
const OUTLINE: usize = 22;
/// The soft rim outside each band, as a share of its size.
const FEATHER: f64 = 0.14;

/// The bands of a tongue, rim first: `(share of the width, share of the height, colour, alpha)`.
/// The inner ones sit low, so the hot core is at the foot as in a real flame.
pub(crate) const BANDS: [(f64, f64, u32, f32); 4] = [
    (1.0, 1.0, 0xe8461c, 0.92),
    (0.74, 0.8, 0xff8a26, 1.0),
    (0.5, 0.58, 0xffc63f, 1.0),
    (0.27, 0.32, 0xfff1c2, 1.0),
];

/// One tongue of flame, in screen pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tongue {
    /// The foot of the tongue on screen.
    pub foot: (f64, f64),
    /// Half its width at the widest.
    pub half_width: f64,
    /// From the foot to the tip.
    pub height: f64,
    /// How far the tip sways sideways.
    pub lean: f64,
    /// The phase of its ripple, in radians.
    pub ripple: f64,
}

/// The outline of a tongue scaled to `(across, up)` of its size: a round bulb at the foot that
/// tapers to a leaning tip, rippling along its sides.
pub fn outline(tongue: &Tongue, (across, up): (f64, f64)) -> Vec<(f64, f64)> {
    let width = tongue.half_width * across;
    let height = (tongue.height * up).max(width * 1.2);
    let (fx, fy) = tongue.foot;
    let bulb = width;
    let mut points = Vec::with_capacity(OUTLINE);
    let half = OUTLINE / 2;
    // The right side from the bulb's middle up to the tip, then the left side back down.
    for step in 0..=half {
        let t = step as f64 / half as f64;
        let taper = (1.0 - t).powf(1.25);
        let ripple = 0.12 * width * t * (t * 7.0 - tongue.ripple).sin();
        let x = width * taper + tongue.lean * up * t * t + ripple;
        let y = bulb + (height - bulb) * t;
        points.push((fx + x, fy - y));
    }
    for step in (0..half).rev() {
        let t = step as f64 / half as f64;
        let taper = (1.0 - t).powf(1.25);
        let ripple = 0.12 * width * t * (t * 7.0 - tongue.ripple + 1.7).sin();
        let x = -width * taper + tongue.lean * up * t * t + ripple;
        let y = bulb + (height - bulb) * t;
        points.push((fx + x, fy - y));
    }
    // The bulb under it: half a squashed circle.
    for step in 1..half {
        let angle = std::f64::consts::PI * step as f64 / half as f64;
        points.push((
            fx - width * angle.cos(),
            fy - bulb + bulb * 0.8 * angle.sin(),
        ));
    }
    points
}

/// The glow quads of one band: a fan from inside the bulb to the outline at `alpha`, and a thin rim
/// fading to nothing outside it.
pub fn band_quads(tongue: &Tongue, scale: (f64, f64), alpha: f32) -> Vec<GlowQuad> {
    let rim = outline(tongue, scale);
    let centre = (
        tongue.foot.0 + tongue.lean * scale.1 * 0.1,
        tongue.foot.1 - tongue.half_width * scale.0 * 1.1,
    );
    let out = |p: (f64, f64)| {
        (
            p.0 + (p.0 - centre.0) * FEATHER,
            p.1 + (p.1 - centre.1) * FEATHER,
        )
    };
    let mut quads = Vec::with_capacity(rim.len() * 2);
    for (i, &here) in rim.iter().enumerate() {
        let next = rim[(i + 1) % rim.len()];
        quads.push(GlowQuad {
            corners: [centre, here, next, centre],
            alphas: [alpha; 4],
        });
        quads.push(GlowQuad {
            corners: [here, out(here), out(next), next],
            alphas: [alpha, 0.0, 0.0, alpha],
        });
    }
    quads
}

/// A round dot of light `radius` pixels wide at `centre`: solid, with a thin soft rim.
pub fn dot(centre: (f64, f64), radius: f64) -> Vec<GlowQuad> {
    let point = |ring: f64, step: usize| {
        let angle = step as f64 / OUTLINE as f64 * std::f64::consts::TAU;
        (
            centre.0 + radius * ring * angle.cos(),
            centre.1 + radius * ring * angle.sin(),
        )
    };
    let mut quads = Vec::with_capacity(OUTLINE * 2);
    for step in 0..OUTLINE {
        let next = (step + 1) % OUTLINE;
        quads.push(GlowQuad {
            corners: [centre, point(1.0, step), point(1.0, next), centre],
            alphas: [1.0; 4],
        });
        quads.push(GlowQuad {
            corners: [
                point(1.0, step),
                point(1.6, step),
                point(1.6, next),
                point(1.0, next),
            ],
            alphas: [1.0, 0.0, 0.0, 1.0],
        });
    }
    quads
}

/// Queues every band of `tongue` as light, rim first, at `strength` of their own alpha.
pub fn push_tongue(key: DrawKey, tongue: &Tongue, strength: f32, out: &mut Vec<SpriteDraw>) {
    for (index, (across, up, rgb, alpha)) in BANDS.into_iter().enumerate() {
        // Each inner band sways a touch out of step with the one round it.
        let own = Tongue {
            lean: tongue.lean * (1.0 - 0.18 * index as f64),
            ripple: tongue.ripple + 0.6 * index as f64,
            ..*tongue
        };
        let quads = band_quads(&own, (across, up), 1.0);
        out.push(SpriteDraw::glow(key, quads, colour(rgb, alpha * strength)).hidden_by_scene(None));
    }
}

/// A fire's tongues at `time_ms`, standing at `at` and `size` times a campfire's: a tall middle
/// one between two shorter ones, each flickering on its own beat, and a lick that breaks off the
/// top and climbs away.
pub fn fire_tongues(
    at: VoxelAt,
    size: f64,
    time_ms: f64,
    phase: f64,
    projection: ProjectionConfig,
) -> Vec<Tongue> {
    let tau = std::f64::consts::TAU;
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let foot = screen_of(at, projection);
    let t = time_ms + phase * 9000.0;
    let wave = |rate: f64, offset: f64| (t / rate + offset * tau).sin();
    let flick = |rate: f64, offset: f64| 0.5 + 0.5 * wave(rate, offset);
    let width = projection.tile_width * 0.085 * size;
    let tall = box_height * 0.8 * size;
    let mut tongues = vec![
        Tongue {
            foot: (foot.0 - width * 0.75, foot.1 + width * 0.1),
            half_width: width * (0.5 + 0.06 * flick(170.0, 0.3)),
            height: tall * (0.5 + 0.12 * flick(140.0, 0.1)),
            lean: width * 0.5 * wave(260.0, 0.2) - width * 0.25,
            ripple: t / 70.0,
        },
        Tongue {
            foot: (foot.0 + width * 0.75, foot.1 + width * 0.1),
            half_width: width * (0.48 + 0.06 * flick(190.0, 0.7)),
            height: tall * (0.55 + 0.12 * flick(120.0, 0.6)),
            lean: width * 0.5 * wave(240.0, 0.8) + width * 0.25,
            ripple: t / 64.0 + 2.0,
        },
        Tongue {
            foot,
            half_width: width * (0.8 + 0.06 * flick(150.0, 0.5)),
            height: tall * (0.85 + 0.15 * flick(110.0, 0.0) + 0.06 * flick(47.0, 0.4)),
            lean: width * 0.7 * wave(300.0, 0.45),
            ripple: t / 58.0 + 4.0,
        },
    ];
    // A lick of flame that tears off the tip and climbs, shrinking, every so often.
    let cycle = 520.0;
    let life = ((t / cycle) % 1.0 + 1.0) % 1.0;
    let lick = (1.0 - life).powf(1.5);
    if lick > 0.05 {
        let beat = (t / cycle).floor();
        let side = (((beat * 12.9898).sin() * 43758.5453).fract() - 0.5) * 0.6;
        tongues.push(Tongue {
            foot: (
                foot.0 + side * width * 0.9,
                foot.1 - tall * (0.62 + 0.55 * life),
            ),
            half_width: width * 0.3 * lick,
            height: tall * 0.32 * lick,
            lean: side * width * 0.4,
            ripple: t / 50.0,
        });
    }
    tongues
}

/// Where `at` falls on screen.
pub(crate) fn screen_of(at: VoxelAt, projection: ProjectionConfig) -> (f64, f64) {
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let screen = project_grid_point(GridPoint { x: at.x, y: at.y }, projection);
    (screen.x, screen.y - at.height * box_height)
}

/// Queues a candle's flame at `at` as light: one small tongue that wavers at `time_ms`.
pub fn push_candle(
    key: DrawKey,
    at: VoxelAt,
    (time_ms, phase): (f64, f64),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let wave = |rate: f64, offset: f64| (time_ms / rate + phase + offset).sin();
    let width = projection.tile_width * 0.016;
    let tongue = Tongue {
        foot: screen_of(at, projection),
        half_width: width * (1.0 + 0.1 * wave(120.0, 1.0)),
        height: box_height * (0.07 + 0.012 * wave(90.0, 2.0)),
        lean: width * 0.6 * wave(170.0, 0.0),
        ripple: time_ms / 60.0 + phase,
    };
    push_tongue(key, &tongue, 1.0, out);
}

/// Queues the wisp's flame at `at`, `size` times a campfire's, as light: one round-footed tongue
/// that wavers on its own, in a soft warm halo.
pub fn push_wisp(
    key: DrawKey,
    at: VoxelAt,
    size: f64,
    time_ms: f64,
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let foot = screen_of(at, projection);
    let wave = |rate: f64, offset: f64| (time_ms / rate + offset).sin();
    let width = projection.tile_width * 0.09 * size;
    let halo = soft_glow::spot(
        (foot.0, foot.1 - width * 1.4),
        (width * 4.0, width * 4.0),
        1.0,
    );
    let warm = 0.2 + 0.04 * wave(83.0, 0.0);
    out.push(
        SpriteDraw::glow(key, halo, Color::new(1.0, 0.6, 0.22, warm as f32)).hidden_by_scene(None),
    );
    let tongue = Tongue {
        foot,
        half_width: width * (1.0 + 0.06 * wave(110.0, 1.0)),
        height: box_height * 0.62 * size * (1.0 + 0.12 * wave(95.0, 2.0) + 0.05 * wave(41.0, 0.5)),
        lean: width * 0.35 * wave(260.0, 0.3),
        ripple: time_ms / 60.0,
    };
    push_tongue(key, &tongue, 1.0, out);
}

/// Queues the glow of something that shines on its own (a lantern's glass) as light: a bright
/// body `radius` pixels wide in `tone` and a faint warm halo round it.
pub fn push_shine(
    key: DrawKey,
    centre: (f64, f64),
    radius: f64,
    tone: Color,
    out: &mut Vec<SpriteDraw>,
) {
    let halo = soft_glow::spot(centre, (radius * 3.5, radius * 3.5), 1.0);
    out.push(
        SpriteDraw::glow(key, halo, Color::new(1.0, 0.62, 0.25, 0.4 * tone.a))
            .hidden_by_scene(None),
    );
    let body = soft_glow::spot(centre, (radius, radius * 1.1), 1.0);
    out.push(SpriteDraw::glow(key, body, tone).hidden_by_scene(None));
}

/// Queues a whole fire at `at`, `size` times a campfire's, as light.
pub fn push_fire(
    key: DrawKey,
    at: VoxelAt,
    (size, strength): (f64, f32),
    (time_ms, phase): (f64, f64),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    for tongue in fire_tongues(at, size, time_ms, phase, projection) {
        push_tongue(key, &tongue, strength, out);
    }
}

#[cfg(test)]
#[path = "flame.test.rs"]
mod tests;
