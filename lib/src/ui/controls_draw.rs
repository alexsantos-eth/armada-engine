use iso::i18n::tr;
use macroquad::prelude::*;

use super::draw::{draw_piece, rgb, sunk};
use super::skin::ClaySkin;
use super::text::{Align, draw_text_in};
use crate::controls::{Button, ControlsLayout, ControlsMenu, current};

/// The size of the title, of the names and hints, of the buttons at the bottom and of the keys.
const TITLE: f32 = 28.0;
const NAME: f32 = 18.0;
const FOOT: f32 = 20.0;
const KEY: f32 = 14.0;
/// The room between a piece and what is written on it.
const INSET: f32 = 10.0;

/// The piece of a key: `accent` stands out, `held` is sunk.
pub(super) const fn key_piece(accent: bool, held: bool) -> &'static str {
    match (accent, held) {
        (true, true) => "key_accent_pressed",
        (true, false) => "key_accent",
        (false, true) => "key_pressed",
        (false, false) => "key",
    }
}

/// Writes `text` on a key of the kit that sinks while it is held; `accent` is the one that stands out.
fn draw_key(skin: &ClaySkin, rect: Rect, accent: bool, text: (&str, f32)) {
    sunk(rect, true, |held| {
        draw_piece(skin, key_piece(accent, held), rect, 1.0);
        let ink = rgb(skin.palette.ink, 1.0);
        let room = Rect::new(
            rect.x + INSET,
            rect.y + 4.0,
            rect.w - 2.0 * INSET,
            rect.h - 8.0,
        );
        draw_text_in(skin, text, room, Align::Middle, (ink, ink, 0.0));
    });
}

/// Paints the settings of the controls: every action with its two keys.
pub(crate) fn draw_controls(skin: &ClaySkin, menu: &ControlsMenu) {
    let layout = ControlsLayout::new(screen_width(), screen_height(), menu.page);
    let bindings = current();
    let ink = rgb(skin.palette.ink, 1.0);
    let cream = rgb(skin.palette.cream, 1.0);
    draw_piece(skin, "hotbar", layout.panel, 1.0);
    let title = (&*tr("controls.title"), TITLE);
    draw_text_in(skin, title, layout.title, Align::Left, (cream, ink, 2.0));
    let hint = if menu.waiting.is_some() {
        "controls.waiting"
    } else {
        "controls.hint"
    };
    let plain = (cream, cream, 0.0);
    draw_text_in(skin, (&tr(hint), NAME), layout.hint, Align::Left, plain);
    for (rect, piece) in layout
        .arrows
        .into_iter()
        .flat_map(|arrows| arrows.into_iter().zip(["page_less", "page_more"]))
    {
        sunk(rect, true, |_| draw_piece(skin, piece, rect, 1.0));
    }
    for row in &layout.rows {
        draw_piece(skin, "shop_row", row.rect, 1.0);
        let left = row.rect.x + INSET + 4.0;
        let name = Rect::new(left, row.rect.y, row.slots[0].x - left, row.rect.h);
        let tones = (ink, ink, 0.0);
        draw_text_in(skin, (&row.action.name(), NAME), name, Align::Left, tones);
        for (slot, button) in bindings.buttons(row.action).into_iter().enumerate() {
            let waits = menu.waiting == Some((row.action, slot));
            let text = if waits {
                tr("controls.press")
            } else {
                button.map_or_else(|| tr("controls.none"), Button::label)
            };
            draw_key(skin, row.slots[slot], waits, (&text, KEY));
        }
    }
    draw_key(skin, layout.reset, false, (&tr("controls.reset"), FOOT));
    draw_key(skin, layout.close, true, (&tr("controls.close"), FOOT));
}

#[cfg(test)]
#[path = "controls_draw.test.rs"]
mod tests;
