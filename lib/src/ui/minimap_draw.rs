//! Paints the compass button and the minimap: the terrain texture turned to the game's isometric
//! view under the kit's round frame, the player's pin in the middle and their column under it.

use iso::economy::MerchantKind;
use iso::i18n::tr_with;
use macroquad::prelude::*;

use super::draw::{draw_label, draw_piece, rgb, sunk_while, text_width};
use super::hud::ClayHud;
use super::layout::HudLayout;
use super::skin::ClaySkin;

/// The terrain's share of the frame's width: wider than the hole inside the ring (see `.ac-minimap`),
/// so its edge hides under the ring and no gap is left between them.
const WINDOW_SHARE: f32 = 0.9;
/// The pin's share of the frame's width.
const PIN_SHARE: f32 = 0.15;
/// A merchant mark's share of the frame's width.
const MARK_SHARE: f32 = 0.18;
/// The coordinates label's height.
const LABEL_SIZE: f32 = 16.0;

/// The kit piece of a merchant's mark.
fn mark_piece(kind: MerchantKind) -> &'static str {
    match kind {
        MerchantKind::Market => "market_mark",
        MerchantKind::Smithy => "smithy_mark",
    }
}

/// The compass button; it sinks and opens its lid while the minimap is on screen.
pub(super) fn draw_compass(skin: &ClaySkin, hud: &ClayHud, layout: &HudLayout) {
    sunk_while(layout.compass, true, hud.minimap_open, |_| {
        let piece = if hud.minimap_open {
            "compass_open"
        } else {
            "compass"
        };
        draw_piece(skin, piece, layout.compass, 1.0);
    });
}

/// The minimap, when it is on.
pub(super) fn draw_minimap(skin: &ClaySkin, hud: &ClayHud, layout: &HudLayout) {
    let (true, Some(texture)) = (hud.minimap_open, hud.minimap.texture()) else {
        return;
    };
    let frame = layout.minimap;
    let window = frame.w * WINDOW_SHARE;
    let (cx, cy) = (frame.x + frame.w / 2.0, frame.y + frame.h / 2.0);
    // World +x runs up and to the right on screen, so the map turns an eighth of a turn anticlockwise.
    draw_texture_ex(
        texture,
        cx - window / 2.0,
        cy - window / 2.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(window, window)),
            rotation: -std::f32::consts::FRAC_PI_4,
            ..Default::default()
        },
    );
    draw_piece(skin, "minimap_frame", frame, 1.0);
    let cell = window / (2 * super::minimap::RADIUS + 1) as f32;
    let size = frame.w * MARK_SHARE;
    for mark in &hud.minimap.marks {
        let (x, y) = super::minimap::mark_offset(mark.dx, mark.dy, cell);
        let piece = mark_piece(mark.kind);
        draw_piece(
            skin,
            piece,
            Rect::new(cx + x - size / 2.0, cy + y - size / 2.0, size, size),
            1.0,
        );
    }
    let pin = frame.w * PIN_SHARE;
    draw_piece(
        skin,
        "minimap_pin",
        Rect::new(cx - pin / 2.0, cy - pin / 2.0, pin, pin),
        1.0,
    );
    let (x, y) = hud.minimap.centre;
    let text = tr_with(
        "minimap.position",
        &[("x", &x.to_string()), ("y", &y.to_string())],
    );
    let width = text_width(skin, &text, LABEL_SIZE);
    draw_label(
        skin,
        &text,
        (cx - width / 2.0, frame.y + frame.h + 4.0),
        LABEL_SIZE,
        rgb(skin.palette.cream, 1.0),
        rgb(skin.palette.ink, 1.0),
        3.0,
    );
}

#[cfg(test)]
#[path = "minimap_draw.test.rs"]
mod tests;
