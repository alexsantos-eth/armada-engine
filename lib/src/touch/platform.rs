#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_pointer_coarse() -> i32;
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

/// Opens the world editor: the web goes to `/maker`; a native run starts itself again with `--maker` and leaves.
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
