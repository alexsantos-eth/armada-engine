use macroquad::math::Rect;

use super::layout::SLOT_ASPECT;
use crate::combat::{BUILD_ROWS, BuildPress};

/// The panel's widest side.
const PANEL_MAX_WIDTH: f32 = 520.0;
/// The same when a low screen lays its rows in two columns.
const PANEL_TWO_WIDTH: f32 = 780.0;
/// Gap kept between the panel and the screen's edges.
const SCREEN_MARGIN: f32 = 16.0;
/// Space around everything inside the panel.
const PAD: f32 = 18.0;
/// The tab row's height and the widest a tab gets.
const TAB_HEIGHT: f32 = 46.0;
const TAB_WIDTH: f32 = 130.0;
/// The close button's side.
const CLOSE_SIZE: f32 = 42.0;
/// Gap between pieces.
const GAP: f32 = 8.0;
/// The most a slot's side grows to.
const SLOT_MAX: f32 = 64.0;
/// A tool row's height.
pub(crate) const TOOL_ROW: f32 = 58.0;
const TOOL_ROW_MIN: f32 = 50.0;
/// The tallest a row of the build list gets, and the shortest on a low screen.
const BUILD_ROW: f32 = 70.0;
const BUILD_ROW_MIN: f32 = 46.0;
/// The height of the card that tells about the item picked in the backpack.
const INFO_HEIGHT: f32 = 64.0;
/// The height of the build list's foot and the widths of its way back and of its arrows.
const FOOT_HEIGHT: f32 = 44.0;
const BACK_WIDTH: f32 = 120.0;
const TURN_WIDTH: f32 = 64.0;

/// The lists the panel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum PackTab {
    /// What the player carries, in slots.
    #[default]
    Items,
    /// The tools the player owns.
    Tools,
    /// What the player can build.
    Build,
}

/// What a point on the screen is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PackHit {
    Tab(PackTab),
    Close,
    Panel,
    Outside,
}

/// The panel's rectangles for one screen size and one amount of slots and tools.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PackLayout {
    pub(crate) panel: Rect,
    pub(crate) items: Rect,
    pub(crate) tools: Rect,
    pub(crate) build: Rect,
    pub(crate) close: Rect,
    /// The area under the tabs, where the slots or the tool rows go.
    pub(crate) content: Rect,
    /// A slot's side.
    pub(crate) slot: f32,
    pub(crate) slots: Vec<Rect>,
    /// The card under the slots that tells about the item picked.
    pub(crate) info: Rect,
    pub(crate) tool_rows: Vec<Rect>,
    pub(crate) build_rows: Vec<Rect>,
    /// The foot of the build list: back to the shelves, and the arrows that turn its pages.
    pub(crate) build_back: Rect,
    pub(crate) build_less: Rect,
    pub(crate) build_more: Rect,
}

/// The columns and the height of the rows of a list of `count` in `room`: two when one would not fit.
fn list_shape(count: usize, room: f32, (tallest, shortest): (f32, f32)) -> (usize, f32) {
    let height = |rows: usize| (room + GAP) / rows.max(1) as f32 - GAP;
    let columns = if height(count) < shortest { 2 } else { 1 };
    (
        columns,
        height(count.div_ceil(columns)).clamp(shortest, tallest),
    )
}

/// How tall a list of `count` rows is in that shape.
fn list_height(count: usize, (columns, row): (usize, f32)) -> f32 {
    count.max(1).div_ceil(columns) as f32 * (row + GAP) - GAP
}

/// The rows of a list of `count` in that shape inside `area`, read down each column.
fn list_rows(count: usize, area: Rect, (columns, row): (usize, f32)) -> Vec<Rect> {
    let wide = (area.w - GAP * (columns - 1) as f32) / columns as f32;
    let down = count.div_ceil(columns).max(1);
    (0..count)
        .map(|index| {
            Rect::new(
                area.x + (index / down) as f32 * (wide + GAP),
                area.y + (index % down) as f32 * (row + GAP),
                wide,
                row,
            )
        })
        .collect()
}

impl PackLayout {
    /// The layout of `slot_count` slots and `tool_count` tools on a `width` × `height` screen.
    pub(crate) fn new(width: f32, height: f32, slot_count: usize, tool_count: usize) -> Self {
        let room = height - 2.0 * (SCREEN_MARGIN + PAD) - TAB_HEIGHT - GAP;
        let tool_shape = list_shape(tool_count, room, (TOOL_ROW, TOOL_ROW_MIN));
        let build_shape = list_shape(
            BUILD_ROWS,
            room - FOOT_HEIGHT - GAP,
            (BUILD_ROW, BUILD_ROW_MIN),
        );
        let widest = if tool_shape.0.max(build_shape.0) > 1 {
            PANEL_TWO_WIDTH
        } else {
            PANEL_MAX_WIDTH
        };
        let panel_w = (width - 2.0 * SCREEN_MARGIN).clamp(260.0, widest);
        let inner_w = panel_w - 2.0 * PAD;
        let columns = (((inner_w + GAP) / (46.0 + GAP)).floor() as usize).clamp(3, 6);
        let slot = ((inner_w - GAP * (columns - 1) as f32) / columns as f32).min(SLOT_MAX);
        let slot_h = slot * SLOT_ASPECT;
        let rows = slot_count.max(1).div_ceil(columns);
        let slots_h = rows as f32 * slot_h + (rows - 1) as f32 * GAP;
        let grid_h = slots_h + GAP + INFO_HEIGHT;
        let tools_h = list_height(tool_count, tool_shape);
        let builds_h = list_height(BUILD_ROWS, build_shape) + GAP + FOOT_HEIGHT;
        let content_h = grid_h.max(tools_h).max(builds_h);
        let panel_h = PAD + TAB_HEIGHT + GAP + content_h + PAD;
        let panel = Rect::new(
            (width - panel_w) / 2.0,
            ((height - panel_h) / 2.0).max(SCREEN_MARGIN),
            panel_w,
            panel_h,
        );
        let tab_w = TAB_WIDTH.min((inner_w - CLOSE_SIZE - 3.0 * GAP) / 3.0);
        let top = panel.y + PAD;
        let items = Rect::new(panel.x + PAD, top, tab_w, TAB_HEIGHT);
        let tools = Rect::new(items.x + tab_w + GAP, top, tab_w, TAB_HEIGHT);
        let build = Rect::new(tools.x + tab_w + GAP, top, tab_w, TAB_HEIGHT);
        let close = Rect::new(
            panel.x + panel.w - PAD - CLOSE_SIZE,
            top + (TAB_HEIGHT - CLOSE_SIZE) / 2.0,
            CLOSE_SIZE,
            CLOSE_SIZE,
        );
        let content_top = top + TAB_HEIGHT + GAP;
        let slots = (0..slot_count)
            .map(|index| {
                let row = index / columns;
                let in_row = (slot_count - row * columns).min(columns);
                let row_w = in_row as f32 * slot + (in_row - 1) as f32 * GAP;
                let left = panel.x + (panel.w - row_w) / 2.0;
                Rect::new(
                    left + (index % columns) as f32 * (slot + GAP),
                    content_top + row as f32 * (slot_h + GAP),
                    slot,
                    slot_h,
                )
            })
            .collect();
        let content = Rect::new(panel.x + PAD, content_top, inner_w, content_h);
        let info = Rect::new(content.x, content_top + slots_h + GAP, inner_w, INFO_HEIGHT);
        let tool_rows = list_rows(tool_count, content, tool_shape);
        let build_rows = list_rows(BUILD_ROWS, content, build_shape);
        let foot =
            |x: f32, width: f32| Rect::new(x, content.bottom() - FOOT_HEIGHT, width, FOOT_HEIGHT);
        let build_more = foot(content.right() - TURN_WIDTH, TURN_WIDTH);
        Self {
            panel,
            build_back: foot(content.x, BACK_WIDTH.min(inner_w * 0.36)),
            build_less: foot(build_more.x - 2.0 * TURN_WIDTH, TURN_WIDTH),
            build_more,
            items,
            tools,
            build,
            close,
            content,
            slot,
            slots,
            info,
            tool_rows,
            build_rows,
        }
    }

    /// The slot under `(x, y)`, if any.
    pub(crate) fn slot_at(&self, x: f32, y: f32) -> Option<usize> {
        let at = macroquad::math::vec2(x, y);
        self.slots.iter().position(|slot| slot.contains(at))
    }

    /// What a press on `(x, y)` does to the build list, if anything.
    pub(crate) fn build_press_at(&self, x: f32, y: f32) -> Option<BuildPress> {
        let at = macroquad::math::vec2(x, y);
        let row = self.build_rows.iter().position(|row| row.contains(at));
        row.map(BuildPress::Row).or_else(|| {
            [
                (self.build_back, BuildPress::Back),
                (self.build_less, BuildPress::Less),
                (self.build_more, BuildPress::More),
            ]
            .into_iter()
            .find(|(rect, _)| rect.contains(at))
            .map(|(_, press)| press)
        })
    }

    /// What the point `(x, y)` is over.
    pub(crate) fn hit(&self, x: f32, y: f32) -> PackHit {
        let at = macroquad::math::vec2(x, y);
        if self.close.contains(at) {
            PackHit::Close
        } else if self.items.contains(at) {
            PackHit::Tab(PackTab::Items)
        } else if self.tools.contains(at) {
            PackHit::Tab(PackTab::Tools)
        } else if self.build.contains(at) {
            PackHit::Tab(PackTab::Build)
        } else if self.panel.contains(at) {
            PackHit::Panel
        } else {
            PackHit::Outside
        }
    }
}

#[cfg(test)]
#[path = "pack.test.rs"]
mod tests;
