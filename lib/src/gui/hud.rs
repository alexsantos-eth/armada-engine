//! The stats: the world readout, the performance lines and transient messages, as plain text.

use iso::player::physics::PlayerState;
use iso::services::{UiEvent, UiService};
use macroquad::prelude::*;

use crate::perf::PerfLog;
use crate::player::player_view::PlayerAnimation;
use crate::services::MacroquadUi;

/// What the stats text needs from the world besides the perf log.
pub(crate) struct HudWorld<'a> {
    pub clock: &'a str,
    pub seed: u64,
}

/// The world readout line: position, elevation, motion, chunks, clock and the frame cost.
struct Readout<'a> {
    x: f64,
    y: f64,
    elevation: i32,
    motion: &'a str,
    chunks: usize,
    clock: &'a str,
    fps: f64,
    frame_ms: f64,
}

fn world_readout_line(readout: &Readout<'_>) -> String {
    format!(
        "Mundo: ({:.2}, {:.2}, {}) | {} | chunks: {} | {} | {:.0} fps ({:.1} ms)",
        readout.x,
        readout.y,
        readout.elevation,
        readout.motion,
        readout.chunks,
        readout.clock,
        readout.fps,
        readout.frame_ms
    )
}

/// Colour of the frame readout, escalating past the 60 Hz frame budget and past two refreshes.
fn readout_colour(frame_max: f64) -> Color {
    if frame_max > 33.4 {
        RED
    } else if frame_max > 20.0 {
        ORANGE
    } else {
        LIME
    }
}

/// Queues this frame's HUD readout from the player's state.
pub(crate) fn push_hud_update(
    ui: &mut MacroquadUi,
    player: &PlayerState,
    animation: &PlayerAnimation,
    elevation: i32,
    chunks: usize,
) {
    ui.push(UiEvent::HudUpdate {
        x: player.x,
        y: player.y,
        elevation,
        motion: match player.swim {
            // In the water: how far under the surface the body is (plunge vs floating).
            Some(swim) => format!(
                "{:?} {} · {:.2} bajo el agua",
                player.motion,
                animation.facing_name(),
                swim.depth
            ),
            None => format!("{:?} {}", player.motion, animation.facing_name()),
        } + if player.jetpack { " · jetpack" } else { "" },
        chunks,
    });
}

/// What the player has kicked up and what the air is carrying, for the readout line.
#[derive(Clone, Copy)]
pub(crate) struct PerfCounts {
    /// Live puffs of dust around the player's feet.
    pub dust: usize,
    /// Ambient particles adrift over the world.
    pub air: usize,
}

/// Writes one line of the stats: plain text with a dark edge, no frame behind it.
fn stat_line(text: &str, x: f32, y: f32, size: f32, colour: Color) {
    draw_text(text, x + 1.0, y + 1.0, size, Color::from_rgba(0, 0, 0, 200));
    draw_text(text, x - 1.0, y + 1.0, size, Color::from_rgba(0, 0, 0, 120));
    draw_text(text, x, y, size, colour);
}

/// The stats: text only, stacked in the bottom left corner; transient messages sit above them.
pub(crate) fn draw_hud(
    ui: &mut MacroquadUi,
    perf: &PerfLog,
    counts: PerfCounts,
    frame_ms: f64,
    world: HudWorld<'_>,
) {
    let HudWorld { clock, seed } = world;
    let height = screen_height();
    let (_, frame_p95, frame_max) = perf.frame_ms();
    let (_, cpu_p95, _) = perf.cpu_ms();
    let worst = perf.worst();
    let colour = readout_colour(frame_max);
    let mut lines: Vec<(String, f32, Color)> = Vec::new();
    if let Some((x, y, elev, motion, chunks)) = &ui.hud {
        let readout = Readout {
            x: *x,
            y: *y,
            elevation: *elev,
            motion,
            chunks: *chunks,
            clock,
            fps: perf.fps(),
            frame_ms,
        };
        lines.push((world_readout_line(&readout), 20.0, WHITE));
    }
    lines.push((
        iso::i18n::tr_with("hud.seed", &[("seed", &seed.to_string())]),
        16.0,
        LIGHTGRAY,
    ));
    lines.push((
        format!("frame p95 {frame_p95:.1} max {frame_max:.1}"),
        16.0,
        colour,
    ));
    lines.push((
        format!(
            "cpu p95 {cpu_p95:.1} ms · {} caidos · {} por cpu · polvo {} · aire {}",
            perf.dropped(),
            perf.cpu_dropped(),
            counts.dust,
            counts.air,
        ),
        16.0,
        LIGHTGRAY,
    ));
    lines.push((
        format!(
            "peor: sim {:.1} esc {:.1} dib {:.1}",
            worst.simulation_ms, worst.scene_ms, worst.draw_ms
        ),
        16.0,
        LIGHTGRAY,
    ));
    let mut y = height - 16.0;
    for (text, size, colour) in lines.iter().rev() {
        stat_line(text, 16.0, y, *size, *colour);
        y -= size + 4.0;
    }
    for msg in ui.messages.iter().rev() {
        stat_line(msg, 16.0, y, 18.0, YELLOW);
        y -= 22.0;
    }
    ui.messages.clear();
}

#[cfg(test)]
#[path = "hud.test.rs"]
mod tests;
