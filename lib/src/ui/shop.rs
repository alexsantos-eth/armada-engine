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

pub(crate) fn draw_wallet(skin: &ClaySkin, coins: u64, goal: Option<&GoalView>) {
    let text = coins.to_string();
    let layout = wallet_layout(coin_width(skin, &text, 30.0), goal.is_some());
    draw_piece(skin, "shop_row", layout.tag, 1.0);
    coin_and_text(
        skin,
        &text,
        (layout.coin.x, layout.coin.y),
        30.0,
        rgb(skin.palette.ink, 1.0),
    );
    let Some(goal) = goal else {
        return;
    };
    if let Some(texture) = skin.items.get(&goal.icon) {
        draw_icon(texture, layout.icon, 1.0);
    }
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

/// The next upgrade the player is saving for, as the wallet tag shows it: its icon and a fill bar.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GoalView {
    /// The tool's icon, by tool id.
    pub(crate) icon: String,
    /// The share of the price the wallet covers, `0.0..=1.0`.
    pub(crate) share: f32,
}

/// Where the wallet tag's parts sit: the coin and count, and with a goal its icon and fill bar.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct WalletLayout {
    pub(super) tag: Rect,
    pub(super) coin: Rect,
    pub(super) icon: Rect,
    pub(super) bar: Rect,
}

/// The wallet tag for a coin and number `count_width` wide; a goal adds its icon at the right.
pub(super) fn wallet_layout(count_width: f32, goal: bool) -> WalletLayout {
    let height = if goal { 60.0 } else { 50.0 };
    let (x, y) = super::layout::wallet_origin(height);
    let body = count_width + 36.0;
    let width = if goal { body + 42.0 } else { body };
    let tag = Rect::new(x, y, width, height);
    let coin_top = if goal { 8.0 } else { 10.0 };
    let coin = Rect::new(tag.x + 18.0, tag.y + coin_top, 30.0, 30.0);
    let icon = Rect::new(tag.x + body - 2.0, tag.y + 10.0, 34.0, 34.0);
    let bar = Rect::new(tag.x + 18.0, tag.y + 43.0, body - 36.0, 8.0);
    WalletLayout {
        tag,
        coin,
        icon,
        bar,
    }
}

#[cfg(test)]
#[path = "shop.test.rs"]
mod tests;
