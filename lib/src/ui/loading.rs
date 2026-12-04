//! The loading screen: the kit's backpack above its progress bar and what is being loaded, over a
//! blurred picture of the world (the kit's brown while that is not loaded).

use macroquad::prelude::*;

use super::draw::{draw_label, draw_piece, rgb, text_width};
use super::skin::ClaySkin;

/// Where the blurred picture of the world lives under `content/`.
pub(crate) const BACKDROP: &str = "content/ui/loading_backdrop.png";

/// What the screen says at each step of the boot, in the order they come.
pub(crate) mod step {
    pub(crate) const START: &str = "Preparando la aventura";
    pub(crate) const INTERFACE: &str = "Cargando la interfaz";
    pub(crate) const ART: &str = "Descargando el arte del mundo";
    pub(crate) const ANIMATIONS: &str = "Despertando al mono y a los animales";
    pub(crate) const LIGHT: &str = "Preparando la luz y las sombras";
    pub(crate) const TERRAIN: &str = "Levantando el terreno";
    pub(crate) const SOUNDS: &str = "Afinando los sonidos";
    pub(crate) const READY: &str = "¡Listo!";
    /// Shown on the web until a tap unlocks the sound.
    pub(crate) const TAP: &str = "Toca para empezar";
}

/// Side of the backpack, in logical pixels.
const BACKPACK: f32 = 96.0;

/// The kit's brown (`--ac-umber`), before the kit is loaded.
const GROUND: [u8; 3] = [0x4b, 0x33, 0x24];

/// Size of the bar, in logical pixels, and the border the fill keeps inside it.
const BAR: (f32, f32) = (220.0, 14.0);
const BAR_INSET: f32 = 3.0;

/// Where the loading screen puts its pieces for a screen `width` by `height`, with the load `share`
/// done (0 to 1): the backpack, the bar, the fill inside it (empty at zero) and the top of the label.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct LoadingLayout {
    pub(super) backpack: Rect,
    pub(super) bar: Rect,
    pub(super) fill: Rect,
    pub(super) label_top: f32,
}

pub(super) fn loading_layout(width: f32, height: f32, share: f32) -> LoadingLayout {
    let block = BACKPACK + 28.0 + BAR.1 + 30.0;
    let top = ((height - block) / 2.0).max(0.0);
    let centre = width / 2.0;
    let backpack = Rect::new(centre - BACKPACK / 2.0, top, BACKPACK, BACKPACK);
    let bar = Rect::new(centre - BAR.0 / 2.0, top + BACKPACK + 28.0, BAR.0, BAR.1);
    let fill = Rect::new(
        bar.x + BAR_INSET,
        bar.y + BAR_INSET,
        (bar.w - 2.0 * BAR_INSET) * share.clamp(0.0, 1.0),
        bar.h - 2.0 * BAR_INSET,
    );
    LoadingLayout {
        backpack,
        bar,
        fill,
        label_top: bar.y + bar.h + 12.0,
    }
}

/// How far the backpack hops at `seconds` into the load: a slow bob.
pub(super) fn backpack_hop(seconds: f64) -> f32 {
    ((seconds * 4.0).sin().abs() as f32) * -8.0
}

/// The loading screen while the game boots. It stays off for a scripted scene, which is captured
/// rather than watched.
#[derive(Clone, Copy)]
pub(crate) struct LoadingScreen<'a> {
    enabled: bool,
    backdrop: Option<&'a Texture2D>,
    skin: Option<&'a ClaySkin>,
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

    /// Shows one frame, `share` of the way done, saying `message`. A browser canvas keeps nothing
    /// between frames, so every frame of a wait has to draw the screen again.
    pub(crate) async fn show(&self, share: f32, message: &str) {
        if self.enabled {
            draw_loading(self.backdrop, self.skin, share, message);
            next_frame().await;
        }
    }

    /// Holds the last frame, saying `message`, until `unlocked` says the browser may play sound
    /// (a tap does it). `unlocked` is asked every frame.
    pub(crate) async fn wait_until(&self, message: &str, unlocked: impl Fn() -> bool) {
        if !self.enabled {
            return;
        }
        while !unlocked() {
            self.show(1.0, message).await;
        }
    }

    /// Runs `work` to its end, drawing the screen once a frame while it is not done.
    pub(crate) async fn during<T>(
        &self,
        share: f32,
        message: &str,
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
            self.show(share, message).await;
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
    let ground = skin.map_or(GROUND, |skin| skin.palette.umber);
    clear_background(rgb(ground, 1.0));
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
    draw_pieces(skin, share, message, 1.0);
}

/// The download screen over the world: the same pieces as the loading screen, `alpha` opaque, on
/// top of the blurred scene instead of the backdrop.
pub(crate) fn draw_veil(skin: &ClaySkin, share: f32, message: &str, alpha: f32) {
    draw_pieces(skin, share, message, alpha);
}

fn draw_pieces(skin: &ClaySkin, share: f32, message: &str, alpha: f32) {
    let layout = loading_layout(screen_width(), screen_height(), share);
    let mut backpack = layout.backpack;
    backpack.y += backpack_hop(get_time());
    draw_piece(skin, "backpack_closed", backpack, alpha);
    draw_piece(skin, "progress", layout.bar, alpha);
    if layout.fill.w > 0.0 {
        draw_piece(skin, "progress_fill", layout.fill, alpha);
    }
    let size = 22.0;
    let width = text_width(skin, message, size);
    draw_label(
        skin,
        message,
        ((screen_width() - width) / 2.0, layout.label_top),
        size,
        rgb(skin.palette.cream, alpha),
        rgb(skin.palette.ink, alpha),
        2.5,
    );
}

#[cfg(test)]
#[path = "loading.test.rs"]
mod tests;
