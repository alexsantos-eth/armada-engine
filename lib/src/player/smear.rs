//! Echoes of the body a fast turn leaves behind: the smear of a somersault.

use iso::assets::SpriteFrame;

/// Echoes kept at once.
pub const MAX_ECHOES: usize = 3;
/// Real milliseconds between one echo and the next while the body turns.
pub const ECHO_EVERY_MS: f64 = 32.0;
/// Real milliseconds an echo lasts.
pub const ECHO_LIFE_MS: f64 = 120.0;
/// Opacity of an echo the instant it is left.
pub const ECHO_OPACITY: f32 = 0.45;
/// Depth an echo sorts behind the body by, per echo further back.
pub const ECHO_DEPTH: f64 = 0.00001;

/// The body as it was drawn once: its artwork and the quad it filled.
#[derive(Clone, Copy, Debug)]
pub struct EchoPose {
    pub texture: usize,
    pub frame: SpriteFrame,
    pub corners: [(f64, f64); 4],
}

#[derive(Clone, Copy, Debug)]
struct Echo {
    pose: EchoPose,
    age_ms: f64,
}

/// The last poses of a body that is turning fast, fading out.
#[derive(Clone, Debug, Default)]
pub struct SmearTrail {
    echoes: Vec<Echo>,
    since_left: f64,
}

impl SmearTrail {
    /// Ages the echoes by `elapsed_ms`, and while `turning` leaves `pose` as a new one every
    /// [`ECHO_EVERY_MS`]. Newest first.
    pub fn advance(&mut self, turning: Option<EchoPose>, elapsed_ms: f64) {
        let elapsed_ms = elapsed_ms.max(0.0);
        for echo in &mut self.echoes {
            echo.age_ms += elapsed_ms;
        }
        self.echoes.retain(|echo| echo.age_ms < ECHO_LIFE_MS);
        let Some(pose) = turning else {
            self.since_left = ECHO_EVERY_MS;
            return;
        };
        self.since_left += elapsed_ms;
        if self.since_left >= ECHO_EVERY_MS {
            self.since_left = 0.0;
            self.echoes.insert(0, Echo { pose, age_ms: 0.0 });
            self.echoes.truncate(MAX_ECHOES);
        }
    }

    /// The echoes to draw, newest first, each with its opacity and how far back it is.
    pub fn echoes(&self) -> impl Iterator<Item = (EchoPose, f32, usize)> + '_ {
        self.echoes.iter().enumerate().map(|(back, echo)| {
            let left = (1.0 - echo.age_ms / ECHO_LIFE_MS).clamp(0.0, 1.0) as f32;
            (echo.pose, ECHO_OPACITY * left, back + 1)
        })
    }
}

#[cfg(test)]
#[path = "smear.test.rs"]
mod tests;
