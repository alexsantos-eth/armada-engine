//! Paints the clock button and the day dial: the sky of the day's phases turned so that noon is on
//! top, under the kit's round frame, with the sun or the moon riding it at the hour and the time
//! and the phase's name below.

use iso::i18n::tr_with;
use iso::lighting::BakePhase;
use iso::time::body_direction;
use macroquad::prelude::*;

use super::draw::{draw_label, draw_piece, rgb, sunk_while, text_width};
use super::hud::ClayHud;
use super::layout::HudLayout;
use super::skin::ClaySkin;

/// The sky's share of the frame's width: wider than the hole inside the ring (see `.ac-clock-dial`)
/// so its edge hides under the ring.
const WINDOW_SHARE: f32 = 0.9;
/// The sun's and the moon's share of the frame's width.
const BODY_SHARE: f32 = 0.2;
/// How far from the middle the body rides, as a share of the frame's width.
const ORBIT_SHARE: f32 = 0.25;
/// The label's height.
const LABEL_SIZE: f32 = 16.0;

/// The locale key of a phase's name.
pub(super) fn phase_key(phase: BakePhase) -> &'static str {
    match phase {
        BakePhase::Dawn => "clock.phase.dawn",
        BakePhase::Morning => "clock.phase.morning",
        BakePhase::Day => "clock.phase.day",
        BakePhase::Afternoon => "clock.phase.afternoon",
        BakePhase::Sunset => "clock.phase.sunset",
        BakePhase::Dusk => "clock.phase.dusk",
        BakePhase::Night => "clock.phase.night",
    }
}

/// The clock button; it sinks and turns to night while the dial is on screen.
pub(super) fn draw_clock_button(skin: &ClaySkin, hud: &ClayHud, layout: &HudLayout) {
    sunk_while(layout.clock, true, hud.clock_open, |_| {
        let piece = if hud.clock_open {
            "clock_button_open"
        } else {
            "clock_button"
        };
        draw_piece(skin, piece, layout.clock, 1.0);
    });
}

/// The day dial, when it is on.
pub(super) fn draw_dial(skin: &ClaySkin, hud: &ClayHud, layout: &HudLayout) {
    let (true, Some(texture), Some(reading)) =
        (hud.clock_open, hud.dial.texture(), hud.dial.reading)
    else {
        return;
    };
    let frame = layout.clock_dial(hud.minimap_open);
    let window = frame.w * WINDOW_SHARE;
    let (cx, cy) = (frame.x + frame.w / 2.0, frame.y + frame.h / 2.0);
    draw_texture_ex(
        texture,
        cx - window / 2.0,
        cy - window / 2.0,
        WHITE,
        DrawTextureParams {
            dest_size: Some(vec2(window, window)),
            ..Default::default()
        },
    );
    draw_piece(skin, "clock_frame", frame, 1.0);
    let (dx, dy) = body_direction(reading.turn());
    let size = frame.w * BODY_SHARE;
    let orbit = frame.w * ORBIT_SHARE;
    let piece = if reading.sun_up() {
        "clock_sun"
    } else {
        "clock_moon"
    };
    draw_piece(
        skin,
        piece,
        Rect::new(
            cx + dx * orbit - size / 2.0,
            cy + dy * orbit - size / 2.0,
            size,
            size,
        ),
        1.0,
    );
    let (hour, minute) = reading.hour_minute();
    let text = tr_with(
        "clock.reading",
        &[
            ("time", &format!("{hour:02}:{minute:02}")),
            ("phase", &iso::i18n::tr(phase_key(reading.phase))),
        ],
    );
    let width = text_width(skin, &text, LABEL_SIZE);
    draw_label(
        skin,
        &text,
        (cx - width / 2.0, frame.y + frame.h + 4.0),
        LABEL_SIZE,
        rgb(skin.palette.cream, 1.0),
        rgb(skin.palette.ink, 1.0),
        3.0,
    );
}

#[cfg(test)]
#[path = "clock_draw.test.rs"]
mod tests;
