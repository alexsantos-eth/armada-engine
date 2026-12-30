use iso::space::ShipInput;
use macroquad::prelude::*;

use crate::controls::{self, Action};
use crate::touch::{RawTouch, RawTouchPhase, TouchControls, coarse_pointer};
use crate::ui::SpaceLayout;

/// How much of the stick's travel counts as full turn: less than the whole, so the thumb need not reach the rim.
pub(crate) const STICK_GAIN: f32 = 1.25;

/// The keys that matter, as held this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Keys {
    pub(crate) left: bool,
    pub(crate) right: bool,
    pub(crate) up: bool,
    pub(crate) down: bool,
    pub(crate) boost: bool,
}

/// What the player asked for this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Controls {
    pub(crate) ship: ShipInput,
    /// The action was pressed on this frame (an edge, not a hold).
    pub(crate) action: bool,
}

fn axis(negative: bool, positive: bool) -> f32 {
    f32::from(u8::from(positive)) - f32::from(u8::from(negative))
}

/// The ship input of the held `keys`.
pub(crate) fn keyboard_ship(keys: &Keys) -> ShipInput {
    ShipInput {
        yaw: axis(keys.left, keys.right),
        pitch: axis(keys.down, keys.up),
        boost: keys.boost,
    }
}

/// The ship input of a stick pushed `(dx, dy)` of its radius (screen axes: y grows downwards).
pub(crate) fn stick_ship(dx: f32, dy: f32, boost: bool) -> ShipInput {
    ShipInput {
        yaw: (dx * STICK_GAIN).clamp(-1.0, 1.0),
        pitch: (-dy * STICK_GAIN).clamp(-1.0, 1.0),
        boost,
    }
}

/// Merges two sources: the larger push on each axis wins, boost from either.
pub(crate) fn merge(a: ShipInput, b: ShipInput) -> ShipInput {
    let larger = |x: f32, y: f32| if x.abs() >= y.abs() { x } else { y };
    ShipInput {
        yaw: larger(a.yaw, b.yaw),
        pitch: larger(a.pitch, b.pitch),
        boost: a.boost || b.boost,
    }
}

fn held_keys() -> Keys {
    Keys {
        left: controls::down(Action::MoveLeft),
        right: controls::down(Action::MoveRight),
        up: controls::down(Action::MoveUp),
        down: controls::down(Action::MoveDown),
        boost: controls::down(Action::Run),
    }
}

const fn touch_phase(phase: TouchPhase) -> RawTouchPhase {
    match phase {
        TouchPhase::Started => RawTouchPhase::Started,
        TouchPhase::Stationary => RawTouchPhase::Stationary,
        TouchPhase::Moved => RawTouchPhase::Moved,
        TouchPhase::Ended => RawTouchPhase::Ended,
        TouchPhase::Cancelled => RawTouchPhase::Cancelled,
    }
}

/// Whether the mouse or a finger is down on the action button.
pub(crate) fn button_held(layout: &SpaceLayout) -> bool {
    let (mx, my) = mouse_position();
    (is_mouse_button_down(MouseButton::Left) && layout.action_hit(mx, my))
        || touches().iter().any(|touch| {
            !matches!(touch.phase, TouchPhase::Ended | TouchPhase::Cancelled)
                && layout.action_hit(touch.position.x, touch.position.y)
        })
}

/// Whether the mouse or a finger went down on the action button this frame.
fn button_pressed(layout: &SpaceLayout) -> bool {
    let (mx, my) = mouse_position();
    (is_mouse_button_pressed(MouseButton::Left) && layout.action_hit(mx, my))
        || touches().iter().any(|touch| {
            touch.phase == TouchPhase::Started
                && layout.action_hit(touch.position.x, touch.position.y)
        })
}

/// Reads the keyboard, the touch stick and the action button.
pub(crate) struct SpaceInput {
    touch: TouchControls,
}

impl SpaceInput {
    pub(crate) fn new() -> Self {
        Self {
            touch: TouchControls::new(coarse_pointer()),
        }
    }

    /// Input as on a phone (`true`) or a desktop (`false`), for scripted runs.
    pub(crate) fn with_touch(touch: bool) -> Self {
        Self {
            touch: TouchControls::new(touch),
        }
    }

    /// Whether the touch controls are on.
    pub(crate) fn touch_visible(&self) -> bool {
        self.touch.visible()
    }

    /// This frame's controls; `button` is the action button when the HUD offers one.
    pub(crate) fn poll(&mut self, button: Option<&SpaceLayout>) -> Controls {
        self.touch
            .set_ui_blocks(button.map(|layout| layout.action).into_iter().collect());
        let raw: Vec<RawTouch> = touches()
            .iter()
            .map(|touch| RawTouch {
                id: touch.id,
                phase: touch_phase(touch.phase),
                x: touch.position.x,
                y: touch.position.y,
            })
            .collect();
        let (width, height) = (screen_width(), screen_height());
        let frame = self.touch.update(width, height, &raw, get_time() * 1000.0);
        let stick = if frame.magnitude > 0.0 {
            let view = self.touch.view(width, height);
            stick_ship(
                (view.knob.0 - view.center.0) / view.radius,
                (view.knob.1 - view.center.1) / view.radius,
                frame.run,
            )
        } else {
            ShipInput::default()
        };
        Controls {
            ship: merge(keyboard_ship(&held_keys()), stick),
            action: controls::pressed(Action::Gather)
                || controls::pressed(Action::Jump)
                || button.is_some_and(button_pressed),
        }
    }

    /// The stick as it is drawn this frame.
    pub(crate) fn stick_view(&self) -> crate::touch::StickView {
        self.touch.view(screen_width(), screen_height())
    }

    /// Paints the plain stick while a finger drives it, when the kit is not loaded.
    pub(crate) fn draw(&self) {
        self.touch.draw();
    }
}

#[cfg(test)]
#[path = "input.test.rs"]
mod tests;
