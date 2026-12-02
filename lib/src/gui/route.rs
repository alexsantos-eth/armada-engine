//! Which web route the page is served from, and what that route runs.

/// What this process runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// The game as it is presented: no overlay.
    Plain,
    /// The development surface: the overlay over the streamed world.
    Playground,
    /// The world editor over one flat chunk.
    Maker,
    /// A scripted run over the world a scene file describes, with no input of its own.
    #[cfg_attr(target_arch = "wasm32", allow(dead_code, reason = "native only"))]
    Script,
    /// The space-exploration minigame, which hands over to the plain game when the ship lands.
    Space,
}

impl Route {
    /// Whether this route paints the overlay.
    pub(crate) fn shows_overlay(self) -> bool {
        matches!(self, Self::Playground)
    }

    /// Whether the player can show or hide the overlay with the `H` key.
    pub(crate) fn toggles_overlay(self) -> bool {
        matches!(self, Self::Plain | Self::Playground)
    }

    /// Whether this route loads and writes the player's save.
    pub(crate) fn keeps_the_save(self) -> bool {
        matches!(self, Self::Plain | Self::Playground)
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
/// The argument that runs a native build with the overlay on from the first frame.
#[cfg(any(not(target_arch = "wasm32"), test))]
const PLAYGROUND_FLAG: &str = "--playground";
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

/// The route rule: `/playground` is the development surface, `/maker` the editor, `/space` the
/// space minigame, optionally with a trailing slash; everything else is the plain presentation.
#[cfg(any(target_arch = "wasm32", test))]
fn route_for_path(path: &str) -> Route {
    match path.trim_end_matches('/') {
        "/playground" => Route::Playground,
        "/maker" => Route::Maker,
        "/space" => Route::Space,
        _ => Route::Plain,
    }
}

/// The route a native run takes: the game as it is presented, unless its arguments ask for the
/// editor, for the overlay on from the start, for the space minigame, or for a scripted scene.
#[cfg(any(not(target_arch = "wasm32"), test))]
fn native_route<'a>(arguments: impl Iterator<Item = &'a String>) -> Route {
    let mut route = Route::Plain;
    for argument in arguments {
        if argument == MAKER_FLAG {
            route = Route::Maker;
        }
        if argument == PLAYGROUND_FLAG {
            route = Route::Playground;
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

#[cfg(test)]
#[path = "route.test.rs"]
mod tests;
