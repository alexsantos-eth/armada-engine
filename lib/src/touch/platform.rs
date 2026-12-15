//! The platform hint for touch controls: whether the primary pointer is coarse.

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_pointer_coarse() -> i32;
    fn iso_audio_unlocked() -> i32;
    fn iso_loading_done();
    fn iso_open_maker();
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

/// Tells the page the download is done, so it starts counting taps for "Toca para empezar". Nothing
/// to do off the web.
pub(crate) fn loading_done() {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_loading_done() }
    }
}

/// Opens the world editor: the web goes to `/maker`; a native run starts itself again with
/// `--maker` and leaves. Returns only if that could not be done.
pub(crate) fn open_maker() {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_open_maker() }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Ok(exe) = std::env::current_exe()
            && std::process::Command::new(exe)
                .arg("--maker")
                .spawn()
                .is_ok()
        {
            std::process::exit(0);
        }
    }
}

#[cfg(test)]
#[path = "platform.test.rs"]
mod tests;
