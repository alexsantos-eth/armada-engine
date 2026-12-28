/// The uniform with how much burn, venom and daze the player feels, and the seconds of its clock.
pub const AILS: &str = "Ails";

/// The GLSL of the player's ailments: `ailSway` bends the view, `ailGhost` doubles it and `ailTone` tints its edges.
pub const AILMENT_GLSL: &str = r#"
uniform vec4 Ails;

vec2 ailSway(vec2 point) {
    vec2 rim = smoothstep(vec2(0.0), vec2(0.08), min(point, 1.0 - point));
    vec2 wave = vec2(
        sin(point.y * 9.0 + Ails.w * 2.1) + 0.5 * sin(point.y * 17.0 - Ails.w * 1.3),
        sin(point.x * 7.0 + Ails.w * 1.7)
    );
    return point + wave * vec2(0.0042, 0.0034) * rim * Ails.z;
}

vec2 ailGhost() {
    return vec2(sin(Ails.w * 1.1), 0.5 * cos(Ails.w * 0.9)) * 0.011 * Ails.z;
}

vec3 ailTone(vec3 colour, vec2 point) {
    vec2 from = (point - 0.5) * 2.0;
    float edge = smoothstep(0.35, 1.5, length(from));
    float luma = dot(colour, vec3(0.299, 0.587, 0.114));
    float pulse = 0.72 + 0.28 * sin(Ails.w * 2.4);
    vec3 sick = vec3(0.34, 0.62, 0.16) * (0.35 + luma);
    colour = mix(colour, sick, edge * 0.8 * pulse * Ails.y);
    float flicker = 0.8 + 0.12 * sin(Ails.w * 9.0) + 0.08 * sin(Ails.w * 15.7 + from.x * 2.0);
    colour += vec3(0.95, 0.3, 0.06) * edge * edge * 0.75 * flicker * Ails.x;
    return colour;
}
"#;

#[cfg(test)]
#[path = "ailment_lens.test.rs"]
mod tests;
