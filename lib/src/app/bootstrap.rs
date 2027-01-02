use macroquad::prelude::*;

use crate::game::{Game, config::GAME_TITLE};
use crate::gui::Route;
use crate::loops;
use crate::space::SpaceExit;
use crate::testbed::SceneFile;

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

/// The window the game opens in: titled after the game, 960×600 unless a scene asks for another size.
pub(crate) fn window_conf() -> Conf {
    let asked = SceneFile::from_args().ok().flatten();
    let asked = asked.and_then(|file| file.scene.window);
    let (window_width, window_height) = window_size(asked);
    Conf {
        window_title: GAME_TITLE.to_owned(),
        window_width,
        window_height,
        icon: None,
        ..Default::default()
    }
}

/// The route and world seed the game boots with once the space minigame ends.
fn after_space(exit: SpaceExit) -> (Route, Option<u64>) {
    match exit {
        SpaceExit::Land { world_seed } => (Route::Plain, Some(world_seed)),
    }
}

/// Boots the game (artwork, world, save) and runs the frame loop until exit.
pub(crate) async fn run() {
    match SceneFile::from_args() {
        Ok(file) => run_scene(file).await,
        Err(reason) => eprintln!("error: {reason}"),
    }
}

/// Boots the game on the scene of `file`, or plainly without one.
pub(crate) async fn run_scene(file: Option<SceneFile>) {
    let scene = file.as_ref().map(|file| &file.scene);
    super::init_language();
    if scene.is_none() {
        crate::controls::load();
    }
    let mut route = if scene.is_some() {
        Route::Script
    } else {
        crate::gui::current()
    };
    let mut landed = None;
    let mut resumed = None;
    let flight = file
        .as_ref()
        .and_then(|file| Some((file, file.scene.extras.space.as_ref()?)));
    match flight {
        Some((file, setup)) => {
            let Some((exit, script)) = loops::run_space_scripted(file, setup).await else {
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
        .and_then(|scene| scene.extras.language.as_deref())
        .and_then(iso::i18n::Lang::from_tag)
    {
        iso::i18n::set_language(lang);
    }
    let mut game = Game::new(route, scene, landed).await;
    if let Some(file) = &file {
        match resumed {
            Some(script) => crate::testbed::begin_with(&mut game, &file.scene, script),
            None => crate::testbed::begin(&mut game, file),
        }
    }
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
