//! The grade applied when the offscreen scene is presented, per baked light phase.

use iso::lighting::BakePhase;
use macroquad::prelude::*;
use miniquad::{BlendFactor, BlendState, Equation, PipelineParams};

use crate::game::config::PHASE_TRANSITION_SECONDS;
use crate::lighting::fire_light::{FireLight, MAX_FIRE_LIGHTS};
use crate::rendering::depth_of_field::{
    DEPTH_MAP, FOCAL_HALF_HEIGHT, GRADE_DEPTH_GLSL, TRANSITION_HEIGHT, max_blur_radius,
};
use crate::rendering::lens::{BOKEH_TURN_GLSL, glow_lens_glsl, lens_glsl};

/// How much of each phase's saturation reaches the screen: the scene's clay colours are already
/// vivid, so every phase is pulled a little towards grey.
const PRESENT_SATURATION: f32 = 0.93;

/// The texture holding the light of the windows and doors, which the grade blurs and lays over.
const GLOW_MAP: &str = "GlowMap";

const VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;

#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    uv = texcoord;
}"#;

const FRAGMENT_HEAD: &str = r#"#version 100
#ifdef GL_FRAGMENT_PRECISION_HIGH
precision highp float;
#else
precision mediump float;
#endif

#ifdef GL_FRAGMENT_PRECISION_HIGH
varying highp vec2 uv;
#else
varying mediump vec2 uv;
#endif

uniform sampler2D Texture;
uniform vec4 Tint;
uniform vec4 Lift;
uniform float Saturation;
uniform float Moon;
uniform vec2 TexelSize;
uniform float MenuBlur;
uniform vec2 Resolution;
uniform vec2 LightAxes;
uniform float LightCount;
uniform float LampResponse;
uniform vec4 FireLights[8];
uniform sampler2D GlowMap;
uniform float GlowOn;
uniform vec4 Haze;
uniform float HazeFocus;
"#;

const FRAGMENT_BODY: &str = r#"
const vec3 BLOOM_COLOUR = vec3(1.0, 0.78, 0.18);
const float BLOOM_FALLOFF = 9.0;
const float BLOOM_GAIN = 0.2;
const vec3 MOON_SHADE = vec3(0.42, 0.7, 1.4);
const vec3 MOON_LIT = vec3(0.85, 0.9, 1.3);
const float MOON_TONE = 0.4;
void main() {
    float radius = max(blurRadius(uv), MenuBlur);
    float focus = max(1.0 - radius / MaxBlurRadius, 0.0);
    vec3 colour = bokeh(uv, radius);
    colour = lensTone(colour, focus);
    float luma = dot(colour, vec3(0.299, 0.587, 0.114));
    colour = mix(vec3(luma), colour, Saturation);
    // Moonlight: the shade goes deep indigo and what the moon touches pale lavender; the fires,
    // added below, stay warm against it.
    float tone = dot(colour, vec3(0.299, 0.587, 0.114));
    vec3 moonlit = tone * mix(MOON_SHADE, MOON_LIT, smoothstep(0.08, 0.45, tone));
    colour = mix(colour, moonlit, Moon * MOON_TONE);
    vec3 graded = colour * Tint.rgb * vignette(uv) + Lift.rgb;
    // Aerial haze: the land behind the player fades into the phase's air, the fires stay clear.
    graded = mix(graded, Haze.rgb, hazeShare(uv) * Haze.a);
    // The fires are added after the tint, to the untinted scene, so a flame stays warm at night.
    vec2 pixel = vec2(uv.x, 1.0 - uv.y) * Resolution;
    float wash = 0.0;
    float halo = 0.0;
    float bloom = 0.0;
    for (int i = 0; i < 8; i++) {
        if (float(i) >= LightCount) {
            break;
        }
        vec4 lamp = FireLights[i];
        vec2 away = (pixel - lamp.xy) / LightAxes;
        float far = dot(away, away);
        // Past its reach a fire adds nothing (its halo is under 1e-6 there): skip it.
        if (far < lamp.w * lamp.w) {
            float reach = sqrt(far) / lamp.w;
            float fall = 1.0 - smoothstep(0.0, 1.0, reach);
            wash = max(wash, fall * fall * lamp.z);
            halo = max(halo, exp(-reach * reach * 14.0) * lamp.z);
            // The bloom keeps the lamp's flicker but not the phase's response, so it reads by day too. Lamps
            // merge by taking the strongest, so two overlapping glows read as one and never add up.
            bloom = max(bloom, exp(-reach * reach * BLOOM_FALLOFF) * lamp.z / LampResponse);
        }
    }
    vec3 warm = vec3(1.0, 0.42, 0.12);
    // Pure addition: the colours away from a flame keep their lighting and contrast.
    colour = graded + colour * warm * wash * 1.5 + warm * halo * 0.11 + BLOOM_COLOUR * bloom * BLOOM_GAIN;
    colour = clamp(colour, 0.0, 1.0);
    // The light of the windows and doors, drawn apart as premultiplied light, goes over the
    // finished scene with the same blur, so a pane out of focus is soft like the wall around it.
    if (GlowOn > 0.5) {
        vec4 glow = glowBokeh(uv, radius);
        colour = glow.rgb + colour * (1.0 - glow.a);
    }
    gl_FragColor = vec4(clamp(colour, 0.0, 1.0), 1.0);
}"#;

/// How far behind the player's feet, as a share of the screen's height, the haze starts.
pub const HAZE_START: f32 = 0.1;

/// How much further back the haze takes to reach its phase's full strength.
pub const HAZE_RAMP: f32 = 0.5;

/// The share of its phase's haze a pixel takes, by how far behind the focus it sits in the depth
/// map; it reads the depth map, so it follows the depth-of-field reader.
fn haze_glsl() -> String {
    format!(
        r#"
float hazeShare(vec2 point) {{
    float gap = HazeFocus - sceneDepth(point, texture2D(DepthMap, point));
    return smoothstep({HAZE_START:?}, {:?}, gap);
}}
"#,
        HAZE_START + HAZE_RAMP
    )
}

/// The grade's fragment shader: its head, the depth-of-field reader, the haze, the lens and its body.
fn fragment() -> String {
    format!(
        "{FRAGMENT_HEAD}{GRADE_DEPTH_GLSL}{}{BOKEH_TURN_GLSL}{}{}{FRAGMENT_BODY}",
        haze_glsl(),
        lens_glsl(),
        glow_lens_glsl()
    )
}

fn grade_pipeline() -> PipelineParams {
    PipelineParams {
        color_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::One,
            BlendFactor::Zero,
        )),
        alpha_blend: Some(BlendState::new(
            Equation::Add,
            BlendFactor::One,
            BlendFactor::Zero,
        )),
        ..Default::default()
    }
}

/// How one phase's presentation reads: the multiplier on the scene, the saturation shift around the
/// luma, and the floor added to the blacks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PhaseGrade {
    /// Multiplied into every scene texel. Day is the identity.
    pub tint: Color,
    /// Saturation around the Rec. 601 luma; `1.0` keeps the source, `0.0` is greyscale.
    pub saturation: f32,
    /// Additive floor added to every channel, keeping the night from reading as a void.
    pub lift: Color,
    /// Unit vector towards the sun in the sprites' normal-map axes (x right-down on screen, −y
    /// left-down, z up): the sun the shadows are cast from.
    pub sun: Vec3,
    /// How much of its bumps' shading the top of a block of terrain keeps; `1.0` all of it.
    pub relief: f32,
    /// The air the far land fades into, after the tint; its alpha is the farthest land's share.
    pub haze: Color,
    /// The colour cast shadows sink towards instead of black (rgb), and how much of its hue a face
    /// turned from the sun takes (alpha).
    pub shade: Color,
}

fn ease(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

fn lerp_channel(from: f32, to: f32, t: f32) -> f32 {
    from * (1.0 - t) + to * t
}

fn lerp_colour(from: Color, to: Color, t: f32) -> Color {
    Color::new(
        lerp_channel(from.r, to.r, t),
        lerp_channel(from.g, to.g, t),
        lerp_channel(from.b, to.b, t),
        lerp_channel(from.a, to.a, t),
    )
}

/// The blend between two phases' grades at `t` of the crossfade, per channel.
pub fn lerp_grade(from: PhaseGrade, to: PhaseGrade, t: f32) -> PhaseGrade {
    let t = t.clamp(0.0, 1.0);
    PhaseGrade {
        tint: lerp_colour(from.tint, to.tint, t),
        saturation: lerp_channel(from.saturation, to.saturation, t),
        lift: lerp_colour(from.lift, to.lift, t),
        sun: from.sun * (1.0 - t) + to.sun * t,
        relief: lerp_channel(from.relief, to.relief, t),
        haze: lerp_colour(from.haze, to.haze, t),
        shade: lerp_colour(from.shade, to.shade, t),
    }
}

/// The crossfade between the presented grade and the one the world wants now.
pub struct GradeTransition {
    current: PhaseGrade,
    from: PhaseGrade,
    to: PhaseGrade,
    elapsed: f32,
}

impl GradeTransition {
    /// A settled transition displaying `grade`.
    pub fn new(grade: PhaseGrade) -> Self {
        Self {
            current: grade,
            from: grade,
            to: grade,
            elapsed: PHASE_TRANSITION_SECONDS,
        }
    }

    /// Points the transition at `grade`; re-selecting the grade it already wants changes nothing.
    pub fn set_target(&mut self, grade: PhaseGrade) {
        if grade == self.to {
            return;
        }
        self.from = self.current;
        self.to = grade;
        self.elapsed = 0.0;
    }

    /// Advances the crossfade by `dt` seconds and returns the grade to present.
    pub fn advance(&mut self, dt: f32) -> PhaseGrade {
        if self.elapsed >= PHASE_TRANSITION_SECONDS {
            return self.current;
        }
        self.elapsed = (self.elapsed + dt.max(0.0)).min(PHASE_TRANSITION_SECONDS);
        if self.elapsed >= PHASE_TRANSITION_SECONDS {
            self.current = self.to;
            return self.current;
        }
        let t = ease(self.elapsed / PHASE_TRANSITION_SECONDS);
        self.current = lerp_grade(self.from, self.to, t);
        self.current
    }
}

/// Sunrise: the warm, low sun of a scene baked for `BakePhase::Dawn`.
pub const DAWN_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.86, 0.7, 1.0),
    saturation: 1.0,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(0.3287, 0.7716, 0.5446),
    relief: 0.35,
    haze: Color::new(1.0, 0.84, 0.74, 0.34),
    shade: Color::new(0.16, 0.12, 0.3, 0.12),
};

/// Morning: the light still warm but already clean, between dawn and midday.
pub const MORNING_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.95, 0.86, 1.0),
    saturation: 1.02,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(0.6037, 0.4528, 0.6562),
    relief: 0.7,
    haze: Color::new(0.86, 0.9, 1.0, 0.28),
    shade: Color::new(0.1, 0.14, 0.32, 0.12),
};

/// Midday: the scene untouched.
pub const DAY_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 1.0, 1.0, 1.0),
    saturation: 1.0,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(0.6049, 0.1562, 0.7809),
    relief: 1.0,
    haze: Color::new(0.78, 0.88, 1.0, 0.26),
    shade: Color::new(0.08, 0.13, 0.3, 0.12),
};

/// Afternoon: golden light, between midday and sunset.
pub const AFTERNOON_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.91, 0.76, 1.0),
    saturation: 0.88,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(0.6302, -0.415, 0.6562),
    relief: 0.7,
    haze: Color::new(1.0, 0.9, 0.76, 0.3),
    shade: Color::new(0.14, 0.12, 0.32, 0.12),
};

/// Sunset: the amber hour, punchier than dawn.
pub const SUNSET_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(1.0, 0.7, 0.45, 1.0),
    saturation: 0.78,
    lift: Color::new(0.0, 0.0, 0.0, 1.0),
    sun: Vec3::new(-0.2935, -0.7856, 0.5446),
    relief: 0.35,
    haze: Color::new(1.0, 0.68, 0.48, 0.36),
    shade: Color::new(0.2, 0.1, 0.3, 0.14),
};

/// Dusk: the blue hour, cool violet light with the blacks starting to lift.
pub const DUSK_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(0.62, 0.56, 0.82, 1.0),
    saturation: 0.92,
    lift: Color::new(0.006, 0.009, 0.024, 1.0),
    sun: Vec3::new(0.4345, -0.5793, 0.6897),
    relief: 0.7,
    haze: Color::new(0.36, 0.34, 0.58, 0.3),
    shade: Color::new(0.08, 0.07, 0.22, 0.08),
};

/// Night: the moonlit scene, cool, desaturated and with lifted blacks.
pub const NIGHT_GRADE: PhaseGrade = PhaseGrade {
    tint: Color::new(0.32, 0.42, 0.74, 1.0),
    saturation: 0.75,
    lift: Color::new(0.012, 0.018, 0.05, 1.0),
    sun: Vec3::new(0.4116, -0.3087, 0.8575),
    relief: 1.0,
    haze: Color::new(0.07, 0.11, 0.24, 0.32),
    shade: Color::new(0.02, 0.03, 0.1, 0.0),
};

/// The grade a baked phase presents with.
pub fn grade_for(phase: BakePhase) -> PhaseGrade {
    match phase {
        BakePhase::Dawn => DAWN_GRADE,
        BakePhase::Morning => MORNING_GRADE,
        BakePhase::Day => DAY_GRADE,
        BakePhase::Afternoon => AFTERNOON_GRADE,
        BakePhase::Sunset => SUNSET_GRADE,
        BakePhase::Dusk => DUSK_GRADE,
        BakePhase::Night => NIGHT_GRADE,
    }
}

/// The presentation material: one fullscreen pass that grades the finished scene.
pub struct GradeMaterial {
    material: Material,
}

impl GradeMaterial {
    /// Loads the material; fails the same way the scene's one does when the context has no OpenGL.
    pub fn load() -> Result<Self, String> {
        let backend = unsafe { get_internal_gl().quad_context.info().backend };
        if backend != miniquad::Backend::OpenGl {
            return Err(format!(
                "el grado de la escena necesita el backend de OpenGL y este contexto es {backend:?}"
            ));
        }
        let fragment = fragment();
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: &fragment,
            },
            MaterialParams {
                pipeline_params: grade_pipeline(),
                uniforms: vec![
                    UniformDesc::new("Tint", UniformType::Float4),
                    UniformDesc::new("Lift", UniformType::Float4),
                    UniformDesc::new("Saturation", UniformType::Float1),
                    UniformDesc::new("Moon", UniformType::Float1),
                    UniformDesc::new("TexelSize", UniformType::Float2),
                    UniformDesc::new("FocusDepth", UniformType::Float1),
                    UniformDesc::new("FocalHalfHeight", UniformType::Float1),
                    UniformDesc::new("TransitionHeight", UniformType::Float1),
                    UniformDesc::new("MaxBlurRadius", UniformType::Float1),
                    UniformDesc::new("MenuBlur", UniformType::Float1),
                    UniformDesc::new("Resolution", UniformType::Float2),
                    UniformDesc::new("LightAxes", UniformType::Float2),
                    UniformDesc::new("LightCount", UniformType::Float1),
                    UniformDesc::new("LampResponse", UniformType::Float1),
                    UniformDesc::new("GlowOn", UniformType::Float1),
                    UniformDesc::new("Haze", UniformType::Float4),
                    UniformDesc::new("HazeFocus", UniformType::Float1),
                    UniformDesc::new("FireLights", UniformType::Float4).array(MAX_FIRE_LIGHTS),
                ],
                textures: vec![DEPTH_MAP.to_owned(), GLOW_MAP.to_owned()],
            },
        )
        .map_err(|error| format!("no se pudo compilar el shader de grado de la escena: {error}"))?;
        Ok(Self { material })
    }

    /// Applies the presentation uniforms, with the depth of field focused at `focus.0` and the haze
    /// measured from `focus.1` over `depth`
    /// and everything blurred at least `menu_blur` pixels (an open menu's backdrop), and draws what
    /// follows with this material.
    pub fn bind(
        &self,
        grade: &PhaseGrade,
        texel_size: Vec2,
        (depth, glow): (&Texture2D, &Texture2D),
        (focus, menu_blur, glow_on): ((f32, f32), f32, bool),
        (lights, tile): (&[FireLight], (f32, f32)),
    ) {
        let mut packed = [Vec4::ZERO; MAX_FIRE_LIGHTS];
        for (slot, light) in packed.iter_mut().zip(lights) {
            *slot = vec4(light.x, light.y, light.intensity, light.radius);
        }
        let count = lights.len().min(MAX_FIRE_LIGHTS) as f32;
        let root = std::f32::consts::FRAC_1_SQRT_2;
        self.material
            .set_uniform("Resolution", vec2(1.0 / texel_size.x, 1.0 / texel_size.y));
        self.material
            .set_uniform("LightAxes", vec2(tile.0 * root, tile.1 * root));
        self.material.set_uniform("LightCount", count);
        self.material.set_uniform(
            "LampResponse",
            crate::lighting::fire_light::light_response(grade).max(1e-3),
        );
        self.material.set_uniform_array("FireLights", &packed[..]);
        self.material
            .set_uniform("Tint", vec4(grade.tint.r, grade.tint.g, grade.tint.b, 1.0));
        self.material
            .set_uniform("Lift", vec4(grade.lift.r, grade.lift.g, grade.lift.b, 0.0));
        self.material
            .set_uniform("Saturation", grade.saturation * PRESENT_SATURATION);
        self.material
            .set_uniform("Moon", crate::lighting::fire_light::night_share(grade));
        self.material.set_uniform(
            "Haze",
            vec4(grade.haze.r, grade.haze.g, grade.haze.b, grade.haze.a),
        );
        self.material.set_uniform("TexelSize", texel_size);
        self.material.set_uniform("FocusDepth", focus.0);
        self.material.set_uniform("HazeFocus", focus.1);
        self.material.set_uniform("MenuBlur", menu_blur);
        self.material
            .set_uniform("FocalHalfHeight", FOCAL_HALF_HEIGHT);
        self.material
            .set_uniform("TransitionHeight", TRANSITION_HEIGHT);
        self.material.set_uniform(
            "MaxBlurRadius",
            max_blur_radius(1.0 / texel_size.y.max(1e-6)),
        );
        self.material.set_texture(DEPTH_MAP, depth.weak_clone());
        self.material.set_texture(GLOW_MAP, glow.weak_clone());
        self.material
            .set_uniform("GlowOn", if glow_on { 1.0f32 } else { 0.0 });
        gl_use_material(&self.material);
    }

    /// Hands drawing back to Macroquad's own pipeline, for the interface.
    pub fn release(&self) {
        gl_use_default_material();
    }
}

#[cfg(test)]
#[path = "grade.test.rs"]
mod tests;
