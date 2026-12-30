use macroquad::prelude::*;

use super::draw::{draw_icon, draw_label, rgb, text_width};
use super::skin::ClaySkin;
use crate::combat::Price;

/// The side of an item's icon in a tally.
pub(super) const TALLY_ICON: f32 = 22.0;
/// The size of the letters of a tally.
pub(super) const TALLY_TEXT: f32 = 18.0;
/// The gap between an icon and its numbers, and between one tally and the next.
const ICON_GAP: f32 = 3.0;
pub(super) const TALLY_GAP: f32 = 12.0;

/// How wide an icon and numbers `text` wide are together.
pub(super) fn tally_span(text: f32) -> f32 {
    TALLY_ICON + ICON_GAP + text
}

/// How wide the tally of `price` is.
pub(super) fn tally_width(skin: &ClaySkin, price: &Price) -> f32 {
    tally_span(text_width(skin, &price.tally(), TALLY_TEXT))
}

/// Paints the tally of `price`, the item's icon and «carried/needed» in ink, from `(x, top)`; tells how wide it is.
pub(super) fn draw_tally(skin: &ClaySkin, price: &Price, (x, top): (f32, f32)) -> f32 {
    let ink = rgb(skin.palette.ink, 1.0);
    let text = price.tally();
    if let Some(texture) = skin.items.get(&price.item) {
        draw_icon(texture, Rect::new(x, top, TALLY_ICON, TALLY_ICON), 1.0);
    }
    let at = (x + TALLY_ICON + ICON_GAP, top + 2.0);
    draw_label(skin, &text, at, TALLY_TEXT, ink, ink, 0.0);
    tally_span(text_width(skin, &text, TALLY_TEXT))
}

/// Paints `prices` side by side from `x`, as one line.
pub(super) fn draw_tallies(skin: &ClaySkin, prices: &[Price], (x, top): (f32, f32)) {
    let mut at = x;
    for price in prices {
        at += draw_tally(skin, price, (at, top)) + TALLY_GAP;
    }
}

#[cfg(test)]
#[path = "tally.test.rs"]
mod tests;
