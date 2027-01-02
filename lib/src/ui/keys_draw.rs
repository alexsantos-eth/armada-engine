use iso_engine::guide::{Cap, KeysShow, MouseFace};
use macroquad::prelude::*;

use super::controls_draw::key_piece;
use super::draw::{PRESS_OFFSET, PRESS_SCALE, draw_icon, draw_piece, posed, rgb};
use super::skin::ClaySkin;
use super::text::{Align, draw_text_in};

/// The icons of the mouse: at rest, with its right button down and with its wheel turning.
pub(crate) const MICE: [&str; 3] = ["mouse", "mouse_right", "mouse_wheel"];
/// The size of a letter and of a word on a key.
const LETTER: f32 = 22.0;
const WORD: f32 = 18.0;

/// The icon of a mouse with `face`.
const fn mouse_icon(face: MouseFace) -> &'static str {
    match face {
        MouseFace::Rest => MICE[0],
        MouseFace::Right => MICE[1],
        MouseFace::Wheel => MICE[2],
    }
}

/// Paints one key with what is printed on it.
fn draw_cap(skin: &ClaySkin, cap: &Cap, alpha: f32) {
    let rect = cap.rect;
    let paint = || {
        draw_piece(skin, key_piece(cap.pressed, cap.pressed), rect, alpha);
        let ink = rgb(skin.palette.ink, alpha);
        let room = Rect::new(rect.x + 6.0, rect.y + 4.0, rect.w - 12.0, rect.h - 8.0);
        let size = if cap.label.chars().count() > 1 {
            WORD
        } else {
            LETTER
        };
        draw_text_in(
            skin,
            (&cap.label, size),
            room,
            Align::Middle,
            (ink, ink, 0.0),
        );
    };
    if cap.pressed {
        let middle = rect.center();
        let scale = (PRESS_SCALE, PRESS_SCALE);
        posed((middle.x, middle.y), scale, 0.0, PRESS_OFFSET, paint);
    } else {
        paint();
    }
}

/// Paints the keys and the mouse that show what to press.
pub(crate) fn draw_keys(skin: &ClaySkin, show: &KeysShow) {
    for cap in &show.caps {
        draw_cap(skin, cap, show.alpha);
    }
    let Some((rect, face)) = show.mouse else {
        return;
    };
    if let Some(icon) = skin.items.get(mouse_icon(face)) {
        draw_icon(icon, rect, show.alpha);
    }
}

#[cfg(test)]
#[path = "keys_draw.test.rs"]
mod tests;
