//! The day dial's picture: a round sky split in the seven phases of the day, each in its kit
//! colour, with the phase that rules now at full colour and the rest dimmed. It is painted again
//! only when the phase changes.

use iso::time::{DayDial, PHASES, phase_at_turn};
use macroquad::prelude::{FilterMode, Image, Texture2D};

/// The texture's side in pixels.
pub(crate) const SIDE: usize = 128;
/// How much of its colour a phase that is not ruling keeps.
const DIM: f32 = 0.6;

/// The sky as RGBA bytes, row by row: transparent outside the circle, a wedge per phase with the
/// day's turn running clockwise from midnight at the bottom.
pub(crate) fn paint(phases: &[[u8; 3]; 7], now: iso::lighting::BakePhase) -> Vec<u8> {
    let half = SIDE as f32 / 2.0;
    let mut bytes = Vec::with_capacity(SIDE * SIDE * 4);
    for row in 0..SIDE {
        for col in 0..SIDE {
            let (dx, dy) = (col as f32 + 0.5 - half, row as f32 + 0.5 - half);
            let edge = (half - dx.hypot(dy)).clamp(0.0, 1.0);
            let turn = 0.5 + dx.atan2(-dy) / std::f32::consts::TAU;
            let phase = phase_at_turn(turn);
            let index = PHASES.iter().position(|each| *each == phase).unwrap_or(0);
            let keep = if phase == now { 1.0 } else { DIM };
            let rgb = phases[index].map(|channel| (f32::from(channel) * keep).round() as u8);
            bytes.extend_from_slice(&[rgb[0], rgb[1], rgb[2], (edge * 255.0) as u8]);
        }
    }
    bytes
}

/// The dial's texture and what it was painted for.
#[derive(Debug, Default)]
pub(crate) struct DialView {
    texture: Option<Texture2D>,
    painted_for: Option<iso::lighting::BakePhase>,
    /// Where the clock is now.
    pub(crate) reading: Option<DayDial>,
}

impl DialView {
    /// Takes the reading of this frame, painting the sky again when its phase is not the one on
    /// the texture.
    pub(crate) fn set(&mut self, reading: DayDial, phases: &[[u8; 3]; 7]) {
        self.reading = Some(reading);
        if self.painted_for == Some(reading.phase) {
            return;
        }
        let image = Image {
            bytes: paint(phases, reading.phase),
            width: SIDE as u16,
            height: SIDE as u16,
        };
        match self.texture.as_ref() {
            Some(texture) => texture.update(&image),
            None => {
                let texture = Texture2D::from_image(&image);
                texture.set_filter(FilterMode::Linear);
                self.texture = Some(texture);
            }
        }
        self.painted_for = Some(reading.phase);
    }

    /// The texture, once a reading was taken.
    pub(crate) fn texture(&self) -> Option<&Texture2D> {
        self.texture.as_ref()
    }
}

#[cfg(test)]
#[path = "clock.test.rs"]
mod tests;
