//! Flames as light: the round blobs of a fire, red at the base to yellow at the tip, drawn in the
//! emissive pass so night never dims them and what stands in front hides them.

use iso::projection::{GridPoint, ProjectionConfig, project_grid_point};
use iso::scene_order::DrawKey;
use macroquad::prelude::Color;

use crate::assets::sprites::{GlowQuad, SpriteDraw};
use crate::effects::fire::{VoxelAt, colour};
use crate::effects::soft_glow;

/// Points round a dot of light.
const OUTLINE: usize = 22;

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
    /// Face colours, lit top first, as `0xRRGGBB`.
    pub colours: [u32; 3],
}

/// The flames of a fire at `time_ms`, from a broad red base to a yellow tip.
pub fn flames(time_ms: f64, phase: f64) -> [Flame; 6] {
    let tau = std::f64::consts::TAU;
    let t = time_ms + phase * 9000.0;
    let wave = |rate: f64, offset: f64| (t / rate + offset * tau).sin();
    let flick = |rate: f64, offset: f64| 0.5 + 0.5 * wave(rate, offset);
    const RED: [u32; 3] = [0xf2461c, 0xd93a14, 0xb82e10];
    const ORANGE: [u32; 3] = [0xff8a24, 0xf0741a, 0xd35f14];
    const YELLOW: [u32; 3] = [0xffd84a, 0xf5c038, 0xdca92c];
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

/// Where `at` falls on screen.
pub(crate) fn screen_of(at: VoxelAt, projection: ProjectionConfig) -> (f64, f64) {
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let screen = project_grid_point(GridPoint { x: at.x, y: at.y }, projection);
    (screen.x, screen.y - at.height * box_height)
}

/// A round dot of light at `centre`, `radii` wide and tall: solid, with a thin soft rim.
pub fn dot(centre: (f64, f64), radii: (f64, f64)) -> Vec<GlowQuad> {
    let point = |ring: f64, step: usize| {
        let angle = step as f64 / OUTLINE as f64 * std::f64::consts::TAU;
        (
            centre.0 + radii.0 * ring * angle.cos(),
            centre.1 + radii.1 * ring * angle.sin(),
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
                point(1.25, step),
                point(1.25, next),
                point(1.0, next),
            ],
            alphas: [1.0, 0.0, 0.0, 1.0],
        });
    }
    quads
}

/// A four-pointed glint of light at `centre`: two thin crossed spikes `reach` pixels long, turned
/// by `turn` radians, bright at the middle and fading to their tips.
pub fn star(centre: (f64, f64), reach: f64, turn: f64) -> Vec<GlowQuad> {
    let waist = reach * 0.16;
    (0..4)
        .map(|arm| {
            let angle = turn + arm as f64 * std::f64::consts::FRAC_PI_2;
            let (along, across) = ((angle.cos(), angle.sin()), (-angle.sin(), angle.cos()));
            let at = |out: f64, side: f64| {
                (
                    centre.0 + along.0 * out + across.0 * side,
                    centre.1 + along.1 * out + across.1 * side,
                )
            };
            GlowQuad {
                corners: [centre, at(waist, waist), at(reach, 0.0), at(waist, -waist)],
                alphas: [1.0, 0.8, 0.0, 0.8],
            }
        })
        .collect()
}

/// A leaf `length` pixels long round `centre`, pointing along `turn` (radians) and turned
/// `flip` radians about its own length, so its width swells and narrows as it tumbles: its two
/// halves either side of the midrib, each a fan of quads out to a rounded edge.
pub fn leaf(centre: (f64, f64), length: f64, turn: f64, flip: f64) -> [Vec<GlowQuad>; 2] {
    const STEPS: usize = 6;
    let along = (turn.cos(), turn.sin());
    let across = (-turn.sin(), turn.cos());
    let half = length / 2.0;
    let wide = length * 0.3 * flip.cos().abs().max(0.12);
    let at = |out: f64, side: f64| {
        (
            centre.0 + along.0 * out + across.0 * side,
            centre.1 + along.1 * out + across.1 * side,
        )
    };
    // The edge from tip to stalk, fullest a little towards the stalk.
    let edge = |side: f64| -> Vec<(f64, f64)> {
        (0..=STEPS)
            .map(|n| {
                let t = n as f64 / STEPS as f64;
                let out = half * (1.0 - 2.0 * t);
                let swell = (std::f64::consts::PI * t).sin().powf(0.8) * (0.8 + 0.2 * t);
                at(out, side * wide * swell)
            })
            .collect()
    };
    let fan = |rim: Vec<(f64, f64)>| -> Vec<GlowQuad> {
        rim.windows(3)
            .step_by(2)
            .map(|w| GlowQuad {
                corners: [centre, w[0], w[1], w[2]],
                alphas: [1.0; 4],
            })
            .collect()
    };
    [fan(edge(1.0)), fan(edge(-1.0))]
}

/// Queues one blob of flame `size` tiles wide at `at` as light, in the voxel box the scene's
/// particles fill: a body of its side colour and a lighter crown of its top colour.
pub fn push_blob(
    key: DrawKey,
    at: VoxelAt,
    size: f64,
    colours: [Color; 3],
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    let foot = screen_of(at, projection);
    let half_width = size * projection.tile_width / 2.0;
    let half_tall = (size * box_height + size * projection.tile_height) / 2.0;
    let middle = (foot.0, foot.1 - size * box_height / 2.0);
    let body = dot(middle, (half_width, half_tall));
    out.push(SpriteDraw::glow(key, body, colours[1]).hidden_by_scene(None));
    let crown = dot(
        (middle.0, middle.1 - half_tall * 0.28),
        (half_width * 0.68, half_tall * 0.6),
    );
    out.push(SpriteDraw::glow(key, crown, colours[0]).hidden_by_scene(None));
}

/// Queues a whole fire at `at` as light: the campfire's flames at `time_ms`, scaled by `(across,
/// up)` of a campfire's.
pub fn push_fire(
    key: DrawKey,
    at: VoxelAt,
    (across, up): (f64, f64),
    (time_ms, phase): (f64, f64),
    projection: ProjectionConfig,
    out: &mut Vec<SpriteDraw>,
) {
    for flame in flames(time_ms, phase) {
        let blob = VoxelAt {
            x: at.x + flame.dx * across,
            y: at.y + flame.dy * across,
            height: at.height + flame.height * up,
        };
        let colours = flame.colours.map(|c| colour(c, 1.0));
        push_blob(key, blob, flame.size * across, colours, projection, out);
    }
}

/// Queues the glow of something that shines on its own (a lantern's glass, the wisp) as light: a
/// faint warm halo `radius` × 3.5 wide, and, unless `body` is off, a bright body in `tone`.
pub fn push_shine(
    key: DrawKey,
    centre: (f64, f64),
    radius: f64,
    (tone, body): (Color, bool),
    out: &mut Vec<SpriteDraw>,
) {
    let halo = soft_glow::spot(centre, (radius * 3.5, radius * 3.5), 1.0);
    out.push(
        SpriteDraw::glow(key, halo, Color::new(1.0, 0.62, 0.25, 0.4 * tone.a))
            .hidden_by_scene(None),
    );
    if body {
        let spot = soft_glow::spot(centre, (radius, radius * 1.1), 1.0);
        out.push(SpriteDraw::glow(key, spot, tone).hidden_by_scene(None));
    }
}

/// Moves the light queued since `from` out of the emissive pass into the scene by day, when
/// nothing dims it: the scene's own pass draws it in depth order and the glow pass, with its
/// target and its blur, is left for the night.
pub(crate) fn light_by_day(
    (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
    from: usize,
    night: f32,
) {
    if night <= 0.0 && from < emissive.len() {
        draws.extend(emissive.drain(from..));
    }
}

#[cfg(test)]
#[path = "flame.test.rs"]
mod tests;
