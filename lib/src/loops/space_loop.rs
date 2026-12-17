//! The space frame loop: steps the flight and paints it until the ship lands.
//!
//! It is window and GPU glue (the flight rules are `iso::space`, the per-frame work
//! `SpaceSession`); only its draw-call budget is unit-tested, the flight is checked by flying it.

use macroquad::prelude::*;

use std::path::PathBuf;

use iso::testbed::{Scene, SceneSpace};

use crate::game::config::WORLD_SEED;
use crate::loops::clock::{FrameClock, frame_timestamp_seconds};
use crate::space::{BASE_INDICES, BASE_VERTICES, SpaceExit, SpaceSession};
use crate::testbed::{ScriptRun, Turn, advance_space, begin_space, write_run_shots};

/// The vertices a draw call holds while in space: the meshes are chunked to fit.
const DRAW_VERTICES: usize = 6000;
/// The indices a draw call holds while in space.
const DRAW_INDICES: usize = 18000;
/// The draw-call capacity the game keeps (the loading planet's chunks need it), restored when the
/// flight ends.
const DEFAULT_DRAW_VERTICES: usize = BASE_VERTICES;
const DEFAULT_DRAW_INDICES: usize = BASE_INDICES;

/// Flies until the ship lands, and says where; `None` when the session could not start.
pub(crate) async fn run() -> Option<SpaceExit> {
    gl_set_drawcall_buffer_capacity(DRAW_VERTICES, DRAW_INDICES);
    let exit = fly().await;
    gl_set_drawcall_buffer_capacity(DEFAULT_DRAW_VERTICES, DEFAULT_DRAW_INDICES);
    exit
}

/// Flies the scene's scripted flight; when the script lands the ship, the exit comes with the run
/// to carry on in the world. `None` when the script ended in space or the session could not start.
pub(crate) async fn run_scripted(
    scene: &Scene,
    setup: &SceneSpace,
    out: PathBuf,
) -> Option<(SpaceExit, ScriptRun)> {
    gl_set_drawcall_buffer_capacity(DRAW_VERTICES, DRAW_INDICES);
    let result = fly_scripted(scene, setup, out).await;
    gl_set_drawcall_buffer_capacity(DEFAULT_DRAW_VERTICES, DEFAULT_DRAW_INDICES);
    result
}

async fn fly_scripted(
    scene: &Scene,
    setup: &SceneSpace,
    out: PathBuf,
) -> Option<(SpaceExit, ScriptRun)> {
    let mut session = match SpaceSession::load(scene.seed.unwrap_or(WORLD_SEED)).await {
        Ok(session) => session,
        Err(reason) => {
            eprintln!("error: {reason}");
            return None;
        }
    };
    let mut run = begin_space(&mut session, scene, setup, out);
    loop {
        match advance_space(&mut session, &mut run) {
            Turn::Frame(shots) => {
                session.draw();
                write_run_shots(&mut run, &shots);
                next_frame().await;
            }
            Turn::Landed(exit) => return Some((exit, run)),
            Turn::Over => return None,
        }
    }
}

async fn fly() -> Option<SpaceExit> {
    let mut session = match SpaceSession::load(WORLD_SEED).await {
        Ok(session) => session,
        Err(reason) => {
            eprintln!("error: {reason}");
            return None;
        }
    };
    let mut clock = FrameClock::new();
    loop {
        let frame_ms = clock.tick(
            frame_timestamp_seconds(),
            f64::from(get_frame_time()) * 1000.0,
        );
        if let Some(exit) = session.update(frame_ms) {
            return Some(exit);
        }
        session.draw();
        next_frame().await;
    }
}

#[cfg(test)]
#[path = "space_loop.test.rs"]
mod tests;
