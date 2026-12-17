//! The 3D material of the space scene: wrapped lambert from the system's sun, hemispheric
//! ambient and a gentle rim, over the colours baked in the meshes.
//!
//! GLSL ES 100 (WebGL1): no reserved words, `mediump` floats. Depth test and write are on, back
//! faces are culled. The model matrix is Macroquad's own `Model` uniform, pushed per instance.

use macroquad::miniquad::{Comparison, CullFace, PipelineParams, UniformDesc, UniformType};
use macroquad::prelude::*;

use super::mesh_asset::SpaceMesh;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec3 paint;
varying mediump vec3 world_normal;
varying mediump vec3 world_position;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    vec4 world = Model * vec4(position, 1.0);
    world_position = world.xyz;
    world_normal = (Model * vec4(normal.xyz, 0.0)).xyz;
    paint = color0.rgb / 255.0;
    gl_Position = Projection * world;
}"#;

const FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec3 paint;
varying mediump vec3 world_normal;
varying mediump vec3 world_position;

uniform vec3 SunDir;
uniform vec3 SunColor;
uniform vec3 AmbientTop;
uniform vec3 AmbientBottom;
uniform vec4 Rim;
uniform vec4 RimEdge;
uniform vec3 Eye;
uniform vec3 Tint;
uniform float Emissive;

void main() {
    vec3 n = normalize(world_normal);
    float facing = dot(n, SunDir);
    float wrapped = clamp((facing + 0.45) / 1.45, 0.0, 1.0);
    float soft = wrapped * wrapped * (3.0 - 2.0 * wrapped);
    vec3 hemisphere = mix(AmbientBottom, AmbientTop, n.y * 0.5 + 0.5);
    vec3 base = paint * Tint;
    vec3 view = normalize(Eye - world_position);
    float graze = clamp(1.0 - dot(n, view), 0.0, 1.0);
    float edge = pow(graze, RimEdge.w);
    vec3 rim = mix(Rim.rgb, RimEdge.rgb, graze * graze);
    vec3 lit = base * (SunColor * soft + hemisphere) + rim * (edge * Rim.w * (0.35 + 0.65 * soft));
    vec3 glow = base * 1.12;
    gl_FragColor = vec4(mix(lit, glow, Emissive), 1.0);
}"#;

/// What lights every surface of a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Lighting {
    pub(crate) sun_color: Vec3,
    pub(crate) ambient_top: Vec3,
    pub(crate) ambient_bottom: Vec3,
    /// Rim colour in `xyz`, strength in `w`.
    pub(crate) rim: Vec4,
    /// The rim's colour right at the outline in `xyz` (it blends from `rim` inwards) and in `w`
    /// how tightly it hugs the outline: higher is thinner.
    pub(crate) rim_edge: Vec4,
}

impl Lighting {
    /// The light of a star of `color`: its warmth tints the sun, the ambient stays cool above and
    /// warm-dark below.
    pub(crate) fn for_star(color: [u8; 3]) -> Self {
        let star = vec3(
            f32::from(color[0]),
            f32::from(color[1]),
            f32::from(color[2]),
        ) / 255.0;
        Self {
            sun_color: Vec3::splat(0.62).lerp(star, 0.45) * 0.95,
            ambient_top: vec3(0.36, 0.40, 0.58),
            ambient_bottom: vec3(0.25, 0.20, 0.32),
            rim: vec4(0.55, 0.65, 1.0, 0.35),
            rim_edge: vec4(0.55, 0.65, 1.0, 3.0),
        }
    }
}

/// What differs from one object to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Surface {
    /// Unit vector towards the star.
    pub(crate) sun_dir: Vec3,
    pub(crate) tint: Vec3,
    /// 0 lit by the sun, 1 shines by itself.
    pub(crate) emissive: f32,
}

/// The unit direction from `at` towards the star at the origin of the system, both relative to the
/// same point `origin` (the draw origin): the star sits at `-origin`.
pub(crate) fn sun_direction(at: Vec3, origin: Vec3) -> Vec3 {
    (-origin - at).try_normalize().unwrap_or(Vec3::Y)
}

/// The loaded shader.
pub(crate) struct SpaceMaterial {
    material: Material,
}

impl SpaceMaterial {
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
                    depth_write: true,
                    cull_face: CullFace::Back,
                    ..Default::default()
                },
                uniforms: vec![
                    UniformDesc::new("SunDir", UniformType::Float3),
                    UniformDesc::new("SunColor", UniformType::Float3),
                    UniformDesc::new("AmbientTop", UniformType::Float3),
                    UniformDesc::new("AmbientBottom", UniformType::Float3),
                    UniformDesc::new("Rim", UniformType::Float4),
                    UniformDesc::new("RimEdge", UniformType::Float4),
                    UniformDesc::new("Eye", UniformType::Float3),
                    UniformDesc::new("Tint", UniformType::Float3),
                    UniformDesc::new("Emissive", UniformType::Float1),
                ],
                textures: Vec::new(),
            },
        )
        .map_err(|error| format!("cannot compile the space shader: {error}"))?;
        Ok(Self { material })
    }

    /// Draws everything that follows with this material, lit by `lighting` for an eye at `eye`.
    pub(crate) fn bind(&self, lighting: &Lighting, eye: Vec3) {
        gl_use_material(&self.material);
        self.material.set_uniform("SunColor", lighting.sun_color);
        self.material
            .set_uniform("AmbientTop", lighting.ambient_top);
        self.material
            .set_uniform("AmbientBottom", lighting.ambient_bottom);
        self.material.set_uniform("Rim", lighting.rim);
        self.material.set_uniform("RimEdge", lighting.rim_edge);
        self.material.set_uniform("Eye", eye);
    }

    /// Hands drawing back to Macroquad's own pipeline.
    pub(crate) fn release(&self) {
        gl_use_default_material();
    }

    /// Draws `mesh` placed by `model` with `surface`.
    pub(crate) fn draw(&self, mesh: &SpaceMesh, model: Mat4, surface: &Surface) {
        self.material.set_uniform("SunDir", surface.sun_dir);
        self.material.set_uniform("Tint", surface.tint);
        self.material.set_uniform("Emissive", surface.emissive);
        let gl = unsafe { get_internal_gl() };
        gl.quad_gl.push_model_matrix(model);
        for chunk in &mesh.chunks {
            draw_mesh(chunk);
        }
        gl.quad_gl.pop_model_matrix();
    }
}

#[cfg(test)]
#[path = "material.test.rs"]
mod tests;
