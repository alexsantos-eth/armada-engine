//! Paints the space HUD from the kit: the hull points and the system name on cream tags, and the
//! round action button with its verb.

use macroquad::prelude::*;

use super::draw::{draw_label, draw_piece, fit_size, posed, rgb, text_width};
use super::skin::ClaySkin;
use super::space::{SpaceLayout, TAG_HEIGHT, TAG_PAD, UiSpace};

/// Size of the system name on its tag.
const NAME_SIZE: f32 = 24.0;
/// How far the idle button swells, and how fast (radians per millisecond).
const SWELL: f32 = 0.035;
const SWELL_RATE: f32 = 0.006;

/// The width the system name takes at its size, for the layout.
pub(crate) fn name_width(skin: &ClaySkin, name: &str) -> f32 {
    text_width(skin, name, NAME_SIZE)
}

/// The layout of `ui` on this screen.
pub(crate) fn space_layout(skin: &ClaySkin, ui: &UiSpace) -> SpaceLayout {
    SpaceLayout::new(
        screen_width(),
        screen_height(),
        ui.max_hull,
        name_width(skin, &ui.system_name),
        ui.touch,
    )
}

/// How much the idle button swells at `clock_ms`.
fn swell_at(clock_ms: f64) -> f32 {
    1.0 + SWELL * (clock_ms as f32 * SWELL_RATE).sin()
}

/// The pose of the action button: its offset, scale and piece.
fn action_pose(held: bool, swell: f32) -> ((f32, f32), (f32, f32), &'static str) {
    if held {
        ((4.0, 5.0), (0.95, 0.92), "action_pressed")
    } else {
        ((0.0, 0.0), (swell, swell), "action")
    }
}

fn draw_hull(skin: &ClaySkin, ui: &UiSpace, layout: &SpaceLayout) {
    draw_piece(skin, "toast", layout.hull, 1.0);
    for (index, pip) in layout.pips.iter().enumerate() {
        let piece = if index < usize::from(ui.hull) {
            "hull_pip"
        } else {
            "hull_pip_empty"
        };
        draw_piece(skin, piece, *pip, 1.0);
    }
}

fn draw_name(skin: &ClaySkin, ui: &UiSpace, layout: &SpaceLayout) {
    let name = layout.name;
    draw_piece(skin, "toast", name, 1.0);
    let size = fit_size(skin, &ui.system_name, NAME_SIZE, name.w - 2.0 * TAG_PAD);
    let width = text_width(skin, &ui.system_name, size);
    let ink = rgb(skin.palette.ink, 1.0);
    draw_label(
        skin,
        &ui.system_name,
        (
            name.x + (name.w - width) / 2.0,
            name.y + (TAG_HEIGHT - size) / 2.0,
        ),
        size,
        ink,
        ink,
        0.0,
    );
}

fn draw_action(
    skin: &ClaySkin,
    ui: &UiSpace,
    verb: &str,
    layout: &SpaceLayout,
    clock_ms: f64,
    held: bool,
) {
    let rect = layout.action;
    let ink = rgb(skin.palette.ink, 1.0);
    let pivot = rect.center();
    let (offset, scale, piece) = action_pose(held, swell_at(clock_ms));
    posed((pivot.x, pivot.y), scale, 0.0, offset, || {
        draw_piece(skin, piece, rect, 1.0);
        let size = fit_size(skin, verb, rect.w * 0.2, rect.w * 0.8);
        let width = text_width(skin, verb, size);
        draw_label(
            skin,
            verb,
            (pivot.x - width / 2.0, pivot.y - size / 2.0),
            size,
            WHITE,
            ink,
            2.0,
        );
        if !ui.touch {
            let badge = Rect::new(rect.x + rect.w - 26.0, rect.y + 2.0, 26.0, 26.0);
            draw_piece(skin, "badge", badge, 1.0);
            let key = text_width(skin, "E", 13.0);
            draw_label(
                skin,
                "E",
                (badge.x + 13.0 - key / 2.0, badge.y + 6.0),
                13.0,
                ink,
                ink,
                0.0,
            );
        }
    });
}

/// Paints the whole space HUD: `held` says a finger or the mouse is down on the button.
pub(crate) fn draw_space_hud(
    skin: &ClaySkin,
    ui: &UiSpace,
    layout: &SpaceLayout,
    clock_ms: f64,
    held: bool,
) {
    draw_hull(skin, ui, layout);
    draw_name(skin, ui, layout);
    if let Some(verb) = &ui.verb {
        draw_action(skin, ui, verb, layout, clock_ms, held);
    }
}

#[cfg(test)]
#[path = "space_draw.test.rs"]
mod tests;
