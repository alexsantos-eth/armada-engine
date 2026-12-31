use iso::i18n::{tr, tr_with};
use macroquad::prelude::*;

use crate::save::CloudStatus;
use crate::space::PlanetBackdrop;

use super::draw::{draw_label, draw_piece, rgb, sunk, text_width};
use super::skin::ClaySkin;
use super::text::{Align, draw_text_in, wrap_lines};

/// The text key shown on the web until a tap unlocks the sound.
pub(crate) const TAP: &str = "load.tap";

/// How the player chooses to play, once the download is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// The world the game just generated, with the opening shot.
    Survival,
    /// The world editor, at `/maker`.
    Creative,
    /// The account: sign out when linked, the Google dialog when a guest.
    Account,
    /// The disk: the dialog that keeps the save under a Google account.
    Save,
    /// Back to the game, where it was left.
    Continue,
    /// The settings, where the controls are mapped.
    Settings,
}

/// Which buttons the mode choice offers besides the two modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ModeSet {
    /// Whether there is a keyboard to map.
    pub(crate) settings: bool,
    /// The state of the online save, when there is one.
    pub(crate) account: Option<CloudStatus>,
    /// Whether there is a game to go back to.
    pub(crate) resume: bool,
}

impl ModeSet {
    /// The buttons for a device with or without a keyboard and an online save in `cloud`.
    pub(crate) fn new(settings: bool, cloud: CloudStatus, resume: bool) -> Self {
        Self {
            settings,
            account: (cloud != CloudStatus::Off).then_some(cloud),
            resume,
        }
    }
}

/// The text keys of the buttons.
const SURVIVAL: &str = "load.mode.survival";
const CREATIVE: &str = "load.mode.creative";
const SETTINGS: &str = "load.mode.settings";
const CONTINUE: &str = "load.mode.continue";

/// The buttons' size, the gap between them and the text size inside.
const BUTTON_WIDTH: f32 = 260.0;
const BUTTON_HEIGHT: f32 = 58.0;
const BUTTON_GAP: f32 = 16.0;
const BUTTON_TEXT: f32 = 22.0;

/// Where the buttons go: stacked and centred, the last one where the bar was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ModeLayout {
    pub(super) survival: Rect,
    pub(super) creative: Rect,
    /// Only where there is a keyboard to map.
    pub(super) settings: Option<Rect>,
    /// Only with a game to go back to: above the other buttons.
    pub(super) resume: Option<Rect>,
    /// Only with an online save: the line that names the account, and its button, at the top.
    pub(super) account: Option<(Rect, Rect)>,
    /// Only as a guest with an online save: the disk beside the account's button.
    pub(super) save: Option<Rect>,
}

pub(super) fn mode_layout(width: f32, height: f32, set: ModeSet) -> ModeLayout {
    let settings = set.settings;
    let button_width = BUTTON_WIDTH.min((width - 2.0 * PAD_SIDE).max(40.0));
    let x = (width - button_width) / 2.0;
    let from_bottom = |place: f32| {
        let y = height - PAD_BOTTOM - BUTTON_HEIGHT - place * (BUTTON_GAP + BUTTON_HEIGHT);
        Rect::new(x, y, button_width, BUTTON_HEIGHT)
    };
    let under = f32::from(u8::from(settings));
    let account = set.account.map(|status| {
        let caption = Rect::new(x, PAD_TOP, button_width, CAPTION_HEIGHT);
        let row = caption.bottom() + 6.0;
        if status == CloudStatus::Anonymous {
            let side = ACCOUNT_HEIGHT;
            let button = Rect::new(x, row, button_width - side - 10.0, side);
            let disk = Rect::new(x + button_width - side, row, side, side);
            (caption, button, Some(disk))
        } else {
            (
                caption,
                Rect::new(x, row, button_width, ACCOUNT_HEIGHT),
                None,
            )
        }
    });
    ModeLayout {
        survival: from_bottom(under + 1.0),
        creative: from_bottom(under),
        settings: settings.then(|| from_bottom(0.0)),
        resume: set.resume.then(|| from_bottom(under + 2.0)),
        account: account.map(|(caption, button, _)| (caption, button)),
        save: account.and_then(|(_, _, disk)| disk),
    }
}

/// The mode whose button holds the point `(x, y)`, if any.
pub(super) fn mode_at(layout: &ModeLayout, x: f32, y: f32) -> Option<Mode> {
    let point = vec2(x, y);
    if layout.resume.is_some_and(|rect| rect.contains(point)) {
        Some(Mode::Continue)
    } else if layout.survival.contains(point) {
        Some(Mode::Survival)
    } else if layout.creative.contains(point) {
        Some(Mode::Creative)
    } else if layout
        .account
        .is_some_and(|(_, button)| button.contains(point))
    {
        Some(Mode::Account)
    } else if layout.save.is_some_and(|rect| rect.contains(point)) {
        Some(Mode::Save)
    } else {
        let on = layout.settings.is_some_and(|rect| rect.contains(point));
        on.then_some(Mode::Settings)
    }
}

/// How many lines the screen says while it loads (`load.line.00` and on): one after another.
const MESSAGES: usize = 36;

fn line_key(index: usize) -> String {
    format!("load.line.{index:02}")
}

/// Seconds each message stays up.
const MESSAGE_SECONDS: f64 = 4.0;

/// The message up at `seconds` into the load.
pub(super) fn message_at(seconds: f64) -> String {
    const STRIDE: usize = 7;
    let turn = (seconds.max(0.0) / MESSAGE_SECONDS) as usize;
    tr(&line_key((turn * STRIDE) % MESSAGES))
}

/// The dark purple of the sky: what shows behind the planet and before it loads.
const GROUND: [u8; 3] = [0x17, 0x0c, 0x34];

/// How long one beat of the "tap to start" pulse takes, and how much bigger the text gets at its peak.
const PULSE_SECONDS: f64 = 1.1;
const PULSE_GROWTH: f32 = 0.12;

/// The size of the message at `seconds`: steady, except for the tap prompt, which swells and settles in a loop.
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
const PAD_TOP: f32 = 24.0;
/// The account line's height, its button's height and the size of the letters of both.
const CAPTION_HEIGHT: f32 = 24.0;
const ACCOUNT_HEIGHT: f32 = 48.0;
const CAPTION_TEXT: f32 = 18.0;

/// The message: its size, the widest it grows before it wraps and the gap above the bar.
const MESSAGE_SIZE: f32 = 17.0;
const MESSAGE_WIDTH: f32 = 440.0;
const MESSAGE_GAP: f32 = 14.0;

/// Where the loading screen puts its pieces for a screen `width` by `height`, with the load `share` done.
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

/// How much of the bar is filled after a frame of `dt` seconds, given the `real` share of the load.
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

/// The loading screen while the game boots.
#[derive(Clone, Copy)]
pub(crate) struct LoadingScreen<'a> {
    enabled: bool,
    backdrop: Option<&'a PlanetBackdrop>,
    skin: Option<&'a ClaySkin>,
}

thread_local! {
    /// The share of the bar drawn last frame; a browser canvas keeps nothing, and the bar eases from here.
    static SHOWN: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
}

impl<'a> LoadingScreen<'a> {
    pub(crate) fn new(
        enabled: bool,
        backdrop: Option<&'a PlanetBackdrop>,
        skin: Option<&'a ClaySkin>,
    ) -> Self {
        Self {
            enabled,
            backdrop,
            skin,
        }
    }

    /// Shows one frame with the load `share` done, under the message of the moment.
    pub(crate) async fn show(&self, share: f32) {
        if self.enabled {
            let shown = advance_share(SHOWN.get(), share, get_frame_time());
            SHOWN.set(shown);
            draw_loading(self.backdrop, self.skin, shown, &message_at(get_time()));
            next_frame().await;
        }
    }

    /// Holds the last frame, saying `message`.
    pub(crate) async fn wait_until(&self, message_key: &str, ready: impl Fn() -> bool) {
        if !self.enabled {
            return;
        }
        while !ready() {
            draw_loading(self.backdrop, self.skin, 1.0, &tr(message_key));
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

/// Paints one frame of the loading screen.
fn draw_loading(
    backdrop: Option<&PlanetBackdrop>,
    skin: Option<&ClaySkin>,
    share: f32,
    message: &str,
) {
    clear_background(rgb(GROUND, 1.0));
    if let Some(backdrop) = backdrop {
        backdrop.draw(1.0);
    }
    let Some(skin) = skin else { return };
    draw_pieces(skin, share, message);
}

/// Where a press began this frame: the mouse button or a new touch.
pub(crate) fn pressed_point() -> Option<(f32, f32)> {
    if is_mouse_button_pressed(MouseButton::Left) {
        return Some(mouse_position());
    }
    touches()
        .iter()
        .find(|touch| matches!(touch.phase, TouchPhase::Started))
        .map(|touch| (touch.position.x, touch.position.y))
}

/// Where a press let go this frame.
pub(crate) fn released_point() -> Option<(f32, f32)> {
    if is_mouse_button_released(MouseButton::Left) {
        return Some(mouse_position());
    }
    touches()
        .iter()
        .find(|touch| matches!(touch.phase, TouchPhase::Ended))
        .map(|touch| (touch.position.x, touch.position.y))
}

/// Reads the presses on the mode buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ModePicker {
    began: Option<Mode>,
}

impl ModePicker {
    /// Reads this frame's input for a screen `width` by `height` with the buttons of `set`.
    pub(crate) fn read(&mut self, width: f32, height: f32, set: ModeSet) -> Option<Mode> {
        self.settle(
            &mode_layout(width, height, set),
            pressed_point(),
            released_point(),
        )
    }

    /// The pure rule behind [`ModePicker::read`], given where a press began and let go this frame.
    pub(super) fn settle(
        &mut self,
        layout: &ModeLayout,
        pressed: Option<(f32, f32)>,
        released: Option<(f32, f32)>,
    ) -> Option<Mode> {
        if let Some((x, y)) = pressed {
            self.began = mode_at(layout, x, y);
        } else if let Some((x, y)) = released {
            let chosen = mode_at(layout, x, y).filter(|mode| Some(*mode) == self.began);
            self.began = None;
            return chosen;
        }
        None
    }
}

/// Paints the mode buttons of `set`, each sunk while it is held, and the account's line with its `email`.
pub(crate) fn draw_modes(skin: &ClaySkin, set: ModeSet, email: Option<&str>) {
    let layout = mode_layout(screen_width(), screen_height(), set);
    if let (Some((caption, button)), Some(status)) = (layout.account, set.account) {
        draw_account(skin, status, email, (caption, button));
    }
    if let Some(disk) = layout.save {
        sunk(disk, true, |held| {
            draw_piece(skin, if held { "save_pressed" } else { "save" }, disk, 1.0);
        });
    }
    let resume = layout.resume.map(|rect| (rect, CONTINUE, true));
    let modes = resume.into_iter().chain([
        (layout.survival, SURVIVAL, layout.resume.is_none()),
        (layout.creative, CREATIVE, false),
    ]);
    let settings = layout.settings.map(|rect| (rect, SETTINGS, false));
    for (rect, key, accent) in modes.into_iter().chain(settings) {
        sunk(rect, true, |held| {
            let piece = match (accent, held) {
                (true, true) => "key_accent_pressed",
                (true, false) => "key_accent",
                (false, true) => "key_pressed",
                (false, false) => "key",
            };
            draw_piece(skin, piece, rect, 1.0);
            let text = tr(key);
            let ink = rgb(skin.palette.ink, 1.0);
            let room = Rect::new(rect.x + 12.0, rect.y + 6.0, rect.w - 24.0, rect.h - 12.0);
            draw_text_in(
                skin,
                (&text, BUTTON_TEXT),
                room,
                Align::Middle,
                (ink, ink, 0.0),
            );
        });
    }
}

/// Paints the account's line and its button: sign out when linked, sign in with Google when a guest.
fn draw_account(
    skin: &ClaySkin,
    status: CloudStatus,
    email: Option<&str>,
    (caption, button): (Rect, Rect),
) {
    let line = match (status, email) {
        (CloudStatus::Linked, Some(email)) => tr_with("account.signed", &[("email", email)]),
        (CloudStatus::Linked, None) => tr("account.linked"),
        _ => tr("account.guest"),
    };
    let width = text_width(skin, &line, CAPTION_TEXT);
    draw_label(
        skin,
        &line,
        (
            caption.x + (caption.w - width) / 2.0,
            caption.y + (caption.h - CAPTION_TEXT) / 2.0,
        ),
        CAPTION_TEXT,
        rgb(skin.palette.cream, 1.0),
        rgb(skin.palette.ink, 1.0),
        2.0,
    );
    let key = if status == CloudStatus::Linked {
        "account.out"
    } else {
        "account.guest_button"
    };
    sunk(button, true, |held| {
        let piece = if held { "key_pressed" } else { "key" };
        draw_piece(skin, piece, button, 1.0);
        let ink = rgb(skin.palette.ink, 1.0);
        let room = Rect::new(
            button.x + 12.0,
            button.y + 4.0,
            button.w - 24.0,
            button.h - 8.0,
        );
        draw_text_in(
            skin,
            (&tr(key), BUTTON_TEXT),
            room,
            Align::Middle,
            (ink, ink, 0.0),
        );
    });
}

/// Lays the loading screen's `backdrop` (or the plain ground) over whatever is on screen at `alpha`.
pub(crate) fn draw_fade(backdrop: Option<&PlanetBackdrop>, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    match backdrop {
        Some(backdrop) => backdrop.draw(alpha),
        None => draw_rectangle(
            0.0,
            0.0,
            screen_width(),
            screen_height(),
            rgb(GROUND, alpha),
        ),
    }
}

/// The loading screen held at `share` over its picture, as a scripted scene captures it.
pub(crate) fn draw_hold(backdrop: Option<&PlanetBackdrop>, skin: &ClaySkin, share: f32) {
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
