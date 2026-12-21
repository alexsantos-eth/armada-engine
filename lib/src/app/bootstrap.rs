//! The app's composition root: the window the game opens in and the boot call handed to Macroquad.

use macroquad::prelude::*;

use crate::game::{Game, config::GAME_TITLE};
use crate::gui::Route;
use crate::loops;
use crate::space::SpaceExit;

/// The window a run with no scene opens in, in pixels.
const DEFAULT_WINDOW: (i32, i32) = (960, 600);

/// The window a scene asks for, in pixels, or the default when it asks for none.
fn window_size(asked: Option<[u32; 2]>) -> (i32, i32) {
    let Some([width, height]) = asked else {
        return DEFAULT_WINDOW;
    };
    match (i32::try_from(width), i32::try_from(height)) {
        (Ok(width), Ok(height)) if width > 0 && height > 0 => (width, height),
        _ => DEFAULT_WINDOW,
    }
}

/// The window the game opens in: titled after the game, 960×600 unless a scene asks for another
/// size.
pub(crate) fn window_conf() -> Conf {
    let asked = crate::testbed::scene_path()
        .and_then(|path| crate::testbed::load_scene(&path).ok())
        .and_then(|scene| scene.window);
    let (window_width, window_height) = window_size(asked);
    Conf {
        window_title: GAME_TITLE.to_owned(),
        window_width,
        window_height,
        icon: None,
        ..Default::default()
    }
}

/// The route and world seed the game boots with once the space minigame ends: landing opens the
/// plain game on the world of the planet.
fn after_space(exit: SpaceExit) -> (Route, Option<u64>) {
    match exit {
        SpaceExit::Land { world_seed } => (Route::Plain, Some(world_seed)),
    }
}

/// Boots the game (artwork, world, save) and runs the frame loop until exit. On the space route the
/// minigame runs first, and the game starts when the ship lands.
pub(crate) async fn run() {
    let scene = match crate::testbed::scene_path() {
        Some(path) => match crate::testbed::load_scene(&path) {
            Ok(scene) => Some((path, scene)),
            Err(reason) => {
                eprintln!("error: {reason}");
                return;
            }
        },
        None => None,
    };
    run_scene(scene).await;
}

/// Boots the game on `scene` (the file it came from and what it says), or plainly without one, and
/// runs until exit.
pub(crate) async fn run_scene(scene: Option<(std::path::PathBuf, iso::testbed::Scene)>) {
    super::init_language();
    let mut route = if scene.is_some() {
        Route::Script
    } else {
        crate::gui::current()
    };
    let mut landed = None;
    let mut resumed = None;
    match scene.as_ref().and_then(|(path, scene)| {
        scene
            .space
            .as_ref()
            .map(|setup| (scene, setup, crate::testbed::out_dir(path, &scene.out)))
    }) {
        Some((scene, setup, out)) => {
            let Some((exit, script)) = loops::run_space_scripted(scene, setup, out).await else {
                return;
            };
            (route, landed) = after_space(exit);
            resumed = Some(script);
        }
        None if route.starts_in_space() => {
            let Some(exit) = loops::run_space().await else {
                return;
            };
            (route, landed) = after_space(exit);
        }
        None => {}
    }
    if let Some(lang) = scene
        .as_ref()
        .and_then(|(_, scene)| scene.language.as_deref())
        .and_then(iso::i18n::Lang::from_tag)
    {
        iso::i18n::set_language(lang);
    }
    let mut game = Game::new(route, scene.as_ref().map(|(_, scene)| scene), landed).await;
    if let Some((path, scene)) = &scene {
        match resumed {
            Some(script) => crate::testbed::begin_with(&mut game, scene, script),
            None => {
                let out = crate::testbed::out_dir(path, &scene.out);
                crate::testbed::begin(&mut game, scene, out);
            }
        }
    }
    // The editor can ask for the world of a seed, to play or to edit: it boots on that seed, like
    // after landing.
    while let Some(start) = loops::run(game, route).await {
        route = if start.edit {
            Route::Maker
        } else {
            Route::Plain
        };
        game = Game::new(route, None, Some(start.seed)).await;
    }
}

#[cfg(test)]
#[path = "bootstrap.test.rs"]
mod tests;
