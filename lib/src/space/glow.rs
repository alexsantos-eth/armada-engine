//! Soft additive glows: the star's halo, the nebula, the stars of the sky and the thruster
//! sparks. Each is a camera-facing quad whose brightness falls off radially; depth is tested but
//! not written, so a planet hides a glow behind it.

use macroquad::miniquad::{
    BlendFactor, BlendState, BlendValue, Comparison, CullFace, Equation, PipelineParams,
    UniformDesc, UniformType,
};
use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec4 paint;
varying mediump vec2 spot;
varying mediump vec3 twinkle;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    paint = color0 / 255.0;
    spot = texcoord;
    twinkle = normal.xyz;
    gl_Position = Projection * Model * vec4(position, 1.0);
}"#;

const FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec4 paint;
varying mediump vec2 spot;
varying mediump vec3 twinkle;

uniform vec4 _Time;
uniform float Falloff;

void main() {
    float away = length(spot - vec2(0.5)) * 2.0;
    float soft = clamp(1.0 - away, 0.0, 1.0);
    float level = pow(soft, Falloff);
    float pulse = 1.0 - twinkle.z * (0.5 + 0.5 * sin(_Time.x * twinkle.y + twinkle.x));
    gl_FragColor = vec4(paint.rgb * (level * paint.a * pulse), 1.0);
}"#;

const SMOKE_FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec4 paint;
varying mediump vec2 spot;
varying mediump vec3 twinkle;

void main() {
    float away = length(spot - vec2(0.5)) * 2.0;
    float puff = smoothstep(1.0, 0.45, away);
    gl_FragColor = vec4(paint.rgb, paint.a * puff);
}"#;

/// How a glow's brightness falls from its centre to its rim: higher is tighter.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Falloff {
    /// Pin-point stars and sparks.
    Sharp,
    /// Halos and nebulae.
    Soft,
}

impl Falloff {
    fn exponent(self) -> f32 {
        match self {
            Self::Sharp => 2.2,
            Self::Soft => 1.6,
        }
    }
}

/// How a glow flickers: a phase, a speed in rad/s and how deep (0 steady, 1 fully off at the dip).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Twinkle {
    pub(crate) phase: f32,
    pub(crate) speed: f32,
    pub(crate) depth: f32,
}

/// One glow quad around `center`, facing along `right` and `up` (unit vectors) with half-size
/// `half`, tinted `color` (alpha is its strength).
pub(crate) fn billboard(
    center: Vec3,
    right: Vec3,
    up: Vec3,
    half: f32,
    color: [u8; 4],
    twinkle: Twinkle,
) -> [Vertex; 4] {
    let corner = |sx: f32, sy: f32, u: f32, v: f32| Vertex {
        position: center + right * (half * sx) + up * (half * sy),
        uv: vec2(u, v),
        color,
        normal: vec4(twinkle.phase, twinkle.speed, twinkle.depth, 0.0),
    };
    [
        corner(-1.0, -1.0, 0.0, 0.0),
        corner(1.0, -1.0, 1.0, 0.0),
        corner(1.0, 1.0, 1.0, 1.0),
        corner(-1.0, 1.0, 0.0, 1.0),
    ]
}

/// The mesh of a run of quads built by [`billboard`], at most `QUADS_PER_MESH` each.
pub(crate) const QUADS_PER_MESH: usize = 500;

/// Gathers quads into meshes that each fit a draw call.
pub(crate) fn mesh_of(quads: &[[Vertex; 4]]) -> Vec<Mesh> {
    quads
        .chunks(QUADS_PER_MESH)
        .map(|run| {
            let mut vertices = Vec::with_capacity(run.len() * 4);
            let mut indices = Vec::with_capacity(run.len() * 6);
            for (k, quad) in run.iter().enumerate() {
                let base = (k * 4) as u16;
                vertices.extend_from_slice(quad);
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
            Mesh {
                vertices,
                indices,
                texture: None,
            }
        })
        .collect()
}

/// The additive glow shader.
pub(crate) struct GlowMaterial {
    material: Material,
}

impl GlowMaterial {
    /// Compiles the shader.
    pub(crate) fn load() -> Result<Self, String> {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: false,
                    cull_face: CullFace::Nothing,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::One,
                        BlendFactor::One,
                    )),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Zero,
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                uniforms: vec![UniformDesc::new("Falloff", UniformType::Float1)],
                textures: Vec::new(),
            },
        )
        .map_err(|error| format!("cannot compile the glow shader: {error}"))?;
        Ok(Self { material })
    }

    /// Draws the meshes that follow as glows.
    pub(crate) fn bind(&self) {
        gl_use_material(&self.material);
    }

    /// Hands drawing back to Macroquad's own pipeline.
    pub(crate) fn release(&self) {
        gl_use_default_material();
    }

    /// Draws `meshes` placed by `model` with `falloff`.
    pub(crate) fn draw(&self, meshes: &[Mesh], model: Mat4, falloff: Falloff) {
        self.material.set_uniform("Falloff", falloff.exponent());
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.push_model_matrix(model);
        for mesh in meshes {
            draw_mesh(mesh);
        }
        gl.quad_gl.pop_model_matrix();
    }
}

/// The smoke shader: the same quads as the glows, but painted over the scene with ordinary alpha
/// blending, so a puff darkens what is behind it instead of lighting it.
pub(crate) struct SmokeMaterial {
    material: Material,
}

impl SmokeMaterial {
    /// Compiles the shader.
    pub(crate) fn load() -> Result<Self, String> {
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: SMOKE_FRAGMENT,
            },
            MaterialParams {
                pipeline_params: PipelineParams {
                    depth_test: Comparison::LessOrEqual,
                    depth_write: false,
                    cull_face: CullFace::Nothing,
                    color_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Value(BlendValue::SourceAlpha),
                        BlendFactor::OneMinusValue(BlendValue::SourceAlpha),
                    )),
                    alpha_blend: Some(BlendState::new(
                        Equation::Add,
                        BlendFactor::Zero,
                        BlendFactor::One,
                    )),
                    ..Default::default()
                },
                uniforms: Vec::new(),
                textures: Vec::new(),
            },
        )
        .map_err(|error| format!("cannot compile the smoke shader: {error}"))?;
        Ok(Self { material })
    }

    /// Draws `meshes` as smoke.
    pub(crate) fn draw(&self, meshes: &[Mesh]) {
        gl_use_material(&self.material);
        for mesh in meshes {
            draw_mesh(mesh);
        }
        gl_use_default_material();
    }
}

#[cfg(test)]
#[path = "glow.test.rs"]
mod tests;
