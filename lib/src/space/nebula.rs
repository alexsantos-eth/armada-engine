//! The violet nebula behind the loading planet: painted per pixel by one shader (warped clouds that
//! ring the screen, magenta threads along their edges and twinkling stars), so it stays sharp at
//! any size and drifts slowly instead of being a still picture.

use macroquad::miniquad::{PipelineParams, UniformDesc, UniformType};
use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;

varying vec2 uv;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    uv = texcoord;
    gl_Position = Projection * Model * vec4(position, 1.0);
}"#;

const FRAGMENT: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

varying vec2 uv;

uniform float Time;
uniform float Aspect;
uniform float Height;
uniform vec2 Pan;

float hash(vec2 p) {
    p = fract(p * vec2(123.34, 456.21));
    p += dot(p, p + 45.32);
    return fract(p.x * p.y);
}

float noise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    vec2 u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i), hash(i + vec2(1.0, 0.0)), u.x),
               mix(hash(i + vec2(0.0, 1.0)), hash(i + vec2(1.0, 1.0)), u.x), u.y);
}

const mat2 TURN = mat2(1.6, 1.2, -1.2, 1.6);

float fbm(vec2 p) {
    float sum = 0.0;
    float weight = 0.5;
    for (int i = 0; i < 5; i++) {
        sum += weight * noise(p);
        p = TURN * p;
        weight *= 0.5;
    }
    return sum;
}

vec3 stars(vec2 px, float cell, float chance, float core, float spike, float seed) {
    vec2 id = floor(px / cell);
    float h = hash(id + seed);
    if (h > chance) {
        return vec3(0.0);
    }
    vec2 at = (id + 0.25 + 0.5 * vec2(hash(id + seed + 11.0), hash(id + seed + 23.0))) * cell;
    vec2 d = px - at;
    float k = hash(id + seed + 37.0);
    float twinkle = 0.6 + 0.4 * sin(Time * (0.8 + 2.2 * k) + k * 40.0);
    float size = core * (0.6 + 0.8 * k);
    float light = exp(-dot(d, d) / (size * size));
    if (spike > 0.0) {
        vec2 a = abs(d);
        float reach = spike * (0.6 + 0.6 * k) * (0.75 + 0.25 * twinkle);
        float cross = max(1.0 - a.x / reach, 0.0) * exp(-a.y * a.y * 1.4)
                    + max(1.0 - a.y / reach, 0.0) * exp(-a.x * a.x * 1.4);
        light += 0.9 * cross * cross + 0.35 * exp(-dot(d, d) / (size * size * 9.0));
    }
    float bright = light * twinkle * (0.45 + 0.55 * h / chance);
    return bright * mix(vec3(0.9, 0.86, 1.0), vec3(0.78, 0.64, 1.0), k);
}

void main() {
    vec2 p = ((uv - 0.5) * vec2(Aspect, 1.0) + vec2(Pan.x, -Pan.y) / Height) * (2.4 / min(Aspect, 1.0));
    float t = Time * 0.025;
    vec2 q = vec2(fbm(p + vec2(0.0, t)), fbm(p + vec2(5.2, 1.3) - vec2(t, 0.0)));
    vec2 r = vec2(fbm(p + 2.0 * q + vec2(1.7, 9.2) + 0.6 * t),
                  fbm(p + 2.0 * q + vec2(8.3, 2.8) - 0.4 * t));
    float d = fbm(p + 2.0 * r) + 0.22 * (fbm(p * 4.0 + 3.0 * r) - 0.5);

    vec2 s = (uv - 0.5) * 2.0;
    float edge = length(s);
    float frame = smoothstep(0.45, 1.25, edge + (d - 0.5) * 1.4);
    float body = smoothstep(0.36, 0.8, d) * frame;

    float ridge = 1.0 - abs(2.0 * fbm(p * 1.3 + 2.6 * r + vec2(0.5 * t, 0.0)) - 1.0);
    float patch = smoothstep(0.4, 0.6, fbm(p * 0.8 + vec2(9.1, 3.7)));
    float reach = patch * smoothstep(0.3, 0.7, frame) * smoothstep(0.45, 0.62, d);
    float thread = pow(ridge, 20.0) * reach;
    float flush = pow(ridge, 5.0) * reach;

    vec3 color = mix(vec3(0.115, 0.05, 0.225), vec3(0.05, 0.03, 0.115), smoothstep(0.35, 1.45, edge));
    color = mix(color, vec3(0.14, 0.07, 0.3), frame * d * 0.5);
    vec3 cloud = mix(vec3(0.17, 0.07, 0.34), vec3(0.24, 0.17, 0.54), smoothstep(0.35, 0.85, r.x));
    color = mix(color, cloud, body * 0.75);
    color += vec3(0.16, 0.1, 0.32) * body * body;
    color *= 1.0 - 0.45 * smoothstep(0.5, 0.8, q.y) * frame;
    float pulse = 0.85 + 0.15 * sin(Time * 0.7 + d * 12.0);
    color += vec3(0.42, 0.08, 0.3) * flush * 0.35 * pulse;
    color += vec3(0.85, 0.3, 0.5) * thread * 0.6 * pulse;

    vec2 px = gl_FragCoord.xy + Pan;
    color += stars(px, 19.0, 0.42, 0.75, 0.0, 3.0) * 0.55;
    color += stars(px, 67.0, 0.45, 1.1, 0.0, 41.0) * 0.8;
    color += stars(px, 170.0, 0.4, 1.6, 9.0, 97.0);
    gl_FragColor = vec4(color, 1.0);
}"#;

/// How long the shader's clock runs before it starts again, seconds: short enough to keep the
/// float precise on phones, long enough that nobody sees the jump.
const CLOCK_WRAP: f64 = 3600.0;

/// The shader's clock at `seconds`.
pub(super) fn clock(seconds: f64) -> f32 {
    if seconds.is_finite() {
        seconds.rem_euclid(CLOCK_WRAP) as f32
    } else {
        0.0
    }
}

/// Width over height, one for a degenerate screen.
pub(super) fn aspect(width: f32, height: f32) -> f32 {
    let ratio = width / height;
    if ratio.is_finite() && ratio > 0.0 {
        ratio
    } else {
        1.0
    }
}

/// How far the sky slides, in pixels (x right, y up), for a camera looking along `forward`
/// with a vertical field of view of `fovy` radians on a screen `height` pixels tall: `yaw` is the
/// heading already unwrapped by [`unwrap_turn`], so a full turn never jumps.
pub(super) fn pan_for(yaw: f32, forward: Vec3, fovy: f32, height: f32) -> Vec2 {
    let per_radian = height / fovy.max(1e-3);
    let pitch = forward.normalize_or_zero().y.clamp(-1.0, 1.0).asin();
    vec2(yaw, pitch) * per_radian
}

/// The heading turned towards the camera's right (radians, round +y) of a camera looking along
/// `forward` from +z: the camera's right is −x there.
pub(super) fn heading(forward: Vec3) -> f32 {
    (-forward.x).atan2(forward.z)
}

/// Adds the step from `last` to `now` (headings in −π..π) to `total`, taking the short way round,
/// so the total keeps growing past a full turn instead of jumping back.
pub(super) fn unwrap_turn(total: f32, last: f32, now: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let step = (now - last + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI;
    total + step
}

/// A quad covering `width` × `height` pixels with the texture coordinates running 0..1.
pub(super) fn quad(width: f32, height: f32) -> Mesh {
    let corner = |x: f32, y: f32| Vertex {
        position: vec3(x * width, y * height, 0.0),
        uv: vec2(x, y),
        color: WHITE.into(),
        normal: Vec4::ZERO,
    };
    Mesh {
        vertices: vec![
            corner(0.0, 0.0),
            corner(1.0, 0.0),
            corner(1.0, 1.0),
            corner(0.0, 1.0),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    }
}

/// An opaque pass that reads the clock and the screen's aspect.
pub(super) fn params() -> MaterialParams {
    MaterialParams {
        pipeline_params: PipelineParams::default(),
        uniforms: vec![
            UniformDesc::new("Time", UniformType::Float1),
            UniformDesc::new("Aspect", UniformType::Float1),
            UniformDesc::new("Height", UniformType::Float1),
            UniformDesc::new("Pan", UniformType::Float2),
        ],
        textures: Vec::new(),
    }
}

/// The nebula's shader.
pub(crate) struct Nebula {
    material: Material,
}

impl Nebula {
    pub(crate) fn load() -> Result<Self, String> {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            params(),
        )
        .map_err(|error| format!("cannot compile the nebula shader: {error}"))?;
        Ok(Self { material })
    }

    /// Paints the nebula over `width` × `height` pixels of the current 2D camera at `seconds`,
    /// slid by `pan` pixels (x right, y up) so it can follow a turning camera.
    pub(crate) fn draw(&self, width: f32, height: f32, seconds: f64, pan: Vec2) {
        self.material.set_uniform("Time", clock(seconds));
        self.material.set_uniform("Aspect", aspect(width, height));
        self.material.set_uniform("Height", height.max(1.0));
        self.material.set_uniform("Pan", pan);
        gl_use_material(&self.material);
        draw_mesh(&quad(width, height));
        gl_use_default_material();
    }
}

#[cfg(test)]
#[path = "nebula.test.rs"]
mod tests;
