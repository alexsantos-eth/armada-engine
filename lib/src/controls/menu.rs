use macroquad::prelude::{KeyCode, Rect, get_last_key_pressed, vec2};

use super::action::{Action, LISTED};
use super::bindings::Bindings;
use super::button::Button;

/// The widest the panel grows with one column of actions and with two.
const PANEL_WIDTHS: [f32; 2] = [460.0, 860.0];
/// The narrowest panel that has room for two columns.
const TWO_COLUMNS: f32 = 700.0;
/// The room between the panel and the screen, and between it and what it holds.
const MARGIN: f32 = 12.0;
const PADDING: f32 = 18.0;
/// The height of the title, of the hint, of the buttons at the bottom and of an action.
const TITLE: f32 = 40.0;
const HINT: f32 = 36.0;
const FOOT: f32 = 48.0;
const ROW: f32 = 44.0;
/// The gap between two actions, two columns and two buttons.
const GAP: f32 = 6.0;
const COLUMN_GAP: f32 = 14.0;
/// The share of an action's width each of its two buttons takes.
const SLOT_SHARE: f32 = 0.27;
/// The room between an action's edge and its buttons.
const SLOT_INSET: f32 = 4.0;
/// The widest a button at the bottom grows.
const FOOT_WIDTH: f32 = 200.0;
/// The side of the arrows that turn the page.
const ARROW: f32 = 40.0;

/// Something the pointer can press in the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spot {
    /// One of the two buttons of an action.
    Slot(Action, usize),
    Reset,
    Close,
    Less,
    More,
}

/// Where an action goes: its row and its two buttons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ActionRow {
    pub(crate) action: Action,
    pub(crate) rect: Rect,
    pub(crate) slots: [Rect; 2],
}

/// Where everything of the settings goes.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ControlsLayout {
    pub(crate) panel: Rect,
    pub(crate) title: Rect,
    pub(crate) hint: Rect,
    pub(crate) rows: Vec<ActionRow>,
    pub(crate) reset: Rect,
    pub(crate) close: Rect,
    /// The arrows that turn the page, when there is more than one.
    pub(crate) arrows: Option<[Rect; 2]>,
    pub(crate) pages: usize,
}

/// The row of `action` in `rect`.
fn action_row(action: Action, rect: Rect) -> ActionRow {
    let wide = rect.w * SLOT_SHARE;
    let slot = |from_right: f32| {
        Rect::new(
            rect.x + rect.w - SLOT_INSET - (wide + GAP) * from_right,
            rect.y + SLOT_INSET,
            wide,
            rect.h - 2.0 * SLOT_INSET,
        )
    };
    ActionRow {
        action,
        rect,
        slots: [slot(2.0), slot(1.0)],
    }
}

impl ControlsLayout {
    /// The settings on `page` in a screen `width` by `height`.
    pub(crate) fn new(width: f32, height: f32, page: usize) -> Self {
        let room = width - 2.0 * MARGIN;
        let columns = if room >= TWO_COLUMNS { 2 } else { 1 };
        let wide = PANEL_WIDTHS[columns - 1].min(room);
        let around = 2.0 * PADDING + TITLE + HINT + FOOT + GAP;
        let fits = ((height - 2.0 * MARGIN - around) / (ROW + GAP)).floor();
        let fits = (fits.max(1.0) as usize).min(LISTED.len().div_ceil(columns));
        let on_page = fits * columns;
        let pages = LISTED.len().div_ceil(on_page);
        let page = page.min(pages - 1);
        let tall = around + fits as f32 * (ROW + GAP);
        let panel = Rect::new((width - wide) / 2.0, (height - tall) / 2.0, wide, tall);
        let inner = wide - 2.0 * PADDING;
        let left = panel.x + PADDING;
        let title = Rect::new(left, panel.y + PADDING, inner, TITLE);
        let hint = Rect::new(left, title.y + TITLE, inner, HINT);
        let column = (inner - COLUMN_GAP * (columns - 1) as f32) / columns as f32;
        let rows = LISTED
            .into_iter()
            .skip(page * on_page)
            .take(on_page)
            .enumerate()
            .map(|(at, action)| {
                let x = left + (at / fits) as f32 * (column + COLUMN_GAP);
                let y = hint.y + HINT + (at % fits) as f32 * (ROW + GAP);
                action_row(action, Rect::new(x, y, column, ROW))
            })
            .collect();
        let foot = panel.y + tall - PADDING - FOOT;
        let button = ((inner - GAP) / 2.0).min(FOOT_WIDTH);
        let arrows = (pages > 1).then(|| {
            let right = title.x + inner - ARROW;
            [right - ARROW - GAP, right].map(|x| Rect::new(x, title.y, ARROW, ARROW))
        });
        Self {
            panel,
            title,
            hint,
            rows,
            reset: Rect::new(left, foot, button, FOOT),
            close: Rect::new(left + inner - button, foot, button, FOOT),
            arrows,
            pages,
        }
    }

    /// What is under the point `(x, y)`, if it can be pressed.
    pub(crate) fn spot_at(&self, (x, y): (f32, f32)) -> Option<Spot> {
        let on = |rect: &Rect| rect.contains(vec2(x, y));
        let slots = self.rows.iter().flat_map(|row| {
            let slot = |at: usize| (row.slots[at], Spot::Slot(row.action, at));
            [slot(0), slot(1)]
        });
        let arrows = self
            .arrows
            .into_iter()
            .flat_map(|[less, more]| [(less, Spot::Less), (more, Spot::More)]);
        [(self.reset, Spot::Reset), (self.close, Spot::Close)]
            .into_iter()
            .chain(arrows)
            .chain(slots)
            .find(|(rect, _)| on(rect))
            .map(|(_, spot)| spot)
    }
}

/// What the player changes in the settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Edit {
    Bind(Action, usize, Button),
    Clear(Action, usize),
    Reset,
    Close,
}

/// What the player did with the pointer and the keyboard in a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Gesture {
    pressed: Option<(f32, f32)>,
    released: Option<(f32, f32)>,
    key: Option<KeyCode>,
}

/// The settings on screen: the page and the button that waits for a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct ControlsMenu {
    pub(crate) page: usize,
    /// The action and which of its buttons takes the next key.
    pub(crate) waiting: Option<(Action, usize)>,
    began: Option<Spot>,
}

impl ControlsMenu {
    /// The settings as a scripted scene photographs them: waiting for a key.
    pub(crate) fn held() -> Self {
        Self {
            waiting: Some((Action::Jump, 1)),
            ..Self::default()
        }
    }

    /// The pure rule behind [`ControlsMenu::update`].
    fn settle(&mut self, layout: &ControlsLayout, gesture: Gesture) -> Option<Edit> {
        if let Some(key) = gesture.key {
            let Some((action, slot)) = self.waiting else {
                return (key == KeyCode::Escape).then_some(Edit::Close);
            };
            let edit = match key {
                KeyCode::Escape => None,
                KeyCode::Backspace => Some(Edit::Clear(action, slot)),
                key => Some(Edit::Bind(action, slot, Button::of_key(key)?)),
            };
            self.waiting = None;
            return edit;
        }
        if let Some(point) = gesture.pressed {
            self.began = layout.spot_at(point);
            return None;
        }
        let began = self.began.take_if(|_| gesture.released.is_some());
        let spot = gesture.released.and_then(|point| layout.spot_at(point));
        gesture.released?;
        self.waiting = None;
        match spot.filter(|spot| Some(*spot) == began)? {
            Spot::Slot(action, slot) => self.waiting = Some((action, slot)),
            Spot::Reset => return Some(Edit::Reset),
            Spot::Close => return Some(Edit::Close),
            Spot::Less => self.page = (self.page + layout.pages - 1) % layout.pages,
            Spot::More => self.page = (self.page + 1) % layout.pages,
        }
        None
    }

    /// Reads this frame's input on a screen `width` by `height` and saves what changes; tells whether it closes.
    pub(crate) fn update(&mut self, width: f32, height: f32) -> bool {
        let layout = ControlsLayout::new(width, height, self.page);
        self.page = self.page.min(layout.pages - 1);
        let gesture = Gesture {
            pressed: crate::ui::pressed_point(),
            released: crate::ui::released_point(),
            key: get_last_key_pressed(),
        };
        let Some(edit) = self.settle(&layout, gesture) else {
            return false;
        };
        let mut bindings = super::live::current();
        match edit {
            Edit::Bind(action, slot, button) => bindings.bind(action, slot, button),
            Edit::Clear(action, slot) => bindings.clear(action, slot),
            Edit::Reset => bindings = Bindings::default(),
            Edit::Close => return true,
        }
        super::live::store(bindings);
        false
    }
}

#[cfg(test)]
#[path = "menu.test.rs"]
mod tests;
