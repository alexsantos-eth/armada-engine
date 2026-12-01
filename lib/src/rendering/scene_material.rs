//! The one shader the whole scene is drawn with.

use macroquad::prelude::*;
use miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType,
};

use crate::lighting::fire_light::{FireLight, MAX_FIRE_LIGHTS};

/// `normal.z` of a vertex drawn from the bound texture, which is every sprite.
pub const SPRITE: f32 = 0.0;

/// `normal.z` of a vertex whose colour is coverage read from the shadow atlas.
pub const SHADOW: f32 = 1.0;

/// `normal.x` of a sprite vertex drawn from a texture other than the atlas (a sheet of poses):
/// there is no normal map to read for it, so the shader leaves it as drawn.
pub const UNLIT: f32 = 1.0;

/// `normal.x` of a sprite vertex drawn from a sheet that carries its own normal map on the right
/// half of the texture: the shader reads it half a texture over (`u + 0.5`).
pub const SHEET_NORMALS: f32 = 2.0;

/// `normal.x` of a vertex of a block of terrain drawn from the shared atlas: its normals are the
/// normal atlas's, and the shader softens the relief of its top faces by the `Relief` uniform.
pub const TERRAIN: f32 = 3.0;

/// `normal.x` of a vertex of a voxel drawn flat (a leaf, a drop of water, a fly): it has no map, so
/// the shader takes its normal from the face the vertex is on, said in `normal.y` (0 the top, 1 the
/// left face, 2 the right one) plus an eighth of the strength of its light in the fraction, and
/// lights it like a sprite.
pub const VOXEL: f32 = 4.0;

/// The `normal.y` of a vertex of a flat voxel's face `side` (0 top, 1 left, 2 right) lit with
/// `strength` (clamped to 0..=7): the face and an eighth of the strength.
pub fn voxel_face(side: usize, strength: f32) -> f32 {
    side as f32 + strength.clamp(0.0, 7.0) / 8.0
}

/// The name the shader gives the shadow atlas.
const SHADOW_MAP: &str = "ShadowMap";

/// The name the shader gives the normal atlas, laid out like the sprite atlas at half the size.
const NORMAL_MAP: &str = "Normals";

/// Where the normal atlas is loaded from, relative to the client's root: `scripts/build-atlas.sh`
/// writes it beside the sprite atlas.
pub const NORMAL_ATLAS_SOURCE: &str = "content/images/atlas-normals.png";

/// What a face in shade is lit with, as a share of its colour: the sky the sprites are rendered
/// under (`SKY` in `artifacts/vox/clay/vox_render.py`).
pub const AMBIENT: f32 = 0.375;

/// The lowest altitude, as `sun.z`, that the sun's strength is normalised at, so a face turned to a
/// low sun does not come out brighter than the day's top face by more than the sun is.
const SUN_FLOOR: f32 = 0.6;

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
varying vec4 data;
varying vec2 screen;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    color = color0 / 255.0;
    uv = texcoord;
    data = normal;
    screen = position.xy;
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
varying vec4 data;
varying vec2 screen;

uniform sampler2D Texture;
uniform sampler2D ShadowMap;
uniform sampler2D Normals;
// Towards the sun (xyz, in the normal map's axes) and how much of the sprite's colour it adds to a
// face that looks straight at it (w); the share the sky gives every face is AMBIENT.
uniform vec4 Sun;
uniform vec2 LightAxes;
// How much of its relief the top of a block of terrain keeps: 1 all of it, 0 none.
uniform float Relief;
uniform float LightCount;
uniform vec4 FireLights[8];

const float AMBIENT = 0.375;
// How high the fires hang over the ground, in tiles: a face turned away from one stays dark and a
// roof catches it only slantwise.
const float FIRE_HEIGHT = 0.4;
// How much a fire's light moves the shade of a face: lit sides up, backs down.
const float FIRE_SHAPING = 3.0;

// The colour of a face with normal `n` under the sun of the phase and the fires near it.
vec3 light_by(vec3 colour, vec3 n, bool terrain, float gain) {
    float light = AMBIENT + Sun.w * max(dot(n, Sun.xyz), 0.0);
    if (terrain) {
        // The bumps on a top face read as many small shadows under a low sun: pull them towards
        // the light of flat ground, leaving the sides of a block as they are.
        float flat_light = AMBIENT + Sun.w * max(Sun.z, 0.0);
        light = mix(light, flat_light, (1.0 - Relief) * smoothstep(0.2, 0.5, n.z));
    }
    float facing = 0.0;
    for (int i = 0; i < 8; i++) {
        if (float(i) >= LightCount) {
            break;
        }
        vec4 lamp = FireLights[i];
        vec2 away = (screen - lamp.xy) / LightAxes;
        float fall = max(1.0 - length(away) / lamp.w, 0.0);
        // The ground displacement from the fire in model axes, from the screen's two axes.
        vec3 to = normalize(vec3(-(away.x + away.y), -(away.x - away.y), FIRE_HEIGHT * 1.4142));
        facing += fall * fall * lamp.z * dot(n, to);
    }
    light *= clamp(1.0 + facing * FIRE_SHAPING, 0.4, 1.8);
    // How strongly it reads: more than 1 pushes the shade and the light further from plain colour.
    light = max(1.0 + (light - 1.0) * gain, 0.0);
    // The light adds in linear space, the sprite's colour is encoded: 1 / 2.2 brings it back.
    return colour * pow(clamp(light, 0.0, 1.8), 0.4545);
}

// The sprite shaded by its normal. Sprites are drawn without light and carry their surface normals
// in a second atlas; where that has no map (alpha 0) the sprite is left as drawn.
vec3 shade(vec3 colour, vec2 at, bool sheet, bool terrain) {
    vec4 map = sheet ? texture2D(Texture, at + vec2(0.5, 0.0)) : texture2D(Normals, at);
    if (map.a < 0.5) {
        return colour;
    }
    return light_by(colour, normalize(map.rgb * 2.0 - 1.0), terrain, 1.0);
}

float bayer2(vec2 cell) {
    cell = mod(floor(cell), 2.0);
    return fract(cell.x / 2.0 + cell.y * cell.y * 0.75);
}

float bayer4(vec2 cell) {
    return bayer2(0.5 * cell) * 0.25 + bayer2(cell);
}

void main() {
    if (data.z > 0.5) {
        float cover = texture2D(ShadowMap, data.xy).a;
        gl_FragColor = vec4(0.0, 0.0, 0.0, cover * color.a);
    } else {
        if (data.w > 0.0 && bayer4(gl_FragCoord.xy) < data.w) {
            discard;
        }
        vec4 sprite = color * texture2D(Texture, uv);
        // data.x says where the sprite's normals are: 0 in the normal atlas, UNLIT (1) nowhere (a
        // sheet without a map: the normal atlas does not describe its UVs), SHEET_NORMALS (2) in
        // the right half of its own texture, TERRAIN (3) in the normal atlas with softer relief, VOXEL (4)
        // nowhere: the face's own.
        vec3 lit;
        if (data.x > 3.5) {
            // A flat voxel: normal.y is its face (0 the top, 1 the left face, 2 the right one) and
            // an eighth of how strongly it is lit in the fraction.
            float face = floor(data.y + 0.01);
            vec3 n = face < 0.5 ? vec3(0.0, 0.0, 1.0) : face < 1.5 ? vec3(0.0, -1.0, 0.0) : vec3(1.0, 0.0, 0.0);
            lit = light_by(sprite.rgb, n, false, (data.y - face) * 8.0);
        } else if (data.x > 0.5 && data.x < 1.5) {
            lit = sprite.rgb;
        } else {
            lit = shade(sprite.rgb, uv, data.x > 1.5 && data.x < 2.5, data.x > 2.5);
        }
        gl_FragColor = vec4(lit, sprite.a);
    }
}"#;

fn scene_pipeline() -> PipelineParams {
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

/// The scene's material, bound for the whole sorted list and unbound after it.
pub struct SceneMaterial {
    material: Material,
    /// The normal atlas the material points at: the material only holds a weak copy, so this owner
    /// keeps the GPU texture alive (a freed texture reads as zeros, and the sprites go unshaded).
    _normal_map: Texture2D,
}

impl SceneMaterial {
    /// Loads the material and points it at `shadow_map` and the sprites' `normal_map`.
    pub fn load(shadow_map: &Texture2D, normal_map: Texture2D) -> Result<Self, String> {
        let backend = unsafe { get_internal_gl().quad_context.info().backend };
        if backend != miniquad::Backend::OpenGl {
            return Err(format!(
                "la escena necesita el backend de OpenGL y este contexto es {backend:?}; \
                 deja `Conf::platform::apple_gfx_api` en su valor por omisión"
            ));
        }
        let material = load_material(
            ShaderSource::Glsl {
                vertex: VERTEX,
                fragment: FRAGMENT,
            },
            MaterialParams {
                pipeline_params: scene_pipeline(),
                textures: vec![SHADOW_MAP.to_owned(), NORMAL_MAP.to_owned()],
                uniforms: vec![
                    UniformDesc::new("Sun", UniformType::Float4),
                    UniformDesc::new("LightAxes", UniformType::Float2),
                    UniformDesc::new("LightCount", UniformType::Float1),
                    UniformDesc::new("Relief", UniformType::Float1),
                    UniformDesc::new("FireLights", UniformType::Float4).array(MAX_FIRE_LIGHTS),
                ],
            },
        )
        .map_err(|error| format!("no se pudo compilar el shader de la escena: {error}"))?;
        material.set_texture(SHADOW_MAP, shadow_map.weak_clone());
        material.set_texture(NORMAL_MAP, normal_map.weak_clone());
        Ok(Self {
            material,
            _normal_map: normal_map,
        })
    }

    /// Sets the light the next draws are shaded with: the `sun` (towards it, unit length, in the
    /// normal map's axes), the fires' `lamps` and the `tile` size on screen.
    pub fn set_light(&self, sun: Vec3, relief: f32, lamps: &[FireLight], tile: (f32, f32)) {
        let mut packed = [Vec4::ZERO; MAX_FIRE_LIGHTS];
        for (slot, light) in packed.iter_mut().zip(lamps) {
            *slot = vec4(light.x, light.y, light.intensity, light.radius);
        }
        let root = std::f32::consts::FRAC_1_SQRT_2;
        self.material.set_uniform("Sun", sun_uniform(sun));
        self.material.set_uniform("Relief", relief);
        self.material
            .set_uniform("LightAxes", vec2(tile.0 * root, tile.1 * root));
        self.material
            .set_uniform("LightCount", lamps.len().min(MAX_FIRE_LIGHTS) as f32);
        self.material.set_uniform_array("FireLights", &packed[..]);
    }

    /// Draws everything that follows with this material.
    pub fn bind(&self) {
        gl_use_material(&self.material);
    }

    /// Hands drawing back to Macroquad's own pipeline, for the HUD.
    pub fn release(&self) {
        gl_use_default_material();
    }
}

/// The `Sun` uniform for the direction towards the sun: it normalised, and its strength, which is
/// what makes the top face of a sprite come out at its own colour whatever the sun's altitude.
pub fn sun_uniform(toward: Vec3) -> Vec4 {
    let direction = toward.try_normalize().unwrap_or(Vec3::Z);
    let gain = (1.0 - AMBIENT) / direction.z.max(SUN_FLOOR);
    direction.extend(gain)
}

/// One vertex of the scene: a point, where to read the bound texture, a colour, and the two things
/// [`SceneMaterial`] reads out of `normal`.
pub fn vertex(
    position: (f32, f32),
    uv: (f32, f32),
    colour: Color,
    map_uv: (f32, f32),
    kind: f32,
) -> Vertex {
    Vertex {
        position: vec3(position.0, position.1, 0.0),
        uv: vec2(uv.0, uv.1),
        color: colour.into(),
        normal: vec4(map_uv.0, map_uv.1, kind, 0.0),
    }
}

/// How a sprite the player stands behind is thinned out: by the shader's screen-door when the scene
/// material draws it, by plain transparency when it does not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Veil {
    /// What the vertex colour's alpha is multiplied by.
    pub alpha: f32,
    /// The share of the sprite's pixels the shader drops, carried in `normal.w`.
    pub dither: f32,
}

impl Veil {
    /// The veil that leaves a sprite `opacity` of itself; `dithered` says whether the scene
    /// material is bound to drop the pixels.
    pub fn of(opacity: f32, dithered: bool) -> Self {
        let opacity = if opacity.is_nan() {
            1.0
        } else {
            opacity.clamp(0.0, 1.0)
        };
        if dithered {
            Self {
                alpha: 1.0,
                dither: 1.0 - opacity,
            }
        } else {
            Self {
                alpha: opacity,
                dither: 0.0,
            }
        }
    }

    /// `vertex` with this veil laid over it.
    pub fn over(self, mut vertex: Vertex) -> Vertex {
        vertex.normal.w = self.dither;
        vertex.color[3] = (f32::from(vertex.color[3]) * self.alpha).round() as u8;
        vertex
    }
}

#[cfg(test)]
#[path = "scene_material.test.rs"]
mod tests;
