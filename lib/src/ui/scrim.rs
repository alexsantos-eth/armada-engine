use macroquad::prelude::*;

/// The darkest the veil behind an open menu gets.
pub(crate) const SCRIM_ALPHA: f32 = 0.45;

/// The veil's opacity once the world behind the menu is `blur` of `full` pixels out of focus.
pub(crate) fn scrim_alpha(blur: f32, full: f32) -> f32 {
    SCRIM_ALPHA * (blur / full.max(f32::EPSILON)).clamp(0.0, 1.0)
}

/// Paints the one dark veil every menu and dialog sits on, as clear as the blur is.
pub(crate) fn draw_scrim(blur: f32, full: f32) {
    let alpha = scrim_alpha(blur, full);
    if alpha > 0.0 {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            Color::new(0.04, 0.03, 0.02, alpha),
        );
    }
}

#[cfg(test)]
#[path = "scrim.test.rs"]
mod tests;
