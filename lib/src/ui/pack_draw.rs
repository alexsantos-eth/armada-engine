//! Paints the mobile inventory panel with the kit: the umber panel, the two tabs, the close button
//! and then the slots or the tool rows.

use macroquad::prelude::*;

use super::draw::{draw_icon, draw_label, draw_piece, fit_size, rgb, sunk, text_width};
use super::frame::UiFrame;
use super::hud::ClayHud;
use super::layout::HudLayout;
use super::pack::{PackLayout, PackTab};
use super::shop::{centred, row_icon};
use super::skin::ClaySkin;
use iso::i18n::{tr, tr_with};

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
    let name_size = fit_size(skin, &tool.name, 24.0, room);
    draw_label(
        skin,
        &tool.name,
        (text_x, rect.y + 7.0),
        name_size,
        ink,
        ink,
        0.0,
    );
    let level = tr_with("pack.level", &[("tier", &tool.tier.to_string())]);
    draw_label(
        skin,
        &level,
        (text_x, rect.y + 33.0),
        17.0,
        umber,
        umber,
        0.0,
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
    for (tab, rect, key) in [
        (PackTab::Items, pack.items, "pack.tab.items"),
        (PackTab::Tools, pack.tools, "pack.tab.tools"),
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
            // The long name gets a smaller size so it stays inside its tab on a narrow phone.
            let size = tab_text_size(text_width(skin, name, 24.0), rect.w);
            centred(skin, name, rect, size, ink, ink);
        });
    }
    sunk(pack.close, true, |_| {
        draw_piece(skin, "badge", pack.close, 1.0);
        centred(skin, "X", pack.close, 22.0, ink, ink);
    });
    match hud.pack_tab {
        PackTab::Items => {
            let mut slots = layout.clone();
            slots.slot = pack.slot;
            slots.slots = pack.slots;
            draw_slots(&slots);
        }
        PackTab::Tools => {
            if frame.tools.is_empty() {
                centred(skin, &tr("pack.no_tools"), pack.content, 22.0, cream, ink);
            }
            for (tool, rect) in frame.tools.iter().zip(&pack.tool_rows) {
                draw_tool_row(skin, tool, *rect);
            }
        }
    }
}

#[cfg(test)]
#[path = "pack_draw.test.rs"]
mod tests;
