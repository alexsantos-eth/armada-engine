use macroquad::math::Rect;

/// A health bar's width and height, in screen pixels.
const BAR: (f32, f32) = (46.0, 8.0);
/// The gap between a figure's head and its bar.
const HEAD_GAP: f32 = 8.0;
/// The experience bar's height, its gap to the top of the screen and to its sides.
const XP_HEIGHT: f32 = 9.0;
const XP_MARGIN: (f32, f32) = (18.0, 5.0);
/// The most the experience bar widens on a big screen.
const XP_WIDEST: f32 = 560.0;

/// The thin bar over a hurt figure.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Bar {
    /// The middle of the figure's head, in screen pixels.
    pub(crate) head: (f32, f32),
    pub(crate) share: f32,
    /// How wide it is against the player's.
    pub(crate) wide: f32,
}

impl Bar {
    /// Where the bar goes on screen.
    pub(crate) fn rect(&self) -> Rect {
        let width = BAR.0 * self.wide;
        Rect::new(
            self.head.0 - width / 2.0,
            self.head.1 - HEAD_GAP - BAR.1,
            width,
            BAR.1,
        )
    }
}

/// Where the experience bar goes: thin, along the top edge of the screen and out of the world's way.
pub(crate) fn xp_rect(width: f32) -> Rect {
    let wide = (width - 2.0 * XP_MARGIN.0).clamp(60.0, XP_WIDEST);
    Rect::new((width - wide) / 2.0, XP_MARGIN.1, wide, XP_HEIGHT)
}

#[cfg(test)]
#[path = "bars.test.rs"]
mod tests;
