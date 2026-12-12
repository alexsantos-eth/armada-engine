//! From a swipe on the screen to a throw in the world.

use iso::projection::GridPoint;

use crate::touch::world_direction;

/// The shortest swipe, in pixels, that throws: anything less is a click.
pub(crate) const MIN_SWIPE_PX: f32 = 24.0;

/// Share of the screen's height a swipe has to span to throw at full power.
const FULL_POWER_SCREEN: f32 = 0.45;

/// A throw: where it goes in world columns, and how hard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Throw {
    pub(crate) dir: GridPoint,
    /// 0 to 1.
    pub(crate) power: f64,
}

/// The throw of a swipe whose offset is `offset` screen pixels, on a screen `height` pixels tall.
pub(crate) fn throw_of(offset: (f32, f32), height: f32) -> Option<Throw> {
    let length = offset.0.hypot(offset.1);
    if !length.is_finite() || length < MIN_SWIPE_PX {
        return None;
    }
    let dir = world_direction(f64::from(offset.0), f64::from(offset.1))?;
    let reach = (height * FULL_POWER_SCREEN).max(MIN_SWIPE_PX + 1.0);
    let power = f64::from(((length - MIN_SWIPE_PX) / (reach - MIN_SWIPE_PX)).clamp(0.0, 1.0));
    Some(Throw { dir, power })
}

/// A drag of the left mouse button, from the press to the release.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MouseSwipe {
    start: Option<(f32, f32)>,
    was_down: bool,
}

impl MouseSwipe {
    /// Follows the button: `down` is whether it is held, `at` where the pointer is, and `blocked`
    /// whether a press right now would land on something else (a menu, a button). Returns the
    /// offset of the drag on the frame it is released.
    pub(crate) fn feed(&mut self, down: bool, at: (f32, f32), blocked: bool) -> Option<(f32, f32)> {
        let pressed = down && !self.was_down;
        self.was_down = down;
        if pressed && !blocked {
            self.start = Some(at);
        }
        if down {
            return None;
        }
        self.start
            .take()
            .map(|start| (at.0 - start.0, at.1 - start.1))
    }

    /// Where the drag in progress began.
    #[cfg(test)]
    pub(crate) fn start(&self) -> Option<(f32, f32)> {
        self.start
    }
}

#[cfg(test)]
#[path = "aim.test.rs"]
mod tests;
