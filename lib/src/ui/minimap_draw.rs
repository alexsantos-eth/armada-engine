use iso::i18n::tr_with;
use iso::minimap::MarkKind;
use macroquad::prelude::*;

use super::draw::{draw_label, draw_piece, rgb, sunk_while, text_width};
use super::hud::ClayHud;
use super::layout::HudLayout;
use super::skin::ClaySkin;

/// The terrain's share of the frame's width: wider than the hole inside the ring (see `.ac-minimap`).
const WINDOW_SHARE: f32 = 0.9;
/// The pin's share of the frame's width.
const PIN_SHARE: f32 = 0.15;
/// A building mark's share of the frame's width.
const MARK_SHARE: f32 = 0.15;
/// The coordinates label's height.
const LABEL_SIZE: f32 = 16.0;

/// The kit piece of a building's mark.
fn mark_piece(kind: MarkKind) -> &'static str {
    match kind {
        MarkKind::Market => "market_mark",
        MarkKind::Smithy => "smithy_mark",
        MarkKind::Ship => "ship_mark",
        MarkKind::DartTower => "dart_tower_mark",
        MarkKind::BoulderTower => "boulder_tower_mark",
        MarkKind::FlameTower => "flame_tower_mark",
        MarkKind::ResinTotem => "resin_totem_mark",
        MarkKind::AmberSpire => "amber_spire_mark",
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
