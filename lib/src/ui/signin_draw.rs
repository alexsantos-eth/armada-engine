use iso::i18n::tr;
use macroquad::prelude::*;

use super::draw::{draw_piece, rgb, sunk};
use super::loading::{pressed_point, released_point};
use super::skin::ClaySkin;
use super::text::{Align, TextBlock, draw_text_in};

/// The dialog's widest size, its tallest and the room kept at the sides of the screen.
const PANEL_WIDTH: f32 = 440.0;
const PANEL_HEIGHT: f32 = 330.0;
const SIDE: f32 = 20.0;
/// The space inside the panel, the buttons' heights and the gap between them.
const INSET: f32 = 26.0;
const GOOGLE_HEIGHT: f32 = 60.0;
const LATER_HEIGHT: f32 = 48.0;
const GAP: f32 = 12.0;
/// The sizes of the letters of the title, the body and the buttons.
const TITLE: f32 = 30.0;
const BODY: f32 = 19.0;
const BUTTON: f32 = 22.0;

/// What the player picks in the sign-in dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SignInChoice {
    /// Link the save to a Google account.
    Google,
    /// Close the dialog and keep playing.
    Later,
}

/// Where the dialog's parts go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SignInLayout {
    pub(super) panel: Rect,
    pub(super) title: Rect,
    pub(super) body: Rect,
    pub(super) google: Rect,
    pub(super) later: Rect,
}

/// The dialog centred on a screen `width` by `height`, with its two buttons at the foot.
pub(super) fn sign_in_layout(width: f32, height: f32) -> SignInLayout {
    let wide = PANEL_WIDTH.min((width - 2.0 * SIDE).max(80.0));
    let tall = PANEL_HEIGHT.min((height - 2.0 * SIDE).max(80.0));
    let panel = Rect::new((width - wide) / 2.0, (height - tall) / 2.0, wide, tall);
    let inner = Rect::new(
        panel.x + INSET,
        panel.y + INSET,
        panel.w - 2.0 * INSET,
        panel.h - 2.0 * INSET,
    );
    let later = Rect::new(
        inner.x,
        inner.bottom() - LATER_HEIGHT,
        inner.w,
        LATER_HEIGHT,
    );
    let google = Rect::new(
        inner.x,
        later.y - GAP - GOOGLE_HEIGHT,
        inner.w,
        GOOGLE_HEIGHT,
    );
    let title = Rect::new(inner.x, inner.y, inner.w, TITLE * 1.3);
    let body = Rect::new(
        inner.x,
        title.bottom() + GAP,
        inner.w,
        (google.y - GAP - title.bottom() - GAP).max(0.0),
    );
    SignInLayout {
        panel,
        title,
        body,
        google,
        later,
    }
}

/// The button of `layout` that holds the point `(x, y)`, if any.
pub(super) fn sign_in_at(layout: &SignInLayout, x: f32, y: f32) -> Option<SignInChoice> {
    let point = vec2(x, y);
    if layout.google.contains(point) {
        Some(SignInChoice::Google)
    } else if layout.later.contains(point) {
        Some(SignInChoice::Later)
    } else {
        None
    }
}

/// Reads the presses on the dialog's buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct SignInPicker {
    began: Option<SignInChoice>,
}

impl SignInPicker {
    /// Reads this frame's input for a screen `width` by `height`.
    pub(crate) fn read(&mut self, width: f32, height: f32) -> Option<SignInChoice> {
        self.settle(
            &sign_in_layout(width, height),
            pressed_point(),
            released_point(),
        )
    }

    /// The pure rule behind [`SignInPicker::read`]: a button counts when the press began and ended on it.
    pub(super) fn settle(
        &mut self,
        layout: &SignInLayout,
        pressed: Option<(f32, f32)>,
        released: Option<(f32, f32)>,
    ) -> Option<SignInChoice> {
        if let Some((x, y)) = pressed {
            self.began = sign_in_at(layout, x, y);
        } else if let Some((x, y)) = released {
            let chosen = sign_in_at(layout, x, y).filter(|choice| Some(*choice) == self.began);
            self.began = None;
            return chosen;
        }
        None
    }
}

/// Paints the dialog that offers to link the save to a Google account.
pub(crate) fn draw_sign_in(skin: &ClaySkin) {
    let layout = sign_in_layout(screen_width(), screen_height());
    let ink = rgb(skin.palette.ink, 1.0);
    let umber = rgb(skin.palette.umber, 1.0);
    draw_piece(skin, "shop_row", layout.panel, 1.0);
    draw_text_in(
        skin,
        (&tr("signin.title"), TITLE),
        layout.title,
        Align::Middle,
        (ink, ink, 0.0),
    );
    let body = tr("signin.body");
    let text = TextBlock::fit(skin, &body, BODY, (layout.body.w, layout.body.h));
    text.draw(skin, layout.body, Align::Middle, (umber, umber, 0.0));
    let buttons = [
        (layout.google, "signin.google", true),
        (layout.later, "signin.later", false),
    ];
    for (rect, key, accent) in buttons {
        sunk(rect, true, |held| {
            let piece = match (accent, held) {
                (true, true) => "key_accent_pressed",
                (true, false) => "key_accent",
                (false, true) => "key_pressed",
                (false, false) => "key",
            };
            draw_piece(skin, piece, rect, 1.0);
            let room = Rect::new(rect.x + 12.0, rect.y + 6.0, rect.w - 24.0, rect.h - 12.0);
            draw_text_in(
                skin,
                (&tr(key), BUTTON),
                room,
                Align::Middle,
                (ink, ink, 0.0),
            );
        });
    }
}

#[cfg(test)]
#[path = "signin_draw.test.rs"]
mod tests;
