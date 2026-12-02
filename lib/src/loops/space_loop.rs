//! The space frame loop: steps the flight and paints it until the ship lands.
//!
//! It is window and GPU glue with no logic of its own (the flight rules are `iso::space`, the
//! per-frame work `SpaceSession`), so it has no `.test.rs`; it is checked by flying it.

use macroquad::prelude::*;

use crate::game::config::WORLD_SEED;
use crate::loops::clock::{FrameClock, frame_timestamp_seconds};
use crate::space::{SpaceExit, SpaceSession};

/// The vertices a draw call holds while in space: the meshes are chunked to fit.
const DRAW_VERTICES: usize = 6000;
/// The indices a draw call holds while in space.
const DRAW_INDICES: usize = 18000;
/// Macroquad's own draw-call capacity, restored when the flight ends.
const DEFAULT_DRAW_VERTICES: usize = 10000;
const DEFAULT_DRAW_INDICES: usize = 5000;

/// Flies until the ship lands, and says where; `None` when the session could not start.
pub(crate) async fn run() -> Option<SpaceExit> {
    gl_set_drawcall_buffer_capacity(DRAW_VERTICES, DRAW_INDICES);
    let exit = fly().await;
    gl_set_drawcall_buffer_capacity(DEFAULT_DRAW_VERTICES, DEFAULT_DRAW_INDICES);
    exit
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
