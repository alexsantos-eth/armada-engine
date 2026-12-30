use macroquad::prelude::*;

use super::draw::{draw_icon, draw_piece, rgb, sunk};
use super::skin::ClaySkin;
use super::text::{Align, TextBlock};

/// The note's widest side, the gap it keeps to the screen's edges and the one inside it.
pub(crate) const NOTE_WIDEST: f32 = 420.0;
const MARGIN: f32 = 16.0;
const PAD: f32 = 14.0;
/// The side of its picture, of the button that puts it away and the size of its letters.
const ICON: f32 = 32.0;
const CLOSE: f32 = 34.0;
const TEXT_SIZE: f32 = 19.0;
/// The most lines it takes and what it leaves over and under them.
const LINES: f32 = 2.0;
const AIR: f32 = 24.0;
/// How long it takes to come up, in milliseconds, and from how far below, in pixels.
const RISE_MS: f64 = 320.0;
const RISE_PX: f32 = 90.0;

/// What the guide says now.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GuideChip {
    /// The item whose icon it shows.
    pub(crate) icon: &'static str,
    pub(crate) text: String,
    /// Real milliseconds it has been up.
    pub(crate) age_ms: f64,
    /// Pixels it sits over the foot of the screen, to leave the buttons there free.
    pub(crate) lift: f32,
}

/// The rectangles of the note.
#[derive(Clone, Copy, Debug, PartialEq)]
struct ChipLayout {
    panel: Rect,
    icon: Rect,
    text: Rect,
    close: Rect,
}

/// How far under its place a note `age_ms` old is.
fn rise_of(age_ms: f64) -> f32 {
    let left = 1.0 - (age_ms / RISE_MS).clamp(0.0, 1.0) as f32;
    RISE_PX * left.powi(3)
}

/// What a note spends besides its text.
const fn extras() -> f32 {
    2.0 * PAD + ICON + 10.0 + 10.0 + CLOSE
}

/// The room its text has on a screen `width` wide.
fn text_room(width: f32) -> f32 {
    (width - 2.0 * MARGIN).min(NOTE_WIDEST) - extras()
}

/// The note of a text `wide` by `tall` at the foot of a `width` × `height` screen.
fn chip_layout((width, height): (f32, f32), (wide, tall): (f32, f32)) -> ChipLayout {
    let high = (tall + AIR).max(CLOSE + 14.0);
    let long = wide + extras();
    let panel = Rect::new((width - long) / 2.0, height - MARGIN - high, long, high);
    let middle = |side: f32| panel.y + (high - 3.0 - side) / 2.0;
    let icon = Rect::new(panel.x + PAD, middle(ICON), ICON, ICON);
    let left = icon.right() + 10.0;
    ChipLayout {
        panel,
        icon,
        text: Rect::new(left, middle(tall), wide, tall),
        close: Rect::new(panel.right() - PAD - CLOSE, middle(CLOSE), CLOSE, CLOSE),
    }
}

/// The text of `chip` in its lines, and the rectangles it takes on `screen`.
fn laid_out(skin: &ClaySkin, chip: &GuideChip, screen: (f32, f32)) -> (TextBlock, ChipLayout) {
    let room = (text_room(screen.0), LINES * TEXT_SIZE * 1.15);
    let text = TextBlock::fit(skin, &chip.text, TEXT_SIZE, room);
    let foot = (screen.0, screen.1 - chip.lift);
    let layout = chip_layout(foot, (text.width(skin), text.height()));
    (text, layout)
}

/// Where the button that puts `chip` away is on `screen`, with room for a finger.
pub(crate) fn chip_close(skin: &ClaySkin, chip: &GuideChip, screen: (f32, f32)) -> Rect {
    let close = laid_out(skin, chip, screen).1.close;
    Rect::new(close.x - 6.0, close.y - 6.0, close.w + 12.0, close.h + 12.0)
}

/// Paints `chip` at the foot of the screen.
pub(crate) fn draw_guide(skin: &ClaySkin, chip: &GuideChip) {
    let (text, layout) = laid_out(skin, chip, (screen_width(), screen_height()));
    let ink = rgb(skin.palette.ink, 1.0);
    let down = rise_of(chip.age_ms);
    let lowered = |rect: Rect| Rect {
        y: rect.y + down,
        ..rect
    };
    draw_piece(skin, "toast", lowered(layout.panel), 1.0);
    if let Some(texture) = skin.items.get(chip.icon) {
        draw_icon(texture, lowered(layout.icon), 1.0);
    }
    let at = lowered(layout.text);
    text.draw(skin, at, Align::Left, (ink, ink, 0.0));
    sunk(lowered(layout.close), true, |_| {
        let close = lowered(layout.close);
        draw_piece(skin, "close", close, 1.0);
    });
}

#[cfg(test)]
#[path = "guide_draw.test.rs"]
mod tests;
