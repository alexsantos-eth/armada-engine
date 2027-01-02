/// What this process runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// The game as it is presented: the stats stay hidden until `H` shows them.
    Plain,
    /// The world editor over one flat chunk.
    Maker,
    /// A scripted run over the world a scene file describes, with no input of its own.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code, reason = "native only"))]
    Script,
    /// The space-exploration minigame, which hands over to the plain game when the ship lands.
    Space,
}

impl Route {
    /// Whether the player can show or hide the stats with the `H` key.
    pub(crate) fn toggles_overlay(self) -> bool {
        matches!(self, Self::Plain)
    }

    /// Whether this route loads and writes the player's save.
    pub(crate) fn keeps_the_save(self) -> bool {
        matches!(self, Self::Plain)
    }

    /// Whether this route starts in space and lands in the plain game.
    pub(crate) fn starts_in_space(self) -> bool {
        matches!(self, Self::Space)
    }

    /// Whether this route edits one chunk by hand instead of streaming the world.
    pub(crate) fn edits_the_world(self) -> bool {
        matches!(self, Self::Maker)
    }
}

/// The argument that opens the editor on a native build.
#[cfg(any(not(target_arch = "wasm32"), test))]
const MAKER_FLAG: &str = "--maker";
/// The argument that opens the space minigame on a native build.
#[cfg(any(not(target_arch = "wasm32"), test))]
const SPACE_FLAG: &str = "--space";
/// The argument that runs a scene file; the scene itself is read by `testbed::scene_path`.
#[cfg(any(not(target_arch = "wasm32"), test))]
const SCENE_FLAG: &str = "--scene";

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_route_path(output_ptr: *mut u8, output_capacity: usize) -> isize;
    fn iso_open_maker();
}

/// The path the browser serves the page at, or `None` when it cannot be read.
#[cfg(target_arch = "wasm32")]
fn browser_path() -> Option<String> {
    const OUTPUT_CAPACITY: usize = 4 * 1024;
    let mut output = Vec::with_capacity(OUTPUT_CAPACITY);
    let length = unsafe { iso_route_path(output.as_mut_ptr(), OUTPUT_CAPACITY) };
    if length < 0 || length as usize > OUTPUT_CAPACITY {
        return None;
    }
    unsafe {
        output.set_len(length as usize);
    }
    String::from_utf8(output).ok()
}

/// The route rule: `/maker` is the editor, `/space` the space minigame, optionally with a trailing slash.
#[cfg(any(target_arch = "wasm32", test))]
fn route_for_path(path: &str) -> Route {
    match path.trim_end_matches('/') {
        "/maker" => Route::Maker,
        "/space" => Route::Space,
        _ => Route::Plain,
    }
}

/// The route a native run takes: the game as it is presented, unless its arguments ask for the editor.
#[cfg(any(not(target_arch = "wasm32"), test))]
fn native_route<'a>(arguments: impl Iterator<Item = &'a String>) -> Route {
    let mut route = Route::Plain;
    for argument in arguments {
        if argument == MAKER_FLAG {
            route = Route::Maker;
        }
        if argument == SPACE_FLAG {
            route = Route::Space;
        }
        if argument == SCENE_FLAG || argument.starts_with(&format!("{SCENE_FLAG}=")) {
            route = Route::Script;
        }
    }
    route
}

/// The route this process runs: the page's path on the web, the arguments natively.
pub(crate) fn current() -> Route {
    #[cfg(target_arch = "wasm32")]
    {
        browser_path().map_or(Route::Plain, |path| route_for_path(&path))
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        native_route(std::env::args().collect::<Vec<String>>().iter())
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
                .arg(MAKER_FLAG)
                .spawn()
                .is_ok()
        {
            std::process::exit(0);
        }
    }
}

#[cfg(test)]
#[path = "route.test.rs"]
mod tests;
