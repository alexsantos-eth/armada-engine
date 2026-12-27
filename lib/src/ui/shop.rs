use iso::economy::MerchantKind;
use macroquad::prelude::*;

use super::draw::{draw_icon, draw_label, draw_piece, fit_size, rgb, sunk, sunk_while, text_width};
use super::frame::ShopFrame;
use super::skin::ClaySkin;
use crate::shop::{MarketMark, ShopLayout, ShopRow, Tab, mark_pose, mark_rect};
use iso::i18n::tr;

/// Writes `text` centred on a rectangle.
pub(super) fn centred(skin: &ClaySkin, text: &str, rect: Rect, size: f32, fill: Color, ink: Color) {
    let width = text_width(skin, text, size);
    draw_label(
        skin,
        text,
        centred_origin(rect, width, size),
        size,
        fill,
        ink,
        0.0,
    );
}

/// Top-left of a line `width` wide and `size` tall centred on `rect`.
pub(super) fn centred_origin(rect: Rect, width: f32, size: f32) -> (f32, f32) {
    (
        rect.x + (rect.w - width) / 2.0,
        rect.y + (rect.h - size) / 2.0,
    )
}

/// The square an item's icon takes at the left of a row.
pub(super) fn row_icon(rect: Rect) -> Rect {
    let side = rect.h - 14.0;
    Rect::new(rect.x + 14.0, rect.y + 7.0, side, side)
}

/// The piece a row of the shop is painted with.
fn row_piece(selected: bool, enabled: bool) -> &'static str {
    if selected && enabled {
        "shop_row_selected"
    } else if enabled {
        "shop_row"
    } else {
        "shop_row_disabled"
    }
}

/// The piece a tab is painted with.
fn tab_piece(active: bool) -> &'static str {
    if active {
        "shop_row_selected"
    } else {
        "shop_row"
    }
}

/// Room kept clear on each side of a tab's name.
const TAB_PAD: f32 = 16.0;

/// What an empty tab says.
fn empty_note(tab: Tab) -> String {
    tr(match tab {
        Tab::Sell => "shop.empty.sell",
        Tab::Buy => "shop.empty.buy",
    })
}

/// The room for a row's name and detail between its icon and its price, never under 40.
fn text_room(right: f32, price_width: f32, text_x: f32) -> f32 {
    (right - price_width - 10.0 - text_x).max(40.0)
}

/// Gap between a coin and the number beside it.
const COIN_GAP: f32 = 10.0;
/// The coin beside a price in a row.
const COIN_SIDE: f32 = 26.0;

/// How wide a coin of `side` and `text` are together.
fn coin_width(skin: &ClaySkin, text: &str, side: f32) -> f32 {
    coin_span(side, text_width(skin, text, side * 0.82))
}

/// A coin of `side` and a number `text` wide, side by side.
fn coin_span(side: f32, text: f32) -> f32 {
    side + COIN_GAP + text
}

/// The coin icon with `text` beside it, from `(x, top)`, the text in `fill`.
fn coin_and_text(skin: &ClaySkin, text: &str, (x, top): (f32, f32), side: f32, fill: Color) {
    let ink = rgb(skin.palette.ink, 1.0);
    draw_piece(skin, "coin", Rect::new(x, top, side, side), 1.0);
    let size = side * 0.82;
    draw_label(
        skin,
        text,
        (x + side + COIN_GAP, top + (side - size) / 2.0),
        size,
        fill,
        ink,
        0.0,
    );
}

fn draw_row(skin: &ClaySkin, row: &ShopRow, rect: Rect, selected: bool) {
    sunk(rect, row.enabled, |held| {
        draw_row_body(skin, row, rect, selected, held)
    });
}

fn draw_row_body(skin: &ClaySkin, row: &ShopRow, rect: Rect, selected: bool, held: bool) {
    let ink = rgb(skin.palette.ink, 1.0);
    let umber = rgb(skin.palette.umber, 1.0);
    let red = rgb(skin.palette.red, 1.0);
    let piece = if held {
        "shop_row_pressed"
    } else {
        row_piece(selected, row.enabled)
    };
    draw_piece(skin, piece, rect, 1.0);
    let icon_at = row_icon(rect);
    let side = icon_at.w;
    if let Some(texture) = skin.items.get(&row.icon) {
        draw_icon(texture, icon_at, 1.0);
    }
    let text_x = icon_at.x + side + 12.0;
    let price = row.coins.to_string();
    let right = rect.x + rect.w - 16.0;
    let width = coin_width(skin, &price, COIN_SIDE);
    let room = text_room(right, width, text_x);
    let name_size = fit_size(skin, &row.name, 24.0, room);
    draw_label(
        skin,
        &row.name,
        (text_x, rect.y + 7.0),
        name_size,
        ink,
        ink,
        0.0,
    );
    let detail_size = fit_size(skin, &row.detail, 17.0, room);
    draw_label(
        skin,
        &row.detail,
        (text_x, rect.y + 33.0),
        detail_size,
        umber,
        umber,
        0.0,
    );
    let mut top = rect.y + (rect.h - COIN_SIDE) / 2.0;
    if let Some(note) = row.note.filter(|_| !row.enabled) {
        let note_width = text_width(skin, note, 17.0);
        draw_label(
            skin,
            note,
            (right - note_width, rect.y + 5.0),
            17.0,
            red,
            red,
            0.0,
        );
        top = rect.y + rect.h - COIN_SIDE - 5.0;
    }
    coin_and_text(skin, &price, (right - width, top), COIN_SIDE, ink);
}

/// Paints the open shop over the game: a dim backdrop, the panel with its tabs, the visible rows.
pub(crate) fn draw_shop(skin: &ClaySkin, frame: &ShopFrame, layout: &ShopLayout) {
    let ink = rgb(skin.palette.ink, 1.0);
    let cream = rgb(skin.palette.cream, 1.0);
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::new(0.04, 0.03, 0.02, 0.45),
    );
    draw_piece(skin, "hotbar", layout.panel, 1.0);
    let wide = Rect::new(
        layout.sell.x,
        layout.sell.y,
        layout.close.x - 10.0 - layout.sell.x,
        layout.sell.h,
    );
    let tabs: &[(Tab, Rect, &str)] = match frame.kind {
        MerchantKind::Market => &[
            (Tab::Sell, layout.sell, "shop.tab.sell"),
            (Tab::Buy, layout.buy, "shop.tab.buy"),
        ],
        MerchantKind::Smithy => &[(Tab::Buy, wide, "shop.tab.tools")],
    };
    for &(tab, rect, key) in tabs {
        let name = tr(key);
        let name = name.as_str();
        let active = frame.tab == tab;
        sunk_while(rect, true, frame.pressed == Some(tab), |held| {
            let piece = if held {
                "shop_row_pressed"
            } else {
                tab_piece(active)
            };
            draw_piece(skin, piece, rect, 1.0);
            let size = fit_size(skin, name, 24.0, rect.w - 2.0 * TAB_PAD);
            centred(skin, name, rect, size, ink, ink);
        });
    }
    sunk(layout.close, true, |_| {
        draw_piece(skin, "badge", layout.close, 1.0);
        centred(skin, "X", layout.close, 22.0, ink, ink);
    });
    if frame.rows.is_empty() {
        let empty = empty_note(frame.tab);
        let area = layout.rows.first().copied().unwrap_or(layout.panel);
        centred(skin, &empty, area, 22.0, cream, ink);
    }
    for (slot, rect) in layout.rows.iter().enumerate() {
        let index = layout.first + slot;
        let Some(row) = frame.rows.get(index) else {
            break;
        };
        draw_row(skin, row, *rect, index == frame.cursor);
    }
    coin_and_text(
        skin,
        &frame.coins.to_string(),
        (layout.footer.x + 4.0, layout.footer.y + 2.0),
        30.0,
        cream,
    );
}

/// The icon floating over the market in reach (or the hand over the wreck), bobbing and pulsing.
pub(crate) fn draw_market_marks(skin: &ClaySkin, marks: &[MarketMark], clock_ms: f64) {
    for mark in marks.iter().filter(|mark| mark.near || mark.always) {
        let pose = mark_pose(clock_ms, mark.at.0 * 0.013, mark.near);
        let mut shape = mark_rect(mark);
        shape.y -= pose.lift;
        let centre = shape.center();
        let side = shape.w * pose.scale;
        draw_piece(
            skin,
            mark.piece,
            Rect::new(centre.x - side / 2.0, centre.y - side / 2.0, side, side),
            1.0,
        );
    }
}

/// The wallet in the top-left corner, right of the clock button: a rounded paper tag with the coin.
pub(crate) fn draw_wallet(skin: &ClaySkin, coins: u64) {
    let text = coins.to_string();
    let width = coin_width(skin, &text, 30.0) + 36.0;
    let (x, y) = super::layout::wallet_origin(50.0);
    let rect = Rect::new(x, y, width, 50.0);
    draw_piece(skin, "shop_row", rect, 1.0);
    coin_and_text(
        skin,
        &text,
        (rect.x + 18.0, rect.y + 10.0),
        30.0,
        rgb(skin.palette.ink, 1.0),
    );
}

/// The next upgrade the player is saving for, as the goal tag shows it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GoalView {
    /// The tool's icon, by tool id.
    pub(crate) icon: String,
    pub(crate) name: String,
    /// Coins in the wallet, capped at the price.
    pub(crate) have: u64,
    pub(crate) price: u64,
    /// The share of the price the wallet covers, `0.0..=1.0`.
    pub(crate) share: f32,
}

/// Where the goal tag's parts sit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct GoalLayout {
    pub(super) tag: Rect,
    pub(super) icon: Rect,
    pub(super) text: (f32, f32),
    pub(super) bar: Rect,
}

/// The goal tag under the wallet's tag, which starts at `wallet` and is `wallet_height` tall.
pub(super) fn goal_layout(wallet: (f32, f32), wallet_height: f32) -> GoalLayout {
    let tag = Rect::new(wallet.0, wallet.1 + wallet_height + 6.0, 214.0, 50.0);
    let icon = Rect::new(tag.x + 8.0, tag.y + 6.0, 38.0, 38.0);
    let text = (icon.x + icon.w + 8.0, tag.y + 6.0);
    let bar = Rect::new(text.0, tag.y + 29.0, tag.w - (text.0 - tag.x) - 14.0, 10.0);
    GoalLayout {
        tag,
        icon,
        text,
        bar,
    }
}

/// Paints the goal tag: the tool, what the wallet holds of its price, and a bar that fills as it nears.
pub(crate) fn draw_goal(skin: &ClaySkin, goal: &GoalView) {
    let (x, y) = super::layout::wallet_origin(50.0);
    let layout = goal_layout((x, y), 50.0);
    let ink = rgb(skin.palette.ink, 1.0);
    draw_piece(skin, "shop_row", layout.tag, 1.0);
    if let Some(texture) = skin.items.get(&goal.icon) {
        draw_icon(texture, layout.icon, 1.0);
    }
    let count = format!("{}/{}", goal.have, goal.price);
    let size = 14.0;
    let count_width = text_width(skin, &count, size);
    let name = fit_size(skin, &goal.name, size, layout.bar.w - count_width - 8.0);
    draw_label(skin, &goal.name, layout.text, name, ink, ink, 0.0);
    draw_label(
        skin,
        &count,
        (layout.bar.x + layout.bar.w - count_width, layout.text.1),
        size,
        ink,
        ink,
        0.0,
    );
    draw_piece(skin, "progress", layout.bar, 1.0);
    let inset = 2.0;
    let filled = (layout.bar.w - 2.0 * inset) * goal.share.clamp(0.0, 1.0);
    if filled > 0.0 {
        draw_piece(
            skin,
            "progress_fill",
            Rect::new(
                layout.bar.x + inset,
                layout.bar.y + inset,
                filled,
                layout.bar.h - 2.0 * inset,
            ),
            1.0,
        );
    }
}

#[cfg(test)]
#[path = "shop.test.rs"]
mod tests;
