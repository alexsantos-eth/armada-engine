//! The material light at night is drawn with: it compares each pixel's depth with the depth map the
//! depth of field already made, so a window's light hides behind whatever stands in front of it, and
//! lies under it, pixel by pixel.

use macroquad::prelude::*;
use miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType,
};

use crate::rendering::depth_of_field::{DepthFrame, DepthStamp};

const DEPTH_MAP: &str = "DepthMap";

/// A surface's own depth is read from its pixel, so its bounds open as wide as the map's range.
const OPEN_LEAST: f32 = -1.0;
const OPEN_MOST: f32 = 3.0;

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;
attribute vec4 normal;

varying lowp vec4 color;
#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif
varying vec2 pixel;
varying vec3 span;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
    pixel = position.xy;
    span = normal.xyz;
}"#;

const FRAGMENT: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

varying lowp vec4 color;
#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif
varying vec2 pixel;
varying vec3 span;

uniform sampler2D Texture;
uniform sampler2D DepthMap;
uniform vec3 Screen;

void main() {
    vec4 stored = texture2D(DepthMap, vec2(pixel.x / Screen.x, 1.0 - pixel.y / Screen.y));
    if (stored.b > 0.5) {
        float code = floor(stored.r * 255.0 + 0.5) * 256.0 + floor(stored.g * 255.0 + 0.5);
        float scene = code / 65535.0 * 3.0 + -1.0;
        float own = clamp((pixel.y + span.z) / Screen.y, span.x, span.y);
        if (scene > own + Screen.z) {
            discard;
        }
    }
    gl_FragColor = color * texture2D(Texture, uv);
}"#;

fn pipeline() -> PipelineParams {
    PipelineParams {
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
    }
}

/// What a glow vertex carries in `normal.xyz` for the shader: the least and most depth the light
/// may take and the lift added to its pixel's height. Light on a wall stands at one depth; light on
/// the ground (`flat`) takes the depth of each pixel it covers.
pub fn span_of(stamp: DepthStamp, flat: bool) -> Vec3 {
    if flat {
        vec3(OPEN_LEAST, OPEN_MOST, stamp.lift)
    } else {
        vec3(stamp.least, stamp.most, stamp.lift)
    }
}

/// The material, loaded once; aimed at the frame's depth map before each use.
pub struct GlowMaterial {
    material: Material,
}

impl GlowMaterial {
    /// Loads the material; fails like the scene's does when the context has no OpenGL.
    pub fn load() -> Result<Self, String> {
        let backend = unsafe { get_internal_gl().quad_context.info().backend };
        if backend != miniquad::Backend::OpenGl {
            return Err(format!(
                "la luz necesita el backend de OpenGL y este contexto es {backend:?}"
            ));
        }
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            MaterialParams {
                pipeline_params: pipeline(),
                textures: vec![DEPTH_MAP.to_owned()],
                uniforms: vec![UniformDesc::new("Screen", UniformType::Float3)],
            },
        )
        .map_err(|error| format!("no se pudo compilar el shader de la luz: {error}"))?;
        Ok(Self { material })
    }

    /// Points the material at the `depth_map` of the frame `frame` was made for.
    pub fn aim(&self, depth_map: &Texture2D, frame: &DepthFrame) {
        self.material.set_texture(DEPTH_MAP, depth_map.weak_clone());
        self.material.set_uniform(
            "Screen",
            vec3(screen_width(), frame.height(), frame.tolerance()),
        );
    }

    /// Draws the following meshes with the material.
    pub fn bind(&self) {
        gl_use_material(&self.material);
    }

    /// Hands drawing back to Macroquad's own pipeline.
    pub fn release(&self) {
        gl_use_default_material();
    }
}

#[cfg(test)]
#[path = "glow_material.test.rs"]
mod tests;
