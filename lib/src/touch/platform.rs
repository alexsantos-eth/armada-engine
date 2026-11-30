//! The platform hint for touch controls: whether the primary pointer is coarse.

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_pointer_coarse() -> i32;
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

#[cfg(test)]
#[path = "platform.test.rs"]
mod tests;
