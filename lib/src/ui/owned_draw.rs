use macroquad::prelude::*;

use super::combat_draw::{PRICE_ICON, alert_on, draw_alert};
use super::draw::{draw_icon, draw_label, draw_piece, posed, rgb, sunk, text_width};
use super::menu_draw::draw_preview;
use super::shop::centred;
use super::skin::ClaySkin;
use super::text::{Align, TextBlock, draw_text_in};
use crate::assets::sprites::SpriteAtlas;
use crate::combat::{LevelCard, LevelState, LevelsLayout, OwnedLayout, Price};

/// Milliseconds the buttons take to pop up, and how far over their size they go.
const POP_MS: f64 = 190.0;
const POP_OVER: f32 = 1.7;
/// The side of the mark that says the next level can be paid.
const READY: f32 = 24.0;
/// The space round what a column holds, the share of it its picture takes and the tallest the picture gets.
const INSET: f32 = 8.0;
const PICTURE: f32 = 0.34;
const PICTURE_MAX: f32 = 104.0;
/// The sizes of the letters of a level's name, of what it says and of an amount.
const NAME: f32 = 20.0;
const TRAIT: f32 = 16.0;
const AMOUNT: f32 = 18.0;
/// The space between two lines of a column.
const LINE: f32 = 4.0;

/// The size of the buttons `age_ms` after they came up: past it and back.
fn pop(age_ms: f64) -> f32 {
    let left = 1.0 - (age_ms / POP_MS).clamp(0.0, 1.0) as f32;
    1.0 - left * left * ((POP_OVER + 1.0) * left - POP_OVER)
}

/// Paints the buttons over something the player built; `ready` marks that its next level can be paid.
pub(crate) fn draw_owned(skin: &ClaySkin, layout: &OwnedLayout, (ready, age_ms): (u32, f64)) {
    let size = pop(age_ms).max(0.05);
    let button = |rect: Rect, plain: &str, pressed: &str, mark: u32| {
        let pivot = (rect.center().x, rect.bottom());
        posed(pivot, (size, size), 0.0, (0.0, 0.0), || {
            let held = crate::game::shop::pointer_on(rect);
            draw_piece(skin, if held { pressed } else { plain }, rect, 1.0);
            draw_alert(skin, mark, alert_on(rect, READY));
        });
    };
    if let Some(raise) = layout.raise {
        button(raise, "raise", "raise_pressed", ready);
    }
    button(layout.raze, "raze", "raze_pressed", 0);
}

/// The piece a column is painted on.
const fn column_piece(state: LevelState) -> &'static str {
    match state {
        LevelState::Had => "shop_row",
        LevelState::Next => "shop_row_selected",
        LevelState::Later => "shop_row_disabled",
    }
}

/// How `count` prices are laid out in a room `wide`: how many go side by side.
fn abreast(wide: f32, count: usize) -> usize {
    let one = PRICE_ICON + 30.0;
    ((wide / one) as usize).clamp(1, count.max(1))
}

/// Writes `prices` at the foot of `room`, in as many rows as they need; tells how tall they are.
fn draw_costs(skin: &ClaySkin, prices: &[Price], room: Rect) -> f32 {
    let ink = rgb(skin.palette.ink, 1.0);
    let red = rgb(skin.palette.red, 1.0);
    let row = PRICE_ICON + LINE;
    let side_by_side = abreast(room.w, prices.len());
    let rows = prices.chunks(side_by_side);
    let tall = rows.len() as f32 * row;
    for (index, line) in rows.enumerate() {
        let cell = room.w / line.len() as f32;
        let top = room.bottom() - tall + index as f32 * row;
        for (place, price) in line.iter().enumerate() {
            let text = price.amount.to_string();
            let wide = PRICE_ICON + 3.0 + text_width(skin, &text, AMOUNT);
            let left = room.x + place as f32 * cell + (cell - wide) / 2.0;
            if let Some(texture) = skin.items.get(&price.item) {
                draw_icon(texture, Rect::new(left, top, PRICE_ICON, PRICE_ICON), 1.0);
            }
            let fill = if price.covered { ink } else { red };
            let at = (left + PRICE_ICON + 3.0, top + 2.0);
            draw_label(skin, &text, at, AMOUNT, fill, fill, 0.0);
        }
    }
    tall
}

fn draw_column(skin: &ClaySkin, atlas: &SpriteAtlas, card: &LevelCard, rect: Rect) {
    let ink = rgb(skin.palette.ink, 1.0);
    let umber = rgb(skin.palette.umber, 1.0);
    draw_piece(skin, column_piece(card.state), rect, 1.0);
    let room = Rect::new(
        rect.x + INSET,
        rect.y + INSET,
        rect.w - 2.0 * INSET,
        rect.h - 2.0 * INSET - 4.0,
    );
    let name = Rect::new(room.x, room.y, room.w, NAME + LINE);
    draw_text_in(
        skin,
        (&card.name, NAME),
        name,
        Align::Middle,
        (ink, ink, 0.0),
    );
    let side = (rect.h * PICTURE).min(PICTURE_MAX).min(room.w);
    let picture = Rect::new(room.center().x - side / 2.0, name.bottom(), side, side);
    draw_preview(atlas, &card.sprite, picture);
    let foot = if card.state == LevelState::Had {
        let had = iso::i18n::tr("levels.had");
        let text = TextBlock::fit(skin, &had, TRAIT, (room.w, 2.0 * TRAIT * 1.15));
        let tall = text.height() + LINE;
        let at = Rect::new(room.x, room.bottom() - tall, room.w, tall);
        text.draw(skin, at, Align::Middle, (ink, ink, 0.0));
        tall
    } else {
        draw_costs(skin, &card.prices, room)
    };
    let mut top = picture.bottom() + LINE;
    let left = room.bottom() - foot - LINE - top;
    let each = left / card.traits.len().max(1) as f32;
    for text in &card.traits {
        let block = TextBlock::fit(skin, text, TRAIT, (room.w, each.max(TRAIT) - LINE));
        let at = Rect::new(room.x, top, room.w, block.height());
        block.draw(skin, at, Align::Middle, (umber, umber, 0.0));
        top += block.height() + LINE;
    }
}

/// What the button that raises it says, and whether it can be pressed.
fn raise_text(cards: &[LevelCard]) -> (&'static str, bool) {
    let next = cards.iter().find(|card| card.state == LevelState::Next);
    match next {
        None => ("build.top", false),
        Some(card) if card.prices.iter().all(|price| price.covered) => ("levels.raise", true),
        Some(_) => ("build.short", false),
    }
}

/// Paints the dialog of the levels of what is called `title`.
pub(crate) fn draw_levels(
    skin: &ClaySkin,
    atlas: &SpriteAtlas,
    (title, cards): (&str, &[LevelCard]),
    layout: &LevelsLayout,
) {
    let ink = rgb(skin.palette.ink, 1.0);
    let cream = rgb(skin.palette.cream, 1.0);
    draw_piece(skin, "hotbar", layout.panel, 1.0);
    let beside = layout.title.right() - layout.close.x + LINE;
    let room = Rect {
        x: layout.title.x + beside,
        w: layout.title.w - 2.0 * beside,
        ..layout.title
    };
    let tones = (cream, ink, 2.0);
    draw_text_in(skin, (title, 28.0), room, Align::Middle, tones);
    for (card, rect) in cards.iter().zip(&layout.columns) {
        draw_column(skin, atlas, card, *rect);
    }
    let (text, ready) = raise_text(cards);
    sunk(layout.raise, ready, |held| {
        let piece = match (ready, held) {
            (false, _) => "key",
            (true, true) => "key_accent_pressed",
            (true, false) => "key_accent",
        };
        draw_piece(skin, piece, layout.raise, 1.0);
        centred(skin, &iso::i18n::tr(text), layout.raise, 22.0, ink, ink);
    });
    sunk(layout.close, true, |_| {
        draw_piece(skin, "badge", layout.close, 1.0);
        centred(skin, "X", layout.close, 22.0, ink, ink);
    });
}

#[cfg(test)]
#[path = "owned_draw.test.rs"]
mod tests;
