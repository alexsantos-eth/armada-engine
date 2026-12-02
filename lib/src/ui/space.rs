//! The space HUD's data and geometry: the hull points, the system name and the action button of
//! the flight, placed the same on a desktop and with touch controls.

use macroquad::math::{Rect, Vec2};

/// Gap between the screen's edge and the HUD's tags.
pub(crate) const MARGIN: f32 = 18.0;
/// Height of the hull tag and of the system name tag.
pub(crate) const TAG_HEIGHT: f32 = 54.0;
/// Side of the padding inside a tag.
pub(crate) const TAG_PAD: f32 = 16.0;
/// Width of a hull pip's shape and the gap between two.
pub(crate) const PIP: (f32, f32) = (30.0, 8.0);
/// The action button's side at the reference screen height, and on touch controls.
const ACTION_SIZE: f32 = 104.0;
const TOUCH_ACTION_GROWTH: f32 = 1.15;
/// Gap between the action button and the screen's corner.
const ACTION_MARGIN: f32 = 28.0;
/// The screen height the sizes are drawn for.
const REFERENCE_HEIGHT: f32 = 600.0;

/// What the space HUD shows this frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct UiSpace {
    pub(crate) hull: u8,
    pub(crate) max_hull: u8,
    /// The verb on the action button when something can be done («Aterrizar», «Saltar»).
    pub(crate) verb: Option<String>,
    pub(crate) system_name: String,
    /// Whether the touch controls are on: the button is bigger and shows no key.
    pub(crate) touch: bool,
}

/// The space HUD's rectangles for one screen size.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SpaceLayout {
    /// The hull tag, top left.
    pub(crate) hull: Rect,
    /// One rectangle per hull point, left to right.
    pub(crate) pips: Vec<Rect>,
    /// The system name tag, top centre.
    pub(crate) name: Rect,
    /// The action button, bottom right.
    pub(crate) action: Rect,
}

impl SpaceLayout {
    /// The layout for a `width` × `height` screen with `max_hull` points and a name `name_width`
    /// pixels wide.
    pub(crate) fn new(width: f32, height: f32, max_hull: u8, name_width: f32, touch: bool) -> Self {
        let scale = (height / REFERENCE_HEIGHT).clamp(0.8, 1.3);
        let count = usize::from(max_hull);
        let pips_w = count as f32 * PIP.0 + count.saturating_sub(1) as f32 * PIP.1;
        let hull = Rect::new(MARGIN, MARGIN, pips_w + 2.0 * TAG_PAD, TAG_HEIGHT);
        let pip_h = PIP.0 * 0.8;
        let pips = (0..count)
            .map(|index| {
                Rect::new(
                    hull.x + TAG_PAD + index as f32 * (PIP.0 + PIP.1),
                    hull.y + (TAG_HEIGHT - pip_h) / 2.0,
                    PIP.0,
                    pip_h,
                )
            })
            .collect();
        let name_w = (name_width + 2.0 * TAG_PAD)
            .min((width - 2.0 * (hull.x + hull.w + MARGIN)).max(0.0))
            .max(0.0);
        let name = Rect::new((width - name_w) / 2.0, MARGIN, name_w, TAG_HEIGHT);
        let growth = if touch { TOUCH_ACTION_GROWTH } else { 1.0 };
        let side = ACTION_SIZE * scale * growth;
        let action = Rect::new(
            width - ACTION_MARGIN - side,
            height - ACTION_MARGIN - side,
            side,
            side,
        );
        Self {
            hull,
            pips,
            name,
            action,
        }
    }

    /// Whether `(x, y)` lands on the action button (its round shape).
    pub(crate) fn action_hit(&self, x: f32, y: f32) -> bool {
        let r = self.action.w / 2.0;
        Vec2::new(x - (self.action.x + r), y - (self.action.y + r)).length() <= r
    }
}

#[cfg(test)]
#[path = "space.test.rs"]
mod tests;
