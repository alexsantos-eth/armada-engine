//! The loading screen of the web page, which the page itself draws.

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_boot_done();
}

/// Tells the page the first frame is drawn, so it can take its loading screen away. Native has no
/// such screen.
pub(crate) fn hide() {
    #[cfg(target_arch = "wasm32")]
    unsafe {
        iso_boot_done();
    }
}
