//! The loading screen: what is being loaded above the kit's progress bar, at the bottom, over the
//! planet picture (the kit's brown while that is not loaded).

use iso::i18n::tr;
use macroquad::prelude::*;

use super::draw::{draw_label, draw_piece, fit_size, rgb, sunk, text_width};
use super::skin::ClaySkin;

/// Where the planet pictures live under `content/`: one drawn for a wide screen, one for a tall one.
const BACKDROP_LANDSCAPE: &str = "content/ui/loading_backdrop_landscape.png";
const BACKDROP_PORTRAIT: &str = "content/ui/loading_backdrop_portrait.png";

/// The picture that fits a screen `width` by `height`, so only one of them is downloaded.
pub(crate) fn backdrop_path(width: f32, height: f32) -> &'static str {
    if height > width {
        BACKDROP_PORTRAIT
    } else {
        BACKDROP_LANDSCAPE
    }
}

/// The text key shown on the web until a tap unlocks the sound.
pub(crate) const TAP: &str = "load.tap";

/// How the player chooses to play, once the download is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// The world the game just generated, with the opening shot.
    Survival,
    /// The world editor, at `/maker`.
    Creative,
}

/// The text keys of the two buttons.
const SURVIVAL: &str = "load.mode.survival";
const CREATIVE: &str = "load.mode.creative";

/// The buttons' size, the gap between them and the text size inside.
const BUTTON_WIDTH: f32 = 260.0;
const BUTTON_HEIGHT: f32 = 58.0;
const BUTTON_GAP: f32 = 16.0;
const BUTTON_TEXT: f32 = 22.0;

/// Where the two buttons go: stacked and centred, the last one where the bar was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ModeLayout {
    pub(super) survival: Rect,
    pub(super) creative: Rect,
}

pub(super) fn mode_layout(width: f32, height: f32) -> ModeLayout {
    let button_width = BUTTON_WIDTH.min((width - 2.0 * PAD_SIDE).max(40.0));
    let x = (width - button_width) / 2.0;
    let creative_y = height - PAD_BOTTOM - BUTTON_HEIGHT;
    ModeLayout {
        survival: Rect::new(
            x,
            creative_y - BUTTON_GAP - BUTTON_HEIGHT,
            button_width,
            BUTTON_HEIGHT,
        ),
        creative: Rect::new(x, creative_y, button_width, BUTTON_HEIGHT),
    }
}

/// The mode whose button holds the point `(x, y)`, if any.
pub(super) fn mode_at(layout: &ModeLayout, x: f32, y: f32) -> Option<Mode> {
    let point = vec2(x, y);
    if layout.survival.contains(point) {
        Some(Mode::Survival)
    } else if layout.creative.contains(point) {
        Some(Mode::Creative)
    } else {
        None
    }
}

/// How many lines the screen says while it loads (`load.line.00` and on): one after another, in a
/// fixed scrambled order, so the text never sits still however slow the download is.
const MESSAGES: usize = 36;

fn line_key(index: usize) -> String {
    format!("load.line.{index:02}")
}

/// Seconds each message stays up.
const MESSAGE_SECONDS: f64 = 4.0;

/// The message up at `seconds` into the load. It walks the list by a stride that shares no factor
/// with its length, so it visits every line before it repeats one but never reads in order.
pub(super) fn message_at(seconds: f64) -> String {
    const STRIDE: usize = 7;
    let turn = (seconds.max(0.0) / MESSAGE_SECONDS) as usize;
    tr(&line_key((turn * STRIDE) % MESSAGES))
}

/// The dark purple of the planet pictures: what shows behind and before them.
const GROUND: [u8; 3] = [0x17, 0x0c, 0x34];

/// How long one beat of the "tap to start" pulse takes, and how much bigger the text gets at its peak.
const PULSE_SECONDS: f64 = 1.1;
const PULSE_GROWTH: f32 = 0.12;

/// The size of the message at `seconds`: steady, except for the tap prompt, which swells and settles
/// in a loop (size only, never opacity) to say that something is waiting for the player.
pub(super) fn message_size(message: &str, seconds: f64) -> f32 {
    if message != tr(TAP) {
        return MESSAGE_SIZE;
    }
    let beat = (seconds.max(0.0) / PULSE_SECONDS).fract() as f32;
    let swell = 0.5 - 0.5 * (beat * std::f32::consts::TAU).cos();
    MESSAGE_SIZE * (1.0 + PULSE_GROWTH * swell)
}

/// Size of the bar, in logical pixels, and the border the fill keeps inside it.
const BAR_HEIGHT: f32 = 14.0;
const BAR_WIDTH: f32 = 260.0;
const BAR_INSET: f32 = 3.0;

/// The gap the message and the bar keep from the sides and the bottom of the screen.
const PAD_SIDE: f32 = 28.0;
const PAD_BOTTOM: f32 = 40.0;

/// The message: its size, the widest it grows before it wraps and the gap above the bar.
const MESSAGE_SIZE: f32 = 17.0;
const MESSAGE_WIDTH: f32 = 440.0;
const MESSAGE_GAP: f32 = 14.0;

/// Where the loading screen puts its pieces for a screen `width` by `height`, with the load `share`
/// done (0 to 1): the bar and the fill inside it (empty at zero) at the bottom, and
/// the column the message wraps into, which ends `message_bottom` above the bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct LoadingLayout {
    pub(super) bar: Rect,
    pub(super) fill: Rect,
    pub(super) message_width: f32,
    pub(super) message_bottom: f32,
}

pub(super) fn loading_layout(width: f32, height: f32, share: f32) -> LoadingLayout {
    let centre = width / 2.0;
    let bar_width = BAR_WIDTH.min((width - 2.0 * PAD_SIDE).max(40.0));
    let bar = Rect::new(
        centre - bar_width / 2.0,
        height - PAD_BOTTOM - BAR_HEIGHT,
        bar_width,
        BAR_HEIGHT,
    );
    let fill = Rect::new(
        bar.x + BAR_INSET,
        bar.y + BAR_INSET,
        (bar.w - 2.0 * BAR_INSET) * share.clamp(0.0, 1.0),
        bar.h - 2.0 * BAR_INSET,
    );
    LoadingLayout {
        bar,
        fill,
        message_width: MESSAGE_WIDTH.min((width - 2.0 * PAD_SIDE).max(40.0)),
        message_bottom: bar.y - MESSAGE_GAP,
    }
}

/// Breaks `text` into lines no wider than `max_width` by `measure`, at spaces; a word wider than
/// the column stands alone on its line.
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

/// How much of the bar is filled after a frame of `dt` seconds, given the `real` share of the load
/// and the `shown` one: it runs to the real share, and between steps it keeps creeping towards the
/// top without ever reaching it, so the bar never sits still. Only a finished load fills it.
pub(super) fn advance_share(shown: f32, real: f32, dt: f32) -> f32 {
    const CAP: f32 = 0.97;
    const CHASE: f32 = 6.0;
    const CREEP: f32 = 0.08;
    let real = real.clamp(0.0, 1.0);
    let cap = if real >= 1.0 { 1.0 } else { CAP };
    let chase = (real - shown).max(0.0) * (1.0 - (-CHASE * dt).exp());
    let creep = (cap - shown).max(0.0) * (1.0 - (-CREEP * dt).exp());
    (shown + chase + creep).min(cap)
}

/// The loading screen while the game boots. It stays off for a scripted scene, which is captured
/// rather than watched.
#[derive(Clone, Copy)]
pub(crate) struct LoadingScreen<'a> {
    enabled: bool,
    backdrop: Option<&'a Texture2D>,
    skin: Option<&'a ClaySkin>,
}

thread_local! {
    /// The share of the bar drawn last frame; a browser canvas keeps nothing, and the bar eases
    /// from here.
    static SHOWN: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

impl<'a> LoadingScreen<'a> {
    pub(crate) fn new(
        enabled: bool,
        backdrop: Option<&'a Texture2D>,
        skin: Option<&'a ClaySkin>,
    ) -> Self {
        Self {
            enabled,
            backdrop,
            skin,
        }
    }

    /// Shows one frame with the load `share` done, under the message of the moment. A browser
    /// canvas keeps nothing between frames, so every frame of a wait has to draw the screen again.
    pub(crate) async fn show(&self, share: f32) {
        if self.enabled {
            let shown = advance_share(SHOWN.get(), share, get_frame_time());
            SHOWN.set(shown);
            draw_loading(self.backdrop, self.skin, shown, &message_at(get_time()));
            next_frame().await;
        }
    }

    /// Holds the last frame, saying `message`, until `ready` says the game may go on (a tap that
    /// lets the browser play sound). `ready` is asked every frame.
    pub(crate) async fn wait_until(&self, message_key: &str, ready: impl Fn() -> bool) {
        if !self.enabled {
            return;
        }
        while !ready() {
            draw_loading(self.backdrop, self.skin, 1.0, &tr(message_key));
            next_frame().await;
        }
    }

    /// Holds the bare picture until `ready` says so: the tap that chose a mode already counted.
    pub(crate) async fn wait_quietly(&self, ready: impl Fn() -> bool) {
        if !self.enabled {
            return;
        }
        while !ready() {
            draw_loading(self.backdrop, self.skin, 1.0, "");
            next_frame().await;
        }
    }

    /// Holds the last frame with the two mode buttons over it until the player presses one, and
    /// says which. A press counts when it lets go over the button it began on.
    pub(crate) async fn choose_mode(&self) -> Mode {
        if !self.enabled {
            return Mode::Survival;
        }
        let mut began: Option<Mode> = None;
        loop {
            draw_loading(self.backdrop, self.skin, 1.0, "");
            if let Some(skin) = self.skin {
                draw_modes(skin);
            }
            let layout = mode_layout(screen_width(), screen_height());
            if let Some((x, y)) = pressed_point() {
                began = mode_at(&layout, x, y);
            } else if let Some((x, y)) = released_point() {
                let released = mode_at(&layout, x, y);
                if released.is_some() && released == began {
                    return released.unwrap_or(Mode::Survival);
                }
                began = None;
            }
            next_frame().await;
        }
    }

    /// Runs `work` to its end, drawing the screen once a frame while it is not done.
    pub(crate) async fn during<T>(
        &self,
        share: f32,
        work: impl std::future::Future<Output = T>,
    ) -> T {
        if !self.enabled {
            return work.await;
        }
        let mut work = Box::pin(work);
        loop {
            if let std::task::Poll::Ready(done) = futures::poll!(work.as_mut()) {
                return done;
            }
            self.show(share).await;
        }
    }
}

/// The rectangle that covers a `width` by `height` screen with a picture of `aspect` (width over
/// height), centred, cropping what spills over.
pub(super) fn cover_rect(width: f32, height: f32, aspect: f32) -> Rect {
    let (w, h) = if width / height > aspect {
        (width, width / aspect)
    } else {
        (height * aspect, height)
    };
    Rect::new((width - w) / 2.0, (height - h) / 2.0, w, h)
}

/// Paints one frame of the loading screen. With no kit (not loaded yet, or missing) it paints the
/// backdrop or the plain ground, and nothing else.
fn draw_loading(backdrop: Option<&Texture2D>, skin: Option<&ClaySkin>, share: f32, message: &str) {
    clear_background(rgb(GROUND, 1.0));
    if let Some(backdrop) = backdrop {
        let cover = cover_rect(
            screen_width(),
            screen_height(),
            backdrop.width() / backdrop.height(),
        );
        draw_texture_ex(
            backdrop,
            cover.x,
            cover.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(cover.w, cover.h)),
                ..Default::default()
            },
        );
    }
    let Some(skin) = skin else { return };
    if !message.is_empty() {
        draw_pieces(skin, share, message);
    }
}

/// Where a press began this frame: the mouse button or a new touch.
fn pressed_point() -> Option<(f32, f32)> {
    if is_mouse_button_pressed(MouseButton::Left) {
        return Some(mouse_position());
    }
    touches()
        .iter()
        .find(|touch| matches!(touch.phase, TouchPhase::Started))
        .map(|touch| (touch.position.x, touch.position.y))
}

/// Where a press let go this frame.
fn released_point() -> Option<(f32, f32)> {
    if is_mouse_button_released(MouseButton::Left) {
        return Some(mouse_position());
    }
    touches()
        .iter()
        .find(|touch| matches!(touch.phase, TouchPhase::Ended))
        .map(|touch| (touch.position.x, touch.position.y))
}

/// Paints the two mode buttons, each sunk while the pointer is held on it.
fn draw_modes(skin: &ClaySkin) {
    let layout = mode_layout(screen_width(), screen_height());
    for (rect, key, accent) in [
        (layout.survival, SURVIVAL, true),
        (layout.creative, CREATIVE, false),
    ] {
        sunk(rect, true, |held| {
            let piece = match (accent, held) {
                (true, true) => "key_accent_pressed",
                (true, false) => "key_accent",
                (false, true) => "key_pressed",
                (false, false) => "key",
            };
            draw_piece(skin, piece, rect, 1.0);
            let text = tr(key);
            let size = fit_size(skin, &text, BUTTON_TEXT, rect.w - 24.0);
            let width = text_width(skin, &text, size);
            let ink = rgb(skin.palette.ink, 1.0);
            draw_label(
                skin,
                &text,
                (
                    rect.x + (rect.w - width) / 2.0,
                    rect.y + (rect.h - size) / 2.0,
                ),
                size,
                ink,
                ink,
                0.0,
            );
        });
    }
}

/// The mode choice held over the loading screen's picture, as a scripted scene captures it.
pub(crate) fn draw_hold_modes(backdrop: Option<&Texture2D>, skin: &ClaySkin) {
    draw_loading(backdrop, Some(skin), 1.0, "");
    draw_modes(skin);
}

/// Lays the loading screen's `backdrop` (or the plain ground) over whatever is on screen at
/// `alpha`, for the opening shot to fade out of.
pub(crate) fn draw_fade(backdrop: Option<&Texture2D>, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    let Some(backdrop) = backdrop else {
        draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            rgb(GROUND, alpha),
        );
        return;
    };
    let cover = cover_rect(
        screen_width(),
        screen_height(),
        backdrop.width() / backdrop.height(),
    );
    draw_texture_ex(
        backdrop,
        cover.x,
        cover.y,
        Color::new(1.0, 1.0, 1.0, alpha),
        DrawTextureParams {
            dest_size: Some(vec2(cover.w, cover.h)),
            ..Default::default()
        },
    );
}

/// The loading screen held at `share` over its picture, as a scripted scene captures it.
pub(crate) fn draw_hold(backdrop: Option<&Texture2D>, skin: &ClaySkin, share: f32) {
    draw_loading(backdrop, Some(skin), share, &tr(&line_key(9)));
}

fn draw_pieces(skin: &ClaySkin, share: f32, message: &str) {
    let layout = loading_layout(screen_width(), screen_height(), share);
    draw_piece(skin, "progress", layout.bar, 1.0);
    if layout.fill.w > 0.0 {
        draw_piece(skin, "progress_fill", layout.fill, 1.0);
    }
    let size = message_size(message, get_time());
    let lines = wrap_lines(message, layout.message_width, |text| {
        text_width(skin, text, size)
    });
    let line_height = size * 1.3;
    let top = layout.message_bottom - line_height * lines.len() as f32;
    for (index, line) in lines.iter().enumerate() {
        let width = text_width(skin, line, size);
        draw_label(
            skin,
            line,
            (
                (screen_width() - width) / 2.0,
                top + line_height * index as f32,
            ),
            size,
            rgb(skin.palette.cream, 1.0),
            rgb(skin.palette.ink, 1.0),
            2.0,
        );
    }
}

#[cfg(test)]
#[path = "loading.test.rs"]
mod tests;
