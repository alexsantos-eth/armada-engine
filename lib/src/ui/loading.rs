//! The loading screen: the kit's backpack above its progress bar, on the kit's brown.

use macroquad::prelude::*;

use super::draw::{draw_label, draw_piece, rgb, text_width};
use super::skin::ClaySkin;

/// The words under the bar.
const LABEL: &str = "Cargando";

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
    skin: Option<&'a ClaySkin>,
}

impl<'a> LoadingScreen<'a> {
    pub(crate) fn new(enabled: bool, skin: Option<&'a ClaySkin>) -> Self {
        Self { enabled, skin }
    }

    /// Shows one frame, `share` of the way done. A browser canvas keeps nothing between frames, so
    /// every frame of a wait has to draw the screen again.
    pub(crate) async fn show(&self, share: f32) {
        if self.enabled {
            draw_loading(self.skin, share);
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

/// Paints one frame of the loading screen. With no kit (not loaded yet, or missing) it paints the
/// plain ground.
fn draw_loading(skin: Option<&ClaySkin>, share: f32) {
    let ground = skin.map_or(GROUND, |skin| skin.palette.umber);
    clear_background(rgb(ground, 1.0));
    let Some(skin) = skin else { return };
    let layout = loading_layout(screen_width(), screen_height(), share);
    let mut backpack = layout.backpack;
    backpack.y += backpack_hop(get_time());
    draw_piece(skin, "backpack_closed", backpack, 1.0);
    draw_piece(skin, "progress", layout.bar, 1.0);
    if layout.fill.w > 0.0 {
        draw_piece(skin, "progress_fill", layout.fill, 1.0);
    }
    let size = 22.0;
    let width = text_width(skin, LABEL, size);
    draw_label(
        skin,
        LABEL,
        ((screen_width() - width) / 2.0, layout.label_top),
        size,
        rgb(skin.palette.cream, 1.0),
        rgb(skin.palette.ink, 1.0),
        2.5,
    );
}

#[cfg(test)]
#[path = "loading.test.rs"]
mod tests;
