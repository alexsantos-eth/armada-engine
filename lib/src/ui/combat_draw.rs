use iso::combat::Ailment;
use macroquad::prelude::*;

use super::draw::{draw_icon, draw_label, draw_piece, draw_stamp, rgb, sunk, text_width};
use super::menu_draw::draw_preview;
use super::pack::PackLayout;
use super::shop::centred;
use super::skin::{ClaySkin, Palette};
use super::tally::{TALLY_GAP, TALLY_ICON, draw_tally, tally_width};
use super::text::{Align, TextBlock, draw_text_in};
use crate::assets::sprites::SpriteAtlas;
use crate::combat::{
    Bar, BuildFoot, BuildRow, Card, CardIcon, Floating, MenuLayout, PlaceLayout, Placing, Price,
    Tone, xp_rect,
};

/// The fill of a health bar and of the experience bar, pieces of the kit.
const LIFE: &str = "progress_life";
const XP: &str = "progress_xp";
/// The ink left round a bar's fill.
const INSET: f32 = 2.0;
/// Share of a key's shorter side the arrow that turns the page takes.
const ARROW_SHARE: f32 = 0.6;
/// The height a one-line description takes, kept free under the name even when it is hidden.
const ABOUT_LINE: f32 = 15.0;
/// The widest the picture of a row gets.
const PICTURE_MAX: f32 = 84.0;

/// How thick the outline of a number is against its height.
const NUMBER_STROKE: f32 = 0.11;
/// The height of the word over a critical number and how far over it goes, against the number's.
const CRITICAL_SHARE: f32 = 0.56;
const CRITICAL_OVER: f32 = 0.78;

/// The length of a bar's fill: `share` of the room inside its ink, never below a sliver while it holds anything.
fn fill_width(width: f32, share: f32) -> f32 {
    let room = width - 2.0 * INSET;
    let share = share.clamp(0.0, 1.0);
    if share <= 0.0 {
        0.0
    } else {
        (room * share).max(3.0).min(room)
    }
}

fn draw_bar(skin: &ClaySkin, rect: Rect, share: f32, fill: &str) {
    draw_piece(skin, "progress", rect, 1.0);
    let width = fill_width(rect.w, share);
    if width > 0.0 {
        draw_piece(
            skin,
            fill,
            Rect::new(rect.x + INSET, rect.y + INSET, width, rect.h - 2.0 * INSET),
            1.0,
        );
    }
}

/// The bead of the kit that tells of `ailment`.
const fn bead_of(ailment: Ailment) -> &'static str {
    match ailment {
        Ailment::Burn => "ail_burn",
        Ailment::Venom => "ail_venom",
        Ailment::Daze => "ail_daze",
    }
}

/// Paints over the hurt figures their health and what ails them.
pub(crate) fn draw_bars(skin: &ClaySkin, bars: &[Bar]) {
    for bar in bars {
        if let Some(share) = bar.share {
            draw_bar(skin, bar.rect(), share, LIFE);
        }
        if let Some(ailment) = bar.ailment {
            draw_piece(skin, bead_of(ailment), bar.bead(), 1.0);
        }
    }
}

/// The colour of the numbers of `tone`.
const fn ink_of(palette: &Palette, tone: Tone) -> [u8; 3] {
    match tone {
        Tone::Blow => palette.cream,
        Tone::Critical => palette.gold,
        Tone::Bite(Ailment::Burn) => palette.red,
        Tone::Bite(Ailment::Venom | Ailment::Daze) => palette.leaf,
    }
}

/// Paints the damage the raiders took, each number in the air over its raider.
pub(crate) fn draw_numbers(skin: &ClaySkin, numbers: &[Floating]) {
    for one in numbers {
        let tones = (
            rgb(ink_of(&skin.palette, one.tone), 1.0),
            rgb(skin.palette.ink, 1.0),
            one.size * NUMBER_STROKE * one.scale,
        );
        let sized = (one.size, one.scale);
        draw_stamp(skin, &one.text, one.middle, sized, tones);
        if one.tone == Tone::Critical {
            let size = one.size * CRITICAL_SHARE;
            let middle = (
                one.middle.0,
                one.middle.1 - one.size * CRITICAL_OVER * one.scale,
            );
            let text = iso::i18n::tr("raid.critical");
            let tones = (tones.0, tones.1, size * NUMBER_STROKE * one.scale);
            draw_stamp(skin, &text, middle, (size, one.scale), tones);
        }
    }
}

/// Paints the experience bar along the top edge of the screen.
pub(crate) fn draw_xp(skin: &ClaySkin, share: f32) {
    draw_bar(skin, xp_rect(screen_width()), share, XP);
}

fn draw_card_icon(skin: &ClaySkin, atlas: &SpriteAtlas, icon: CardIcon, rect: Rect) {
    match icon {
        CardIcon::Item(id) => {
            if let Some(texture) = skin.items.get(id) {
                draw_icon(texture, rect, 1.0);
            }
        }
        CardIcon::Sprite(sprite) => draw_preview(atlas, sprite, rect),
    }
}

/// The square at the left of a row for its picture, in the middle of a tall one.
fn picture(rect: Rect) -> Rect {
    let side = (rect.h - 18.0).min(PICTURE_MAX);
    let top = rect.y + (rect.h - 2.0 - side) / 2.0;
    Rect::new(rect.x + 14.0, top, side, side)
}

/// Writes `prices` in a line that ends at `right` and tells where it starts.
fn draw_prices(skin: &ClaySkin, prices: &[Price], (right, line): (f32, f32)) -> f32 {
    let mut x = right;
    for price in prices.iter().rev() {
        x -= tally_width(skin, price);
        draw_tally(skin, price, (x, line));
        x -= TALLY_GAP;
    }
    x
}

fn draw_card(skin: &ClaySkin, atlas: &SpriteAtlas, card: &Card, rect: Rect, selected: bool) {
    let ink = rgb(skin.palette.ink, 1.0);
    let umber = rgb(skin.palette.umber, 1.0);
    sunk(rect, true, |held| {
        let piece = match (held, selected) {
            (true, _) => "shop_row_pressed",
            (false, true) => "shop_row_selected",
            (false, false) => "shop_row",
        };
        draw_piece(skin, piece, rect, 1.0);
        let icon = picture(rect);
        draw_card_icon(skin, atlas, card.icon, icon);
        let left = icon.x + icon.w + 12.0;
        let right = rect.x + rect.w - 16.0;
        let rank = text_width(skin, &card.rank, 16.0);
        draw_label(
            skin,
            &card.rank,
            (right - rank, rect.y + 11.0),
            16.0,
            umber,
            umber,
            0.0,
        );
        let room = Rect::new(left, rect.y + 7.0, right - left, rect.h - 18.0);
        let about = TextBlock::fit(skin, &card.about, 17.0, (room.w, room.h - 27.0));
        let beside = room.w - rank - 10.0;
        let name = TextBlock::fit(
            skin,
            &card.name,
            24.0,
            (beside, room.h - about.height() - 3.0),
        );
        let tall = name.height() + 3.0 + about.height();
        let top = room.y + (room.h - tall) / 2.0;
        let under = top + name.height() + 3.0;
        name.draw(skin, Rect { y: top, ..room }, Align::Left, (ink, ink, 0.0));
        about.draw(
            skin,
            Rect { y: under, ..room },
            Align::Left,
            (umber, umber, 0.0),
        );
    });
}

/// The size of the letters of the note over the upgrade menu, what it keeps inside and outside.
const HINT_SIZE: f32 = 19.0;
const HINT_PAD: f32 = 12.0;
const HINT_GAP: f32 = 10.0;
const HINT_MARGIN: f32 = 8.0;
/// The side of the upgrade button painted at the left of the note.
const HINT_ICON: f32 = 44.0;

/// Paints the upgrade menu of a new level.
pub(crate) fn draw_level_menu(
    skin: &ClaySkin,
    atlas: &SpriteAtlas,
    (title, cards, cursor): (&str, &[Card], Option<usize>),
    (layout, hint): (&MenuLayout, Option<&str>),
) {
    let ink = rgb(skin.palette.ink, 1.0);
    let cream = rgb(skin.palette.cream, 1.0);
    draw_piece(skin, "hotbar", layout.panel, 1.0);
    let tones = (cream, ink, 2.0);
    draw_text_in(skin, (title, 30.0), layout.title, Align::Middle, tones);
    for (index, (card, rect)) in cards.iter().zip(&layout.cards).enumerate() {
        draw_card(skin, atlas, card, *rect, cursor == Some(index));
    }
    if let Some(hint) = hint {
        draw_hint(skin, hint, layout.panel);
    }
}

/// Paints the note that explains the menu, above its panel or, when there is no room, under it.
fn draw_hint(skin: &ClaySkin, hint: &str, panel: Rect) {
    let ink = rgb(skin.palette.ink, 1.0);
    let wide = (screen_width() - 2.0 * HINT_MARGIN).min(panel.w);
    let room = (wide - 3.0 * HINT_PAD - HINT_ICON, 3.0 * HINT_SIZE * 1.15);
    let text = TextBlock::fit(skin, hint, HINT_SIZE, room);
    let tall = text.height().max(HINT_ICON) + 2.0 * HINT_PAD;
    let left = (screen_width() - wide) / 2.0;
    let above = panel.y - HINT_GAP - tall;
    let top = if above >= HINT_MARGIN {
        above
    } else {
        panel.bottom() + HINT_GAP
    };
    let note = Rect::new(left, top, wide, tall);
    draw_piece(skin, "toast", note, 1.0);
    let icon = Rect::new(
        left + HINT_PAD,
        top + (tall - HINT_ICON) / 2.0,
        HINT_ICON,
        HINT_ICON,
    );
    draw_piece(skin, "raise", icon, 1.0);
    let at = Rect::new(
        icon.right() + HINT_PAD,
        top + (tall - text.height()) / 2.0,
        room.0,
        text.height(),
    );
    text.draw(skin, at, Align::Left, (ink, ink, 0.0));
}

/// The side of a mark that counts, and of the one on the button that builds.
const ALERT: f32 = 26.0;
const PLACE_ALERT: f32 = 34.0;
/// The most a mark counts up to.
const ALERT_MOST: u32 = 99;

/// Where the mark of `side` that counts something goes over the top left corner of `rect`.
pub(crate) fn alert_on(rect: Rect, side: f32) -> Rect {
    Rect::new(rect.x - side * 0.25, rect.y - side * 0.25, side, side)
}

/// What a mark that counts `count` says.
fn alert_text(count: u32) -> String {
    if count > ALERT_MOST {
        format!("{ALERT_MOST}+")
    } else {
        count.to_string()
    }
}

/// Paints the mark that says how many there are; nothing for none.
pub(crate) fn draw_alert(skin: &ClaySkin, count: u32, rect: Rect) {
    if count == 0 {
        return;
    }
    let ink = rgb(skin.palette.ink, 1.0);
    let cream = rgb(skin.palette.cream, 1.0);
    let text = alert_text(count);
    let size = rect.h * if text.len() > 2 { 0.46 } else { 0.62 };
    draw_piece(skin, "alert", rect, 1.0);
    centred(skin, &text, rect, size, cream, ink);
}

fn draw_build_row(skin: &ClaySkin, atlas: &SpriteAtlas, row: &BuildRow, rect: Rect) {
    let ink = rgb(skin.palette.ink, 1.0);
    let umber = rgb(skin.palette.umber, 1.0);
    sunk(rect, row.ready, |held| {
        let piece = match (held, row.ready) {
            (true, _) => "shop_row_pressed",
            (false, true) => "shop_row",
            (false, false) => "shop_row_disabled",
        };
        draw_piece(skin, piece, rect, 1.0);
        let icon = picture(rect);
        let inset = ((rect.h - 46.0) / 2.0).clamp(2.0, 8.0);
        match row.icon.as_ref().and_then(|id| skin.items.get(id)) {
            Some(texture) => draw_icon(texture, icon, 1.0),
            None => draw_preview(atlas, &row.sprite, icon),
        }
        draw_alert(skin, row.count, alert_on(icon, ALERT));
        let left = icon.x + icon.w + 10.0;
        let mut right = rect.x + rect.w - 14.0;
        if !row.tag.is_empty() {
            let width = text_width(skin, &row.tag, 15.0);
            draw_label(
                skin,
                &row.tag,
                (right - width, rect.y + inset + 4.0),
                15.0,
                umber,
                umber,
                0.0,
            );
            right -= width + 8.0;
        }
        let line = rect.y + rect.h - TALLY_ICON - inset;
        let x = draw_prices(skin, &row.prices, (rect.x + rect.w - 14.0, line));
        let room = Rect::new(left, rect.y + 4.0, right - left, rect.h - 10.0);
        let one = TextBlock::fit(skin, &row.name, 22.0, (room.w, room.h));
        let about = TextBlock::fit(skin, &row.about, 15.0, (x - left, room.h - 24.0));
        let fits = !row.about.is_empty()
            && about.height() <= room.h - one.height() - 4.0
            && about.width(skin) <= x - left;
        let shown = if fits { about.height() } else { ABOUT_LINE };
        let tall = room.h - shown;
        let name = TextBlock::fit(skin, &row.name, 22.0, (room.w, tall));
        let spare = (tall - name.height()).max(0.0) / 3.0;
        let (top, under) = (room.y + spare, room.y + room.h - about.height() - spare);
        name.draw(skin, Rect { y: top, ..room }, Align::Left, (ink, ink, 0.0));
        if fits {
            about.draw(
                skin,
                Rect { y: under, ..room },
                Align::Left,
                (umber, umber, 0.0),
            );
        }
    });
}

/// The square of the arrow in the middle of the key `rect`.
fn arrow_on(rect: Rect) -> Rect {
    let side = rect.w.min(rect.h) * ARROW_SHARE;
    let (x, y) = (rect.center().x - side / 2.0, rect.center().y - side / 2.0);
    Rect::new(x, y, side, side)
}

/// Paints the build list over the backpack's panel.
pub(crate) fn draw_builds(
    skin: &ClaySkin,
    atlas: &SpriteAtlas,
    (rows, foot): (&[BuildRow], BuildFoot),
    pack: &PackLayout,
) {
    for (row, rect) in rows.iter().zip(&pack.build_rows) {
        draw_build_row(skin, atlas, row, *rect);
    }
    let ink = rgb(skin.palette.ink, 1.0);
    let key = |rect: Rect, text: &str| {
        sunk(rect, true, |held| {
            draw_piece(skin, if held { "key_pressed" } else { "key" }, rect, 1.0);
            centred(skin, text, rect, 20.0, ink, ink);
        });
    };
    if foot.back {
        key(pack.build_back, &iso::i18n::tr("build.back"));
    }
    if foot.pages > 1 {
        let turn = |rect: Rect, arrow: &str| {
            sunk(rect, true, |held| {
                draw_piece(skin, if held { "key_pressed" } else { "key" }, rect, 1.0);
                draw_piece(skin, arrow, arrow_on(rect), 1.0);
            });
        };
        turn(pack.build_less, "page_less");
        turn(pack.build_more, "page_more");
        let between = Rect::new(
            pack.build_less.right(),
            pack.build_less.y,
            pack.build_more.x - pack.build_less.right(),
            pack.build_less.h,
        );
        let cream = rgb(skin.palette.cream, 1.0);
        let page = format!("{}/{}", foot.page + 1, foot.pages);
        centred(skin, &page, between, 20.0, cream, ink);
    }
}

/// The piece the button that builds shows: held, ready, or that it would not build there.
const fn place_piece(builds: bool, held: bool) -> &'static str {
    match (builds, held) {
        (false, _) => "place_off",
        (true, true) => "place_pressed",
        (true, false) => "place",
    }
}

/// Paints the outline of the cells it would take and the buttons that build it, change its look or give up.
pub(crate) fn draw_placing(
    skin: &ClaySkin,
    placing: &Placing,
    (left, turns): (u32, bool),
    layout: &PlaceLayout,
) {
    let cell = if placing.held.fits || placing.held.laying {
        "cell_free"
    } else {
        "cell_taken"
    };
    for mark in &placing.marks {
        draw_piece(skin, cell, *mark, 1.0);
    }
    let held = |rect: Rect| crate::game::shop::pointer_on(rect);
    let place = place_piece(
        (placing.held.fits && left > 0 && placing.held.leaving.is_none()) || placing.held.laying,
        held(layout.place),
    );
    draw_piece(skin, place, layout.place, 1.0);
    let count = if left == u32::MAX { 0 } else { left };
    draw_alert(skin, count, alert_on(layout.place, PLACE_ALERT));
    let cancel = if held(layout.cancel) {
        "cancel_pressed"
    } else {
        "cancel"
    };
    draw_piece(skin, cancel, layout.cancel, 1.0);
    if turns {
        let turn = if held(layout.turn) {
            "swap_pressed"
        } else {
            "swap"
        };
        draw_piece(skin, turn, layout.turn, 1.0);
    }
}

#[cfg(test)]
#[path = "combat_draw.test.rs"]
mod tests;
