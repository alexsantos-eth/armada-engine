//! The lens of the miniature look: a disc bokeh, the tone of the focus and a vignette.

/// How many taps the bokeh disc reads.
pub const BOKEH_TAPS: usize = 24;

/// The GLSL of the turn each pixel gives the bokeh's spiral: interleaved gradient noise, so
/// neighbouring pixels read the disc at different angles and the taps blend into a smooth blur
/// instead of showing as copies of the scene.
pub const BOKEH_TURN_GLSL: &str = r#"
mat2 bokehTurn() {
    float noise = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2(0.06711056, 0.00583715))));
    float angle = noise * 6.2831853;
    float c = cos(angle);
    float s = sin(angle);
    return mat2(c, s, -s, c);
}
"#;

/// The turn between consecutive Vogel taps, in radians: `π (3 − √5)`.
pub const GOLDEN_ANGLE: f32 = 2.399_963;

/// How much more a fully bright tap weighs in the bokeh than a black one (`1 + k·luma⁴`).
pub const BOKEH_HIGHLIGHT: f32 = 2.0;

/// Saturation added everywhere, as a share of the source.
pub const SCENE_SATURATION: f32 = 0.0;

/// Saturation added on top where the scene is perfectly sharp.
pub const FOCUS_SATURATION: f32 = 0.02;

/// How far from the centre (0) to a corner (1) the vignette starts.
pub const VIGNETTE_START: f32 = 0.55;

/// How much the vignette darkens the very corners.
pub const VIGNETTE_STRENGTH: f32 = 0.14;

/// The `count` taps of a Vogel spiral over the unit disc: tap `i` at radius `√((i + ½) / n)`,
/// turned `i` golden angles.
pub fn vogel_offsets(count: usize) -> Vec<(f32, f32)> {
    (0..count)
        .map(|i| {
            let radius = ((i as f32 + 0.5) / count as f32).sqrt();
            let theta = i as f32 * GOLDEN_ANGLE;
            (theta.cos() * radius, theta.sin() * radius)
        })
        .collect()
}

/// `value` written as a GLSL float literal.
pub fn glsl_float(value: f32) -> String {
    format!("{value:?}")
}

/// The GLSL that blurs the glow map by the same disc as the scene: `glowBokeh`, the plain mean of
/// the taps (the map holds premultiplied light, so a mean is the right blur).
pub fn glow_lens_glsl() -> String {
    let taps: String = vogel_offsets(BOKEH_TAPS)
        .iter()
        .map(|(x, y)| {
            format!(
                "    sum += texture2D(GlowMap, point + turn * vec2({}, {}) * scale);\n",
                glsl_float(*x),
                glsl_float(*y)
            )
        })
        .collect();
    format!(
        r#"
vec4 glowBokeh(vec2 point, float radius) {{
    if (radius < 0.05) {{
        return texture2D(GlowMap, point);
    }}
    vec2 scale = TexelSize * radius;
    mat2 turn = bokehTurn();
    vec4 sum = vec4(0.0);
{taps}    return sum / {count}.0;
}}
"#,
        count = BOKEH_TAPS
    )
}

/// The GLSL the presentation includes: `bokeh`, `lensTone` and `vignette`.
pub fn lens_glsl() -> String {
    let f = glsl_float;
    let taps: String = vogel_offsets(BOKEH_TAPS)
        .iter()
        .map(|(x, y)| {
            format!(
                "    bokehTap(point, turn * vec2({}, {}) * scale, sum);\n",
                f(*x),
                f(*y)
            )
        })
        .collect();
    format!(
        r#"
void bokehTap(vec2 point, vec2 offset, inout vec4 sum) {{
    vec3 tap = texture2D(Texture, point + offset).rgb;
    float luma = dot(tap, vec3(0.299, 0.587, 0.114));
    float weight = 1.0 + {highlight} * luma * luma * luma * luma;
    sum += vec4(tap * weight, weight);
}}

vec3 bokeh(vec2 point, float radius) {{
    if (radius < 0.05) {{
        return texture2D(Texture, point).rgb;
    }}
    vec2 scale = TexelSize * radius;
    mat2 turn = bokehTurn();
    vec4 sum = vec4(0.0);
{taps}    return sum.rgb / sum.a;
}}

vec3 lensTone(vec3 colour, float focus) {{
    float luma = dot(colour, vec3(0.299, 0.587, 0.114));
    return mix(vec3(luma), colour, 1.0 + {scene_sat} + {focus_sat} * focus);
}}

float vignette(vec2 point) {{
    float reach = length(point - 0.5) * 1.41421356;
    return 1.0 - {vig_strength} * smoothstep({vig_start}, 1.0, reach);
}}
"#,
        highlight = f(BOKEH_HIGHLIGHT),
        scene_sat = f(SCENE_SATURATION),
        focus_sat = f(FOCUS_SATURATION),
        vig_strength = f(VIGNETTE_STRENGTH),
        vig_start = f(VIGNETTE_START),
    )
}

#[cfg(test)]
#[path = "lens.test.rs"]
mod tests;
