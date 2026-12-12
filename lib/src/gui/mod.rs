//! The stats the client writes over the scene as plain text, and the route that decides the run.

mod hud;
mod route;

pub(crate) use hud::{HudWorld, PerfCounts, draw_hud, push_hud_update};
pub(crate) use route::{Route, current};
