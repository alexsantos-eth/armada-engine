//! Paints the maker's menus with the kit: the gear, the umber panel, the paper chips, the gold-lit
//! tiles with the sprite of what they stand for, the search field, the switches and the on-screen
//! keys.

use iso::assets::SpriteLayout;
use macroquad::prelude::*;

use super::draw::{draw_label, draw_piece, fit_size, posed, rgb, text_width};
use super::shop::centred_origin;
use super::skin::ClaySkin;
use crate::assets::sprites::SpriteAtlas;
use crate::maker::menu::{Look, Widget};

/// How tall the text of a label is.
const LABEL: f32 = 20.0;
/// The room kept around what a widget holds.
const INSET: f32 = 10.0;

/// Draws `sprite` as large as fits in `rect`, centred, with its own proportions.
fn draw_preview(atlas: &SpriteAtlas, sprite: &str, rect: Rect) {
    let Some(asset) = atlas.asset(sprite) else {
        return;
    };
    let (frame_width, frame_height) = (asset.frame.width as f32, asset.frame.height as f32);
    if frame_width <= 0.0 || frame_height <= 0.0 {
        return;
    }
    let fitted = preview_rect((frame_width, frame_height), rect);
    atlas.draw(
        asset.texture,
        asset.frame,
        SpriteLayout {
            x: f64::from(fitted.x),
            y: f64::from(fitted.y),
            width: f64::from(fitted.w),
            height: f64::from(fitted.h),
        },
        WHITE,
    );
}

/// The largest rect of a `frame` size's proportions that fits in `rect`, centred.
fn preview_rect(frame: (f32, f32), rect: Rect) -> Rect {
    let scale = (rect.w / frame.0).min(rect.h / frame.1);
    let (width, height) = (frame.0 * scale, frame.1 * scale);
    Rect::new(
        rect.x + (rect.w - width) / 2.0,
        rect.y + (rect.h - height) / 2.0,
        width,
        height,
    )
}

/// The piece a tile of the menu is painted with.
fn tile_piece(wide: bool, on: bool) -> &'static str {
    match (wide, on) {
        (true, true) => "shop_row_selected",
        (true, false) => "shop_row",
        (false, true) => "slot_selected",
        (false, false) => "slot",
    }
}

/// Whether a widget is wide enough to be a row with a preview, name and detail.
fn is_wide(rect: Rect) -> bool {
    rect.w > rect.h * 1.6
}

/// Writes `text` centred on `rect`, shrunk to fit.
fn centred(skin: &ClaySkin, text: &str, rect: Rect, size: f32, fill: Color) {
    let size = fit_size(skin, text, size, rect.w - INSET);
    let width = text_width(skin, text, size);
    draw_label(
        skin,
        text,
        centred_origin(rect, width, size),
        size,
        fill,
        fill,
        0.0,
    );
}

/// Writes `text` from the left of `rect`, shrunk to fit.
fn leading(skin: &ClaySkin, text: &str, rect: Rect, left: f32, size: f32, fill: Color) {
    let size = fit_size(skin, text, size, rect.w - left - INSET);
    draw_label(
        skin,
        text,
        (rect.x + left, rect.y + (rect.h - size) / 2.0),
        size,
        fill,
        fill,
        0.0,
    );
}

fn draw_tile(skin: &ClaySkin, atlas: &SpriteAtlas, widget: &Widget, ink: Color) {
    let rect = widget.rect;
    let wide = is_wide(rect);
    draw_piece(skin, tile_piece(wide, widget.on), rect, 1.0);
    if wide {
        let side = rect.h - 2.0 * INSET + 4.0;
        let preview = Rect::new(rect.x + INSET + 2.0, rect.y + INSET - 2.0, side, side);
        if let Some(sprite) = &widget.sprite {
            draw_preview(atlas, sprite, preview);
        }
        let left = side + INSET * 2.0 + 4.0;
        let mut lines = widget.label.lines();
        let name = lines.next().unwrap_or_default();
        match lines.next() {
            Some(detail) => {
                let top = Rect::new(rect.x, rect.y + 4.0, rect.w, rect.h * 0.5);
                let bottom = Rect::new(rect.x, rect.y + rect.h * 0.5 - 2.0, rect.w, rect.h * 0.5);
                leading(skin, name, top, left, LABEL, ink);
                leading(
                    skin,
                    detail,
                    bottom,
                    left,
                    15.0,
                    rgb(skin.palette.umber, 1.0),
                );
            }
            None => leading(skin, name, rect, left, LABEL, ink),
        }
        return;
    }
    let label_height = (rect.h * 0.34).clamp(18.0, 34.0);
    let preview = Rect::new(
        rect.x + INSET,
        rect.y + INSET - 2.0,
        rect.w - 2.0 * INSET,
        rect.h - label_height - INSET - 4.0,
    );
    if let Some(sprite) = &widget.sprite {
        draw_preview(atlas, sprite, preview);
    }
    let text = Rect::new(
        rect.x,
        rect.y + rect.h - label_height - 8.0,
        rect.w,
        label_height,
    );
    // A name that does not fit on one line goes on two, split at the first space.
    let room = rect.w - INSET;
    match widget.label.split_once(' ') {
        Some((first, rest)) if text_width(skin, &widget.label, 15.0) > room => {
            let half = text.h / 2.0;
            centred(
                skin,
                first,
                Rect::new(text.x, text.y, text.w, half),
                13.0,
                ink,
            );
            centred(
                skin,
                rest,
                Rect::new(text.x, text.y + half, text.w, half),
                13.0,
                ink,
            );
        }
        _ => centred(skin, &widget.label, text, 15.0, ink),
    }
}

/// How far a held button slides into its own shadow, and how much it shrinks (the kit's `--ac-press-*`).
const PRESS_OFFSET: (f32, f32) = (3.0, 4.0);
const PRESS_SCALE: f32 = 0.96;

/// Whether `widget` is a button that sinks under a finger or the mouse held on it.
fn sinks(widget: &Widget) -> bool {
    matches!(
        widget.look,
        Look::Gear | Look::Chip | Look::Key | Look::KeyAccent
    )
}

/// Where the pointer is while it is held down: the mouse button, or the first touch.
fn held_pointer() -> Option<(f32, f32)> {
    if is_mouse_button_down(MouseButton::Left) {
        return Some(mouse_position());
    }
    touches()
        .iter()
        .find(|touch| {
            matches!(
                touch.phase,
                TouchPhase::Started | TouchPhase::Moved | TouchPhase::Stationary
            )
        })
        .map(|touch| (touch.position.x, touch.position.y))
}

/// Whether the held pointer is on `widget`, so it draws sunk.
pub(super) fn is_held(widget: &Widget, pointer: Option<(f32, f32)>) -> bool {
    sinks(widget) && pointer.is_some_and(|(x, y)| widget.rect.contains(vec2(x, y)))
}

fn draw_widget(skin: &ClaySkin, atlas: &SpriteAtlas, widget: &Widget, pointer: Option<(f32, f32)>) {
    let held = is_held(widget, pointer);
    let rect = widget.rect;
    if held {
        let pivot = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
        posed(pivot, (PRESS_SCALE, PRESS_SCALE), 0.0, PRESS_OFFSET, || {
            draw_widget_body(skin, atlas, widget, true)
        });
    } else {
        draw_widget_body(skin, atlas, widget, false);
    }
}

fn draw_widget_body(skin: &ClaySkin, atlas: &SpriteAtlas, widget: &Widget, held: bool) {
    let ink = rgb(skin.palette.ink, 1.0);
    let cream = rgb(skin.palette.cream, 1.0);
    let rect = widget.rect;
    match widget.look {
        Look::Panel => draw_piece(skin, "hotbar", rect, 1.0),
        Look::Gear => draw_piece(skin, if held { "gear_pressed" } else { "gear" }, rect, 1.0),
        Look::Close => {
            draw_piece(skin, "badge", rect, 1.0);
            centred(skin, &widget.label, rect, 22.0, ink);
        }
        Look::Chip => {
            let piece = match (widget.on, held) {
                (_, true) => "shop_row_pressed",
                (true, false) => "shop_row_selected",
                (false, false) => "shop_row",
            };
            draw_piece(skin, piece, rect, 1.0);
            centred(skin, &widget.label, rect, LABEL, ink);
        }
        Look::Tile => draw_tile(skin, atlas, widget, ink),
        Look::Switch => {
            draw_piece(skin, "shop_row", rect, 1.0);
            leading(skin, &widget.label, rect, 16.0, LABEL, ink);
            let piece = if widget.on { "switch_on" } else { "switch_off" };
            let height = (rect.h - 12.0).min(40.0);
            let width = height * 1.9;
            draw_piece(
                skin,
                piece,
                Rect::new(
                    rect.x + rect.w - width - 14.0,
                    rect.y + (rect.h - height) / 2.0,
                    width,
                    height,
                ),
                1.0,
            );
        }
        Look::Field => {
            draw_piece(
                skin,
                if widget.on { "field_focus" } else { "field" },
                rect,
                1.0,
            );
            let hint = widget.label == "Buscar";
            let colour = if hint {
                rgb(skin.palette.umber, 0.7)
            } else {
                ink
            };
            leading(skin, &widget.label, rect, 16.0, LABEL, colour);
        }
        Look::Key => {
            draw_piece(skin, if held { "key_pressed" } else { "key" }, rect, 1.0);
            centred(skin, &widget.label, rect, 18.0, ink);
        }
        Look::KeyAccent => {
            draw_piece(
                skin,
                if held {
                    "key_accent_pressed"
                } else {
                    "key_accent"
                },
                rect,
                1.0,
            );
            centred(skin, &widget.label, rect, 18.0, ink);
        }
        Look::Heading => leading(skin, &widget.label, rect, 4.0, 18.0, cream),
        Look::Text => centred(skin, &widget.label, rect, 17.0, cream),
    }
}

/// The plain look the menu falls back to when the kit is not loaded.
fn draw_plain(widget: &Widget) {
    let rect = widget.rect;
    let fill = match (widget.look, widget.on) {
        (Look::Panel, _) => Color::from_rgba(21, 29, 42, 225),
        (Look::Heading | Look::Text, _) => return draw_plain_text(widget),
        (_, true) => Color::from_rgba(63, 116, 153, 235),
        _ => Color::from_rgba(32, 44, 62, 215),
    };
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, fill);
    draw_rectangle_lines(rect.x, rect.y, rect.w, rect.h, 1.0, SKYBLUE);
    draw_plain_text(widget);
}

fn draw_plain_text(widget: &Widget) {
    let rect = widget.rect;
    draw_text(
        widget.label.lines().next().unwrap_or_default(),
        rect.x + 6.0,
        rect.y + rect.h / 2.0 + 5.0,
        16.0,
        WHITE,
    );
}

/// Paints the menu over the finished scene, and the note that says why something did not work.
pub(crate) fn draw_maker_menu(
    skin: Option<&ClaySkin>,
    atlas: &SpriteAtlas,
    widgets: &[Widget],
    note: &str,
) {
    let Some(skin) = skin else {
        for widget in widgets {
            draw_plain(widget);
        }
        if !note.is_empty() {
            draw_text(note, 16.0, screen_height() - 24.0, 20.0, GOLD);
        }
        return;
    };
    let pointer = held_pointer();
    for widget in widgets {
        draw_widget(skin, atlas, widget, pointer);
    }
    if !note.is_empty() {
        let size = 22.0;
        let width = text_width(skin, note, size) + 48.0;
        let rect = Rect::new(
            (screen_width() - width) / 2.0,
            screen_height() - 84.0,
            width,
            52.0,
        );
        draw_piece(skin, "toast_warning", rect, 1.0);
        centred(skin, note, rect, size, Color::new(1.0, 1.0, 1.0, 1.0));
    }
}

#[cfg(test)]
#[path = "menu_draw.test.rs"]
mod tests;
