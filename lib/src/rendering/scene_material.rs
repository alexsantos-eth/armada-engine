//! The one shader the whole scene is drawn with.

use macroquad::prelude::*;
use miniquad::{
    BlendFactor, BlendState, BlendValue, Equation, PipelineParams, UniformDesc, UniformType,
};

use crate::lighting::fire_light::{FireLight, MAX_FIRE_LIGHTS};
use crate::water::wake::WAKE_POINTS;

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

/// `normal.x` of a vertex of a clay blob drawn lit (a leaf, a drop of water, a fly): it has no map,
/// so the shader builds its normal from how much the vertex faces the top, the left and the right
/// face of the voxel it fills: the left share in `normal.y` and the right share, scaled by 0.4, in
/// `normal.z` (see [`blob_weights`]). An eighth of the strength of its light is in the fraction.
pub const BLOB: f32 = 8.0;

/// The `normal.x` of a lit blob vertex with `strength` (clamped to 0..=7): the flag and an eighth
/// of the strength.
pub fn blob_flag(strength: f32) -> f32 {
    BLOB + strength.clamp(0.0, 7.0) / 8.0
}

/// The `(normal.y, normal.z)` of a lit blob vertex that faces the left face by `left` and the
/// right face by `right`; `normal.z` stays under 0.5 so the shader does not take it for a shadow.
pub fn blob_weights(left: f32, right: f32) -> (f32, f32) {
    (left, right * 0.4)
}

/// `normal.x` of a vertex of the top of a cell of water: the shader paints it whole, from `uv`, which
/// holds the vertex's world position in cells, and `normal.y`, its distance from the shore in cells.
pub const WATER: f32 = 5.0;

/// `normal.x` of the foam the shore lays over a cell of water, after what the water mirrors: the
/// same vertices as [`WATER`], and the shader paints only the foam, with its own alpha.
pub const FOAM: f32 = 6.0;

/// `normal.x` of the foam that climbs the vertical face of the bank at the water's edge: `uv` holds
/// where the vertex lies along the bank, in cells, and how high up the face, in blocks.
pub const WALL_FOAM: f32 = 7.0;

/// Where `normal.y` of a sprite vertex starts when it is a reflection: what the water mirrors is
/// shaken sideways by the waves, and the fraction above this is how far, in the texture's own
/// `u`.
pub const WOBBLE: f32 = 10.0;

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
uniform float Moon;
// The colour the shadows sink towards (rgb) and how much of its hue a face turned from the sun takes
// (a): shade reads cool and coloured, not grey.
uniform vec4 Shade;
uniform float LightCount;
uniform vec4 FireLights[8];
// Seconds the water has been moving for.
uniform float Time;
uniform vec4 Wake[6];
// Screen position of the world's origin on the water's plane (xy) and half a cell's width and height
// on screen (zw): reads a point of the screen as a point of the water, in cells.
uniform vec4 Plane;

const float AMBIENT = 0.375;
const vec3 MOON_DIR = vec3(-0.45, -0.25, 0.86);
const vec3 MOON_TINT = vec3(1.1, 1.05, 1.25);
const float MOON_RIM = 0.18;
const float MOON_RIM_GROUND = 0.05;
// How high the fires hang over the ground, in tiles: a face turned away from one stays dark and a
// roof catches it only slantwise.
const float FIRE_HEIGHT = 0.4;
// How much a fire's light moves the shade of a face: lit sides up, backs down.
const float FIRE_SHAPING = 2.0;
// How steep the swell tilts the water.
const float WATER_TILT = 3.2;


// How sharply the cells' borders are blended together: higher is closer to straight edges.
const float SOFT = 6.0;
// The wobble, in pixels, that `data.y` carries as a share of the artwork's width.
const float WOBBLE_PX = 3.5;
// How much more than the water itself the wake moves what it mirrors.
const float WAKE_REFLECTION_GAIN = 1.0;

// Random point of a lattice cell, in 0..1 on both axes. The lattice repeats every 64 cells so the
// arguments stay small.
vec2 hash2(vec2 cell) {
    cell = mod(cell, 64.0);
    vec2 h = vec2(dot(cell, vec2(127.1, 311.7)), dot(cell, vec2(269.5, 183.3)));
    return fract(sin(h) * 43758.5453);
}

float hash1(vec2 cell) {
    return hash2(cell).x;
}

// Smooth noise in 0..1.
float vnoise(vec2 p) {
    vec2 i = floor(p);
    vec2 f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash1(i), hash1(i + vec2(1.0, 0.0)), f.x),
               mix(hash1(i + vec2(0.0, 1.0)), hash1(i + vec2(1.0, 1.0)), f.x), f.y);
}

// Cellular noise whose points drift with `phase`: x is the distance to the nearest point, y the
// distance to the second nearest (their gap is small along the borders between cells), and z a
// random number in 0..1 that belongs to the border between those two cells, the same seen from
// either side.
vec3 cells(vec2 p, float phase) {
    vec2 n = floor(p);
    vec2 f = fract(p);
    float d1 = 8.0;
    float d2 = 8.0;
    float s1 = 0.0;
    float s2 = 0.0;
    float total = 0.0;
    for (int j = -1; j <= 1; j++) {
        for (int i = -1; i <= 1; i++) {
            vec2 g = vec2(float(i), float(j));
            vec2 h = hash2(n + g);
            vec2 o = 0.5 + 0.42 * sin(phase + 6.2831 * h);
            vec2 r = g + o - f;
            float d = length(r);
            total += exp(-SOFT * d);
            if (d < d1) {
                d2 = d1;
                s2 = s1;
                d1 = d;
                s1 = h.x + h.y;
            } else if (d < d2) {
                d2 = d;
                s2 = h.x + h.y;
            }
        }
    }
    // The gap between the nearest point and all the others blended: it closes along a border like
    // the plain difference of distances, but rounds off where three cells meet.
    float nearest = exp(-SOFT * d1);
    float gap = log(nearest / max(total - nearest, 0.0001)) / SOFT;
    return vec3(d1, d1 + max(gap, 0.0), fract((s1 + s2) * 7.31));
}

// The colour of the water at world position `p` (cells), `shore` cells from the shore: a gradient
// from turquoise in the shallows to deep blue, the light of a drifting cellular net on it, and the
// foam that lies along the shore and round whatever stands in the water.
// The sun's glint on the swell: the camera looks down at a fixed angle, so what varies is the
// tilt of each wave, read from a slope of smooth noise. The shallows stay clear.
vec3 water_sheen(vec2 q, vec3 colour, float deep) {
    float h = vnoise(q * 1.7 + vec2(Time * 0.12, -Time * 0.09)) + 0.5 * vnoise(q * 3.9 - vec2(Time * 0.2, 0.0));
    vec2 slope = vec2(vnoise(q * 1.7 + vec2(0.35 + Time * 0.12, -Time * 0.09)) + 0.5 * vnoise(q * 3.9 + vec2(0.35 - Time * 0.2, 0.0)) - h,
                      vnoise(q * 1.7 + vec2(Time * 0.12, 0.35 - Time * 0.09)) + 0.5 * vnoise(q * 3.9 + vec2(-Time * 0.2, 0.35)) - h);
    vec3 n = normalize(vec3(-slope * WATER_TILT, 1.0));
    // Towards the camera, in the model axes the sun is given in.
    vec3 view = vec3(0.41, -0.41, 0.82);
    float glint = pow(max(dot(reflect(-view, n), Sun.xyz), 0.0), 40.0);
    return colour + vec3(1.0, 0.95, 0.8) * glint * Sun.w * 0.5 * smoothstep(0.05, 0.6, deep);
}

vec4 water_paint(vec2 p, float shore) {
    float t = Time;
    float deep = smoothstep(0.0, 5.0, shore);
    vec3 colour = mix(vec3(0.30, 0.82, 0.82), vec3(0.12, 0.62, 0.88), smoothstep(0.0, 0.45, deep));
    colour = mix(colour, vec3(0.06, 0.34, 0.78), smoothstep(0.35, 1.0, deep));

    // The swell bends the net a little, so it breathes instead of sliding.
    vec2 q = p + 0.10 * vec2(sin(p.y * 1.9 + t * 0.9), cos(p.x * 1.7 + t * 0.8));
    // A swimmer pushes rings out through the net, and the closer to it the more it is bent; its
    // foam gathers within the same reach, shrinking as the wake behind it fades.
    float stir = -1.0;
    // The wake is read as a line through its points, so the swell and the foam run on unbroken. The
    // line is itself bent by the swell, and as it dies it spreads wide while it fades.
    vec2 pw = p + 0.11 * vec2(sin(p.y * 3.1 + t * 0.7), cos(p.x * 2.7 - t * 0.6));
    float lace_fade = 0.0;
    for (int i = 0; i < 5; i++) {
        vec4 a = Wake[i];
        vec4 b = Wake[i + 1];
        if (a.z > 0.0) {
            if (b.z <= 0.0) {
                b = a;
            }
            vec2 along = b.xy - a.xy;
            float h = clamp(dot(pw - a.xy, along) / max(dot(along, along), 0.0001), 0.0, 1.0);
            vec2 away = pw - (a.xy + along * h);
            float strength = mix(a.z, b.z, h);
            float age = mix(a.w, b.w, h);
            float r = length(away);
            float reach = 0.35 + 1.1 * strength + 0.5 * age;
            float fall = 1.0 - smoothstep(0.0, reach, r);
            q += away / max(r, 0.01) * fall * fall * strength * 0.30 * sin(r * 11.0 - t * 5.0);
            float width = 0.04 + 0.07 * strength + 0.34 * age;
            float edge = width - r + 0.08 * (vnoise(pw * 5.0 + t * 0.05) - 0.5);
            // Segments blend into each other (a smooth max), so the joints round off instead of
            // meeting at a corner.
            float join = clamp(0.5 + 0.5 * (edge - stir) / 0.09, 0.0, 1.0);
            stir = mix(stir, edge, join) + 0.09 * join * (1.0 - join);
            lace_fade = mix(lace_fade, strength, join);
        }
    }
    // A slower, wider bend on top rounds the straight borders into curves.
    q += 0.28 * vec2(sin(p.y * 0.9 + p.x * 0.6 + t * 0.3), cos(p.x * 1.1 - p.y * 0.5 + t * 0.25));
    vec3 net = cells(q * 2.0 + vec2(0.0, t * 0.05), t * 0.55);
    vec3 fine = cells(q * 4.3 + vec2(7.3, 1.7 - t * 0.04), t * 0.8 + 2.0);
    // Only some borders carry light, and each swells and fades out on its own slow beat.
    float lit_net = smoothstep(0.5, 0.95, 0.5 + 0.5 * sin(6.2831 * (net.z + t * 0.03)));
    float lit_fine = smoothstep(0.6, 0.97, 0.5 + 0.5 * sin(6.2831 * (fine.z + t * 0.04)));
    float gap = net.y - net.x;
    float lines = ((1.0 - smoothstep(0.0, 0.03, gap)) * 0.6 + (1.0 - smoothstep(0.0, 0.14, gap)) * 0.16) * lit_net;
    float fine_gap = fine.y - fine.x;
    float fine_lines = ((1.0 - smoothstep(0.0, 0.03, fine_gap)) * 0.22 + (1.0 - smoothstep(0.0, 0.12, fine_gap)) * 0.08) * lit_fine;
    colour += vec3(0.55, 0.98, 1.0) * (lines + fine_lines) * mix(0.85, 0.45, deep);
    colour = water_sheen(q, colour, deep);

    // Foam: a band along the shore whose edge swells and recedes, broken into bubbles and lace.
    float swell = vnoise(p * 2.1 + vec2(t * 0.07, -t * 0.05)) - 0.5;
    float reach = 0.50 + 0.08 * sin(t * 0.9 + swell * 7.0) + 0.35 * swell;
    float band = (reach - shore) / 0.4;
    // Warped by noise and sized by cell, so the bubbles are lumpy and uneven, never round.
    vec2 lump = vec2(vnoise(q * 4.7 + 3.0), vnoise(q * 4.7 + 17.0)) - 0.5;
    vec3 bubbles = cells(q * 3.2 + vec2(3.1, 9.4) + 0.55 * lump, t * 0.35);
    float bubble_size = 0.09 + 0.17 * bubbles.z;
    float hole = smoothstep(bubble_size, bubble_size + 0.05, bubbles.x + 0.10 * (vnoise(q * 9.0) - 0.5));
    float dense = smoothstep(0.55, 1.0, band);
    float foam = smoothstep(0.0, 0.25, band) * mix(hole, 1.0, dense);
    float lace = (1.0 - smoothstep(0.03 + 0.04 * fine.z, 0.07 + 0.06 * fine.z, fine.x + 0.05 * (vnoise(q * 11.0) - 0.5))) * smoothstep(-0.45, -0.05, band) * step(band, 0.0);
    float shore_foam = max(foam, lace * 0.9);
    float trail = smoothstep(0.0, 0.07, stir) * mix(smoothstep(0.35, 0.6, vnoise(pw * 7.0 + t * 0.04)), 1.0, 0.45);
    float trail_foam = trail * min(lace_fade * 2.5, 0.85);
    vec3 white = vec3(0.97, 0.99, 1.0);
    float body = mix(0.62, 0.97, dense);
    // The shore's foam is returned apart, to be laid over what the water mirrors.
    return vec4(mix(colour, white, clamp(trail_foam, 0.0, 1.0) * body), clamp(shore_foam, 0.0, 1.0) * body);
}

// How far the swimmer's wake pushes the water at world position `p` (cells): the same rings that
// bend the water's net, so what it mirrors moves with it.
vec2 wake_push(vec2 p) {
    float t = Time;
    vec2 pw = p + 0.11 * vec2(sin(p.y * 3.1 + t * 0.7), cos(p.x * 2.7 - t * 0.6));
    vec2 push = vec2(0.0);
    for (int i = 0; i < 5; i++) {
        vec4 a = Wake[i];
        vec4 b = Wake[i + 1];
        if (a.z > 0.0) {
            if (b.z <= 0.0) {
                b = a;
            }
            vec2 along = b.xy - a.xy;
            float h = clamp(dot(pw - a.xy, along) / max(dot(along, along), 0.0001), 0.0, 1.0);
            vec2 away = pw - (a.xy + along * h);
            float strength = mix(a.z, b.z, h);
            float age = mix(a.w, b.w, h);
            float r = length(away);
            float reach = 0.35 + 1.1 * strength + 0.5 * age;
            float fall = 1.0 - smoothstep(0.0, reach, r);
            push += away / max(r, 0.01) * fall * fall * strength * 0.30 * sin(r * 11.0 - t * 5.0);
        }
    }
    return push;
}

// The foam of a wave lapping a vertical face: `s` runs along the face, in cells, and `h` is the
// height above the waterline, in blocks. The crest swells and recedes, its edge is lumpy, bubbles
// open holes in the body. Returns the foam's alpha.
float wall_foam(float s, float h) {
    float t = Time;
    float lap = 0.5 + 0.5 * sin(t * 0.9 + s * 0.7);
    float crest = 0.10 + 0.06 * sin(s * 6.0 + t * 1.3) + 0.035 * sin(s * 13.0 - t * 1.9)
        + 0.07 * (vnoise(vec2(s * 2.5, t * 0.35)) - 0.5);
    crest = max(crest * (0.55 + 0.45 * lap) + 0.10 * lap, 0.02);
    // Holes as lumpy and uneven as the foam on the water: the cells are warped by noise and each
    // is sized on its own. A block is shorter on screen than a cell is long, so `h` is stretched.
    vec2 q = vec2(s * 3.2, h * 5.2);
    vec2 lump = vec2(vnoise(q * 1.5 + 3.0), vnoise(q * 1.5 + 17.0)) - 0.5;
    vec3 bubbles = cells(q + vec2(3.1, 9.4) + 0.55 * lump, t * 0.35);
    float size = 0.09 + 0.17 * bubbles.z;
    float hole = smoothstep(size, size + 0.05, bubbles.x + 0.10 * (vnoise(q * 3.0) - 0.5));
    float body = 1.0 - smoothstep(crest - 0.06, crest + 0.015, h + 0.02 * sin(s * 21.0 + t * 2.0));
    float dense = smoothstep(crest * 0.7, 0.0, h);
    float foam = body * mix(hole, 1.0, dense);
    return clamp(foam, 0.0, 1.0);
}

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
        float far = dot(away, away);
        // Most of the screen is out of every fire's reach: skip the rest there.
        if (far < lamp.w * lamp.w) {
            float fall = 1.0 - sqrt(far) / lamp.w;
            // The ground displacement from the fire in model axes, from the screen's two axes.
            vec3 to = normalize(vec3(-(away.x + away.y), -(away.x - away.y), FIRE_HEIGHT * 1.4142));
            facing += fall * fall * lamp.z * dot(n, to);
        }
    }
    // The moon rims what faces up and away from the viewer, so crowns and roofs keep their outline.
    float rim = max(dot(n, MOON_DIR), 0.0);
    rim = Moon * rim * rim * (terrain ? MOON_RIM_GROUND : MOON_RIM);
    light *= clamp(1.0 + facing * FIRE_SHAPING, 0.5, 1.5);
    // How strongly it reads: more than 1 pushes the shade and the light further from plain colour.
    light = max(1.0 + (light - 1.0) * gain, 0.0);
    // The less of the sun a face gets, the more it takes the shade's hue, its brightness kept.
    float sunlit = clamp(Sun.w * max(dot(n, Sun.xyz), 0.0) / (1.0 - AMBIENT), 0.0, 1.0);
    vec3 hue = Shade.rgb / max(dot(Shade.rgb, vec3(0.299, 0.587, 0.114)), 0.001);
    colour *= mix(vec3(1.0), hue, Shade.a * (1.0 - sunlit));
    // The light adds in linear space, the sprite's colour is encoded: 1 / 2.2 brings it back.
    return colour * pow(clamp(light, 0.0, 1.8), 0.4545) + MOON_TINT * rim;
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
        gl_FragColor = vec4(Shade.rgb, cover * color.a);
    } else {
        if (data.w > 0.0 && bayer4(gl_FragCoord.xy) < data.w) {
            discard;
        }
        if (data.x > 4.5 && data.x < 5.5) {
            vec3 paint = water_paint(uv, data.y).rgb;
            gl_FragColor = vec4(light_by(paint, vec3(0.0, 0.0, 1.0), false, 1.0), 1.0);
            return;
        }
        if (data.x > 6.5 && data.x < 7.5) {
            float foam = wall_foam(uv.x, uv.y);
            // The body of the wave is tinted by the water behind it, brightest at its crest.
            float tint = 0.35 * (1.0 - smoothstep(0.0, 0.3, uv.y)) + 0.12 * vnoise(vec2(uv.x * 6.0, uv.y * 9.0 + Time * 0.3));
            vec3 white = mix(vec3(0.97, 0.99, 1.0), vec3(0.62, 0.84, 0.92), tint);
            gl_FragColor = vec4(light_by(white, vec3(0.0, 0.0, 1.0), false, 1.0), foam * 0.95);
            return;
        }
        if (data.x > 5.5 && data.x < 6.5) {
            float foam = water_paint(uv, data.y).a;
            gl_FragColor = vec4(light_by(vec3(0.97, 0.99, 1.0), vec3(0.0, 0.0, 1.0), false, 1.0), foam);
            return;
        }
        vec2 at = uv;
        if (data.x < 3.5 && data.y > 9.5) {
            // A reflection: a slow swell runs down the whole picture and sways it sideways. It is
            // read from the artwork's own rows, not from the screen, so moving does not make it
            // shimmer, and its waves are long enough to bend the sprite, not to cut it in strips.
            float ripple = sin(at.y * 300.0 + Time * 1.6) + 0.5 * sin(at.y * 710.0 - Time * 2.1);
            float shove = ripple * (data.y - 10.0);
            // Where the swimmer stirs the water the picture is shoved the way the water is: the
            // push, in cells, is read on the water's plane under this pixel and turned into the
            // screen's own sideways pixels, which `data.y` turns into the artwork's `u`.
            vec2 span = (screen - Plane.xy) / Plane.zw;
            vec2 cell = vec2(span.x - span.y, -span.x - span.y) * 0.5;
            vec2 push = wake_push(cell);
            shove += (push.x - push.y) * Plane.z * (data.y - 10.0) / WOBBLE_PX * WAKE_REFLECTION_GAIN;
            // A reflection carries where its artwork starts (`data.z`) and ends (`-data.w`) in the
            // atlas; the shove dies out towards those edges, so it never reads past them and cuts
            // the picture off in a straight line.
            float left = data.z * 2.0;
            float right = -data.w;
            float room = min(uv.x - left, right - uv.x) / max(right - left, 0.0001);
            at.x += shove * smoothstep(0.0, 0.2, room);
        }
        vec4 sprite = color * texture2D(Texture, at);
        // data.x says where the sprite's normals are: 0 in the normal atlas, UNLIT (1) nowhere (a
        // sheet without a map: the normal atlas does not describe its UVs), SHEET_NORMALS (2) in
        // the right half of its own texture, TERRAIN (3) in the normal atlas with softer relief, BLOB (8)
        // nowhere: the blob's own.
        vec3 lit;
        if (data.x > 7.5) {
            // A lit blob: the normal is the mix of the three faces it leans on.
            float left = data.y;
            float right = data.z * 2.5;
            vec3 n = normalize(vec3(right, -left, max(1.0 - left - right, 0.0)) + vec3(0.0, 0.0, 0.0001));
            lit = light_by(sprite.rgb, n, false, (data.x - 8.0) * 8.0);
        } else if (data.x > 0.5 && data.x < 1.5) {
            lit = sprite.rgb;
        } else {
            lit = shade(sprite.rgb, uv, data.x > 1.5 && data.x < 2.5, data.x > 2.5 && data.x < 3.5);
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
                    UniformDesc::new("Moon", UniformType::Float1),
                    UniformDesc::new("Shade", UniformType::Float4),
                    UniformDesc::new("Time", UniformType::Float1),
                    UniformDesc::new("Wake", UniformType::Float4).array(WAKE_POINTS),
                    UniformDesc::new("Plane", UniformType::Float4),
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
    /// normal map's axes), how much of the `moon` rims the faces (`0.0` by day), the fires' `lamps`
    /// and the `tile` size on screen; `shade` is the colour the shadows sink towards (rgb) and how
    /// much of its hue the faces in shade take (alpha).
    pub fn set_light(
        &self,
        (sun, moon): (Vec3, f32),
        (relief, shade): (f32, Color),
        lamps: &[FireLight],
        tile: (f32, f32),
    ) {
        let mut packed = [Vec4::ZERO; MAX_FIRE_LIGHTS];
        for (slot, light) in packed.iter_mut().zip(lamps) {
            *slot = vec4(light.x, light.y, light.intensity, light.radius);
        }
        let root = std::f32::consts::FRAC_1_SQRT_2;
        self.material.set_uniform("Sun", sun_uniform(sun));
        self.material.set_uniform("Relief", relief);
        self.material.set_uniform("Moon", moon);
        self.material
            .set_uniform("Shade", vec4(shade.r, shade.g, shade.b, shade.a));
        self.material
            .set_uniform("LightAxes", vec2(tile.0 * root, tile.1 * root));
        self.material
            .set_uniform("LightCount", lamps.len().min(MAX_FIRE_LIGHTS) as f32);
        self.material.set_uniform_array("FireLights", &packed[..]);
    }

    /// Sets how long the water has been moving for, in seconds.
    pub fn set_time(&self, seconds: f32) {
        self.material.set_uniform("Time", seconds);
    }

    /// Sets the points the swimmer stirs the water at: `(x, y, strength, age)` in world cells.
    pub fn set_wake(&self, points: &[[f32; 4]; WAKE_POINTS]) {
        let packed = points.map(|p| vec4(p[0], p[1], p[2], p[3]));
        self.material.set_uniform_array("Wake", &packed[..]);
    }

    /// Sets where the water's plane lies on screen: the world's origin there and half a cell's
    /// width and height, which is how the shader reads a pixel of a reflection as a point of the
    /// water.
    pub fn set_water_plane(&self, origin: (f32, f32), half_cell: (f32, f32)) {
        self.material
            .set_uniform("Plane", vec4(origin.0, origin.1, half_cell.0, half_cell.1));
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
