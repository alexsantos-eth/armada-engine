use macroquad::prelude::*;

use super::draw::{draw_icon, draw_label, draw_piece, rgb, sunk, text_width};
use super::frame::UiFrame;
use super::hud::ClayHud;
use super::layout::HudLayout;
use super::pack::{PackLayout, PackTab};
use super::shop::{centred, row_icon};
use super::skin::ClaySkin;
use super::text::draw_text_pair;
use crate::combat::BUILD_ICON;
use iso::i18n::{tr, tr_with};

/// A tab narrower than this shows its icon instead of its name.
const ICON_TAB: f32 = 116.0;
/// The side of that icon.
const TAB_ICON: f32 = 34.0;

/// The size of a tab's name: a smaller one when the long name would not fit its tab.
fn tab_text_size(name_width: f32, tab_width: f32) -> f32 {
    if name_width > tab_width - 14.0 {
        18.0
    } else {
        24.0
    }
}

/// The room left for a tool's name at `text_x`, after the count `count_width` wide, if any.
fn tool_room(rect: Rect, text_x: f32, count_width: Option<f32>) -> f32 {
    let room = rect.x + rect.w - 16.0 - text_x;
    count_width.map_or(room, |width| room - (width + 10.0))
}

/// The text of how many of a tool are carried; none for a single one.
fn count_text(count: u32) -> Option<String> {
    (count > 1).then(|| format!("x{count}"))
}

/// Paints a tab's icon in its middle: an item's or a piece of the kit.
fn draw_tab_icon(skin: &ClaySkin, icon: &str, tab: Rect) {
    let at = Rect::new(
        tab.x + (tab.w - TAB_ICON) / 2.0,
        tab.y + (tab.h - TAB_ICON) / 2.0 - 2.0,
        TAB_ICON,
        TAB_ICON,
    );
    match skin.items.get(icon) {
        Some(texture) => draw_icon(texture, at, 1.0),
        None => draw_piece(skin, icon, at, 1.0),
    }
}

fn draw_tool_row(skin: &ClaySkin, tool: &super::frame::UiTool, rect: Rect) {
    sunk(rect, true, |held| {
        draw_tool_row_body(skin, tool, rect, held)
    });
}

fn draw_tool_row_body(skin: &ClaySkin, tool: &super::frame::UiTool, rect: Rect, held: bool) {
    let ink = rgb(skin.palette.ink, 1.0);
    let umber = rgb(skin.palette.umber, 1.0);
    draw_piece(
        skin,
        if held { "shop_row_pressed" } else { "shop_row" },
        rect,
        1.0,
    );
    let icon_at = row_icon(rect);
    let side = icon_at.w;
    if let Some(texture) = skin.items.get(&tool.icon) {
        draw_icon(texture, icon_at, 1.0);
    }
    let text_x = icon_at.x + side + 12.0;
    let mut count_width = None;
    if let Some(count) = count_text(tool.count) {
        let width = text_width(skin, &count, 26.0);
        draw_label(
            skin,
            &count,
            (
                rect.x + rect.w - 16.0 - width,
                rect.y + (rect.h - 26.0) / 2.0,
            ),
            26.0,
            ink,
            ink,
            0.0,
        );
        count_width = Some(width);
    }
    let room = tool_room(rect, text_x, count_width);
    let level = tr_with("pack.level", &[("tier", &tool.tier.to_string())]);
    draw_text_pair(
        skin,
        (&tool.name, 24.0, ink),
        (&level, 17.0, umber),
        Rect::new(text_x, rect.y + 4.0, room, rect.h - 10.0),
    );
}

/// Paints the card that tells about the item in the picked slot, or how to pick one.
fn draw_info(skin: &ClaySkin, frame: &UiFrame, picked: Option<usize>, rect: Rect) {
    let ink = rgb(skin.palette.ink, 1.0);
    let umber = rgb(skin.palette.umber, 1.0);
    draw_piece(skin, "shop_row", rect, 1.0);
    let stack = picked
        .and_then(|slot| frame.slots.get(slot))
        .and_then(Option::as_ref);
    let Some(stack) = stack else {
        centred(skin, &tr("pack.info.hint"), rect, 16.0, umber, umber);
        return;
    };
    let icon_at = row_icon(rect);
    if let Some(texture) = skin.items.get(&stack.item) {
        draw_icon(texture, icon_at, 1.0);
    }
    let text_x = icon_at.x + icon_at.w + 12.0;
    let rarity = tr(stack.rarity.label_key());
    let count = tr_with("pack.info.have", &[("count", &stack.count.to_string())]);
    let detail = format!("{rarity} - {count}");
    draw_text_pair(
        skin,
        (&stack.name, 24.0, ink),
        (&detail, 17.0, umber),
        Rect::new(
            text_x,
            rect.y + 4.0,
            rect.right() - 16.0 - text_x,
            rect.h - 10.0,
        ),
    );
}

/// Paints the open inventory panel for `frame`, in the middle of the screen.
pub(crate) fn draw_pack(
    skin: &ClaySkin,
    hud: &ClayHud,
    frame: &UiFrame,
    layout: &HudLayout,
    draw_slots: impl FnOnce(&HudLayout),
) {
    let pack = PackLayout::new(
        screen_width(),
        screen_height(),
        frame.slots.len(),
        frame.tools.len(),
    );
    let ink = rgb(skin.palette.ink, 1.0);
    let cream = rgb(skin.palette.cream, 1.0);
    draw_piece(skin, "hotbar", pack.panel, 1.0);
    for (tab, rect, key, icon) in [
        (
            PackTab::Items,
            pack.items,
            "pack.tab.items",
            "backpack_closed",
        ),
        (PackTab::Tools, pack.tools, "pack.tab.tools", "flint_axe"),
        (PackTab::Build, pack.build, "pack.tab.build", BUILD_ICON),
    ] {
        let name = tr(key);
        let name = name.as_str();
        sunk(rect, true, |held| {
            let piece = if held {
                "shop_row_pressed"
            } else if hud.pack_tab == tab {
                "shop_row_selected"
            } else {
                "shop_row"
            };
            draw_piece(skin, piece, rect, 1.0);
            if rect.w < ICON_TAB {
                draw_tab_icon(skin, icon, rect);
            } else {
                let size = tab_text_size(text_width(skin, name, 24.0), rect.w);
                centred(skin, name, rect, size, ink, ink);
            }
            if tab == PackTab::Build {
                let mark = super::combat_draw::alert_on(rect, 26.0);
                super::combat_draw::draw_alert(skin, hud.news.0 as u32, mark);
            }
        });
    }
    sunk(pack.close, true, |_| {
        draw_piece(skin, "close", pack.close, 1.0);
    });
    match hud.pack_tab {
        PackTab::Items => {
            let mut slots = layout.clone();
            slots.slot = pack.slot;
            slots.slots = pack.slots.clone();
            draw_slots(&slots);
            draw_info(skin, frame, hud.picked, pack.info);
        }
        PackTab::Tools => {
            if frame.tools.is_empty() {
                centred(skin, &tr("pack.no_tools"), pack.content, 22.0, cream, ink);
            }
            for (tool, rect) in frame.tools.iter().zip(&pack.tool_rows) {
                draw_tool_row(skin, tool, *rect);
            }
        }
        PackTab::Build => {}
    }
}

#[cfg(test)]
#[path = "pack_draw.test.rs"]
mod tests;
