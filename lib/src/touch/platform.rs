//! The platform hint for touch controls: whether the primary pointer is coarse.

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_pointer_coarse() -> i32;
    fn iso_audio_unlocked() -> i32;
    fn iso_loading_done();
    fn iso_intro_finished() -> i32;
    fn iso_intro_start();
    fn iso_intro_reveal();
    fn iso_intro_ready() -> i32;
}

/// Whether the platform's primary pointer is coarse (touch-first device).
pub(crate) fn coarse_pointer() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_pointer_coarse() != 0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        false
    }
}

/// Whether the browser lets the game make sound yet. A phone keeps audio silent until a tap, so
/// the loading screen waits for one. Always true off the web.
pub(crate) fn audio_unlocked() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_audio_unlocked() != 0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

/// Has the page start downloading the intro video, so it comes down with the rest of the game.
/// Nothing to do off the web.
pub(crate) fn intro_start() {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_intro_start() }
    }
}

/// Whether the intro video has finished downloading (or will never come). Always true off the web.
pub(crate) fn intro_ready() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_intro_ready() != 0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

/// Tells the page the world is on screen, so the intro video's last frame fades into it. Only the
/// first call does anything; nothing at all off the web.
pub(crate) fn reveal_intro() {
    #[cfg(target_arch = "wasm32")]
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static REVEALED: AtomicBool = AtomicBool::new(false);
        if !REVEALED.swap(true, Ordering::Relaxed) {
            unsafe { iso_intro_reveal() }
        }
    }
}

/// Tells the page the download is done, so it can play the intro video (with sound, once). Nothing
/// to do off the web.
pub(crate) fn loading_done() {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_loading_done() }
    }
}

/// Whether the intro video is over (or never played). The loading screen holds the game until it
/// is. Always true off the web.
pub(crate) fn intro_finished() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_intro_finished() != 0 }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        true
    }
}

#[cfg(test)]
#[path = "platform.test.rs"]
mod tests;
