use macroquad::prelude::{Color, Rect};

use super::draw::{draw_label, text_width};
use super::skin::ClaySkin;

/// The height of a line against the size of its letters.
const LEADING: f32 = 1.08;
/// The share of its size a text may shrink to when its lines do not fit, and the smallest letters there are.
const SHRINKS: f32 = 0.6;
const SMALLEST: f32 = 10.0;
/// The gap between a name and what is told under it.
const PAIR_GAP: f32 = 3.0;

/// A text broken into the lines it is written in, all of one size.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct TextBlock {
    pub(super) lines: Vec<String>,
    pub(super) size: f32,
}

/// Where the lines of a text start: at the left of their room or in the middle of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Align {
    Left,
    Middle,
}

/// Breaks `text` into lines no wider than `max_width` by `measure`, at spaces.
pub(super) fn wrap_lines(text: &str, max_width: f32, measure: impl Fn(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if measure(&format!("{line} {word}")) <= max_width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}

/// Fits `text` in `room` by `measure`: more lines first, and smaller letters only when those do not fit.
fn fitted(
    text: &str,
    size: f32,
    (wide, tall): (f32, f32),
    measure: impl Fn(&str, f32) -> f32,
) -> TextBlock {
    let least = (size * SHRINKS).max(SMALLEST).min(size);
    let mut now = size;
    loop {
        let lines = wrap_lines(text, wide, |line| measure(line, now));
        let fits = lines.iter().all(|line| measure(line, now) <= wide)
            && (lines.len() < 2 || lines.len() as f32 * now * LEADING <= tall);
        if fits || now <= least {
            return TextBlock { lines, size: now };
        }
        now = (now - 1.0).max(least);
    }
}

impl TextBlock {
    /// `text` in letters of `size`, broken into the lines that fit in `room`.
    pub(super) fn fit(skin: &ClaySkin, text: &str, size: f32, room: (f32, f32)) -> Self {
        fitted(text, size, room, |line, size| text_width(skin, line, size))
    }

    /// How tall it is.
    pub(super) fn height(&self) -> f32 {
        let below = self.lines.len().saturating_sub(1) as f32;
        self.size * (1.0 + below * LEADING)
    }

    /// How wide its longest line is.
    pub(super) fn width(&self, skin: &ClaySkin) -> f32 {
        let widths = self
            .lines
            .iter()
            .map(|line| text_width(skin, line, self.size));
        widths.fold(0.0, f32::max)
    }

    /// Writes it from the top of `room`, `stroke` px outlined in `ink`.
    pub(super) fn draw(
        &self,
        skin: &ClaySkin,
        room: Rect,
        align: Align,
        (fill, ink, stroke): (Color, Color, f32),
    ) {
        for (row, line) in self.lines.iter().enumerate() {
            let x = match align {
                Align::Left => room.x,
                Align::Middle => room.x + (room.w - text_width(skin, line, self.size)) / 2.0,
            };
            let top = room.y + row as f32 * self.size * LEADING;
            draw_label(skin, line, (x, top), self.size, fill, ink, stroke);
        }
    }
}

/// Writes `text` in the middle of the height of `room`, in as many lines as it takes.
pub(super) fn draw_text_in(
    skin: &ClaySkin,
    (text, size): (&str, f32),
    room: Rect,
    align: Align,
    tones: (Color, Color, f32),
) {
    let block = TextBlock::fit(skin, text, size, (room.w, room.h));
    let top = room.y + (room.h - block.height()) / 2.0;
    block.draw(skin, Rect { y: top, ..room }, align, tones);
}

/// Writes a name and what is told under it in the middle of the height of `room`, each with its size and tone.
pub(super) fn draw_text_pair(
    skin: &ClaySkin,
    (name, name_size, name_tone): (&str, f32, Color),
    (about, about_size, about_tone): (&str, f32, Color),
    room: Rect,
) {
    if about.is_empty() {
        let tones = (name_tone, name_tone, 0.0);
        return draw_text_in(skin, (name, name_size), room, Align::Left, tones);
    }
    let left = room.h - name_size - PAIR_GAP;
    let about = TextBlock::fit(skin, about, about_size, (room.w, left));
    let left = room.h - about.height() - PAIR_GAP;
    let name = TextBlock::fit(skin, name, name_size, (room.w, left));
    let tall = name.height() + PAIR_GAP + about.height();
    let top = room.y + (room.h - tall) / 2.0;
    let under = top + name.height() + PAIR_GAP;
    let plain = |tone: Color| (tone, tone, 0.0);
    name.draw(skin, Rect { y: top, ..room }, Align::Left, plain(name_tone));
    about.draw(
        skin,
        Rect { y: under, ..room },
        Align::Left,
        plain(about_tone),
    );
}

#[cfg(test)]
#[path = "text.test.rs"]
mod tests;
