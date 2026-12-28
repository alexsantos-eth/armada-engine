use macroquad::prelude::*;

use super::draw::{draw_icon, draw_label, draw_piece, rgb, text_width};
use super::skin::ClaySkin;
use super::text::{Align, TextBlock};
use super::toast::{Toast, ToastIcon, ToastKind, Toasts, toast_pose};

/// The height of a toast of one line, what it leaves over and under its text, and the lines it takes at most.
const HEIGHT: f32 = 54.0;
const AIR: f32 = 26.0;
const LINES: f32 = 3.0;
const GAP: f32 = 8.0;
const TOP: f32 = 18.0;
const PAD: f32 = 14.0;
const ICON: f32 = 38.0;
const TEXT_SIZE: f32 = 24.0;
const COIN: f32 = 24.0;

/// What a toast spends besides its text: padding, icon and the coins at its end.
fn toast_extras(skin: &ClaySkin, toast: &Toast) -> f32 {
    let coins = toast
        .coins
        .map(|(amount, _)| text_width(skin, &format!("+{amount}"), TEXT_SIZE * 0.9));
    extras_width(coins)
}

/// What a toast spends besides its text, given the width of its coin amount, if it has coins.
fn extras_width(coin_text: Option<f32>) -> f32 {
    let extras = PAD * 2.0 + ICON + 10.0;
    coin_text.map_or(extras, |width| extras + 18.0 + COIN + 6.0 + width)
}

/// The room a toast's text has on a screen `screen` wide.
fn text_room(screen: f32, extras: f32) -> f32 {
    screen - 24.0 - extras
}

/// The width of a toast with `text` wide text, never wider than the screen less its margins.
fn full_width(screen: f32, extras: f32, text: f32) -> f32 {
    (extras + text).min(screen - 24.0)
}

/// The sign written before a coin amount.
fn coin_sign(earned: bool) -> &'static str {
    if earned { "+" } else { "-" }
}

/// The text of a toast in the lines it takes on a screen `screen` wide.
fn toast_text(skin: &ClaySkin, toast: &Toast, screen: f32) -> TextBlock {
    let room = text_room(screen, toast_extras(skin, toast));
    let tall = LINES * TEXT_SIZE * 1.1;
    TextBlock::fit(skin, &toast.text, TEXT_SIZE, (room, tall))
}

/// How tall a toast with a text `tall` high is.
fn toast_height(tall: f32) -> f32 {
    (tall + AIR).max(HEIGHT)
}

/// Paints a toast from `top` down and tells how tall it is.
fn draw_toast(skin: &ClaySkin, toast: &Toast, top: f32) -> f32 {
    let screen = screen_width();
    let text = toast_text(skin, toast, screen);
    let (wide, height) = (text.width(skin), toast_height(text.height()));
    let pose = toast_pose(toast.age_ms);
    if pose.alpha <= 0.0 {
        return height;
    }
    let width = full_width(screen, toast_extras(skin, toast), wide);
    let rect = Rect::new((screen - width) / 2.0, top + pose.dy, width, height);
    let warning = toast.kind == ToastKind::Warning;
    draw_piece(
        skin,
        if warning { "toast_warning" } else { "toast" },
        rect,
        pose.alpha,
    );
    let ink = rgb(skin.palette.ink, pose.alpha);
    let text_fill = if warning {
        rgb(skin.palette.cream, pose.alpha)
    } else {
        ink
    };
    let icon_at = Rect::new(rect.x + PAD, rect.y + (height - ICON) / 2.0, ICON, ICON);
    match &toast.icon {
        ToastIcon::Item(id) => {
            if let Some(texture) = skin.items.get(id) {
                draw_icon(texture, icon_at, pose.alpha);
            }
        }
    }
    let mut x = icon_at.x + ICON + 10.0;
    let line = rect.y + (height - text.height()) / 2.0;
    let room = Rect::new(x, line, wide, text.height());
    text.draw(skin, room, Align::Left, (text_fill, ink, 0.0));
    if let Some((amount, earned)) = toast.coins {
        x += wide + 18.0;
        draw_piece(
            skin,
            "coin",
            Rect::new(x, rect.y + (height - COIN) / 2.0, COIN, COIN),
            pose.alpha,
        );
        let sign = coin_sign(earned);
        let size = TEXT_SIZE * 0.9;
        draw_label(
            skin,
            &format!("{sign}{amount}"),
            (x + COIN + 6.0, rect.y + (height - size) / 2.0),
            size,
            text_fill,
            ink,
            0.0,
        );
    }
    height
}

/// Paints the toasts from the top of the screen down, the oldest first.
pub(crate) fn draw_toasts(skin: &ClaySkin, toasts: &Toasts) {
    let mut top = TOP;
    for toast in toasts.iter() {
        top += draw_toast(skin, toast, top) + GAP;
    }
}

#[cfg(test)]
#[path = "toast_draw.test.rs"]
mod tests;
