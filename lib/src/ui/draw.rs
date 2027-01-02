use iso_engine::touch::StickView;
use macroquad::prelude::*;

use super::frame::{UiAction, UiFrame};
use super::hud::{BubbleContent, ClayHud};
use super::layout::HudLayout;
use super::motion;
use super::sheet::Art;
use super::skin::ClaySkin;
use super::slice::nine_slice;
use crate::controls::{self, Action};

/// A camera that draws in screen pixels through one pose matrix.
struct Posed(Mat4);

impl Camera for Posed {
    fn matrix(&self) -> Mat4 {
        self.0
    }
    fn depth_enabled(&self) -> bool {
        false
    }
    fn render_pass(&self) -> Option<macroquad::texture::RenderPass> {
        None
    }
    fn viewport(&self) -> Option<(i32, i32, i32, i32)> {
        None
    }
}

pub(super) fn rgb(value: [u8; 3], alpha: f32) -> Color {
    Color::from_rgba(
        value[0],
        value[1],
        value[2],
        (alpha.clamp(0.0, 1.0) * 255.0) as u8,
    )
}

fn faded(alpha: f32) -> Color {
    Color::new(1.0, 1.0, 1.0, alpha.clamp(0.0, 1.0))
}

/// How far a held button slides into its own shadow, and how much it shrinks (the kit's `--ac-press-*`).
pub(super) const PRESS_OFFSET: (f32, f32) = (3.0, 4.0);
pub(super) const PRESS_SCALE: f32 = 0.96;

/// Where the pointer is while it is held down: the mouse button, or the first touch.
pub(super) fn held_pointer() -> Option<(f32, f32)> {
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

/// Whether the held pointer is on `rect`.
pub(super) fn is_held_on(rect: Rect, pointer: Option<(f32, f32)>) -> bool {
    pointer.is_some_and(|(x, y)| rect.contains(vec2(x, y)))
}

/// Paints a button of the world: `paint` is told whether the pointer is held on it.
pub(super) fn sunk(rect: Rect, pressable: bool, paint: impl FnOnce(bool)) {
    sunk_while(rect, pressable, false, paint);
}

/// Like [`sunk`], and also sunk while `kept` is set: for a button.
pub(super) fn sunk_while(rect: Rect, pressable: bool, kept: bool, paint: impl FnOnce(bool)) {
    if pressable && (kept || is_held_on(rect, held_pointer())) {
        let pivot = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
        posed(pivot, (PRESS_SCALE, PRESS_SCALE), 0.0, PRESS_OFFSET, || {
            paint(true)
        });
    } else {
        paint(false);
    }
}

/// Runs `paint` with everything posed around `pivot`; a pose that moves nothing costs no draw call.
pub(super) fn posed(
    pivot: (f32, f32),
    scale: (f32, f32),
    turn: f32,
    offset: (f32, f32),
    paint: impl FnOnce(),
) {
    if motion::rests(scale, turn, offset) {
        paint();
        return;
    }
    let matrix = motion::pose_matrix(
        (screen_width(), screen_height()),
        pivot,
        scale,
        turn,
        offset,
    );
    push_camera_state();
    set_camera(&Posed(matrix));
    paint();
    pop_camera_state();
}

pub(super) fn draw_piece(skin: &ClaySkin, name: &str, shape: Rect, alpha: f32) {
    let (Some(piece), Some(art)) = (skin.manifest.pieces.get(name), skin.pieces.get(name)) else {
        return;
    };
    for (source, dest) in nine_slice(piece, skin.manifest.scale, shape) {
        draw_texture_ex(
            &art.texture,
            dest.x,
            dest.y,
            faded(alpha),
            DrawTextureParams {
                source: Some(art.part(source)),
                dest_size: Some(vec2(dest.w, dest.h)),
                ..Default::default()
            },
        );
    }
}

pub(super) fn draw_icon(art: &Art, rect: Rect, alpha: f32) {
    draw_texture_ex(
        &art.texture,
        rect.x,
        rect.y,
        faded(alpha),
        DrawTextureParams {
            source: Some(art.area),
            dest_size: Some(vec2(rect.w, rect.h)),
            ..Default::default()
        },
    );
}

/// How much bigger than at rest the letters of a stamp are rasterised, and the copies that outline it.
const STAMP_FINE: f32 = 1.5;
const STAMP_STEPS: u32 = 8;

/// The glyph size to rasterise for a line `size` tall and the scale that brings it to `size`.
fn raster(size: f32) -> (u16, f32) {
    let rasterised = size.ceil().max(1.0);
    (rasterised as u16, size / rasterised)
}

pub(super) fn text_width(skin: &ClaySkin, text: &str, size: f32) -> f32 {
    let (rasterised, scale) = raster(size);
    measure_text(text, Some(&skin.display), rasterised, scale).width
}

/// Writes `text` with its top-left at `(x, top)` in a line `size` tall, outlined `stroke` px.
pub(super) fn draw_label(
    skin: &ClaySkin,
    text: &str,
    (x, top): (f32, f32),
    size: f32,
    fill: Color,
    ink: Color,
    stroke: f32,
) {
    let (rasterised, scale) = raster(size);
    let dims = measure_text(text, Some(&skin.display), rasterised, scale);
    let baseline = top + (size - dims.height) / 2.0 + dims.offset_y;
    let params = |color: Color| TextParams {
        font: Some(&skin.display),
        font_size: rasterised,
        font_scale: scale,
        color,
        ..Default::default()
    };
    if stroke > 0.0 {
        for step in 0..16 {
            let angle = step as f32 * std::f32::consts::TAU / 16.0;
            draw_text_ex(
                text,
                x + angle.cos() * stroke,
                baseline + angle.sin() * stroke,
                params(ink),
            );
        }
    }
    draw_text_ex(text, x, baseline, params(fill));
}

/// Writes `text` around `middle` at `scale` times `size`, with an outline lighter to draw than a label's.
pub(super) fn draw_stamp(
    skin: &ClaySkin,
    text: &str,
    middle: (f32, f32),
    (size, scale): (f32, f32),
    (fill, ink, stroke): (Color, Color, f32),
) {
    let rasterised = (size * STAMP_FINE).ceil();
    let scale = size * scale / rasterised;
    let dims = measure_text(text, Some(&skin.display), rasterised as u16, scale);
    let (x, baseline) = (
        middle.0 - dims.width / 2.0,
        middle.1 - dims.height / 2.0 + dims.offset_y,
    );
    let params = |color: Color| TextParams {
        font: Some(&skin.display),
        font_size: rasterised as u16,
        font_scale: scale,
        color,
        ..Default::default()
    };
    for step in 0..STAMP_STEPS {
        let angle = step as f32 * std::f32::consts::TAU / STAMP_STEPS as f32;
        let (across, down) = (angle.cos() * stroke, angle.sin() * stroke);
        draw_text_ex(text, x + across, baseline + down, params(ink));
    }
    draw_text_ex(text, x, baseline, params(fill));
}

fn draw_slots(skin: &ClaySkin, hud: &ClayHud, frame: &UiFrame, layout: &HudLayout) {
    let ink = rgb(skin.palette.ink, 1.0);
    for (index, (rect, stack)) in layout.slots.iter().zip(&frame.slots).enumerate() {
        let (sx, sy, turn) = hud
            .bump_age(index)
            .map_or((1.0, 1.0, 0.0), motion::bump_pose);
        let pivot = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
        posed(pivot, (sx, sy), turn, (0.0, 0.0), || {
            let piece = stack
                .as_ref()
                .map_or("slot_empty", |stack| stack.rarity.slot_piece());
            draw_piece(skin, piece, *rect, 1.0);
            let Some(stack) = stack else { return };
            if let Some(icon) = skin.items.get(&stack.item) {
                let side = rect.w * 0.72;
                let icon_rect =
                    Rect::new(pivot.0 - side / 2.0, pivot.1 - side / 2.0 - 4.0, side, side);
                draw_icon(icon, icon_rect, 1.0);
            }
            let count = hud.shown_count(index, stack.count);
            if count > 1 {
                let text = count.to_string();
                let size = rect.w * 0.34;
                let width = text_width(skin, &text, size);
                draw_label(
                    skin,
                    &text,
                    (rect.x + rect.w + 6.0 - width, rect.y + rect.h + 8.0 - size),
                    size,
                    WHITE,
                    ink,
                    2.5,
                );
            }
        });
    }
}

/// Paints the small work progress bar with the name of the entity it belongs to, just above the player.
fn draw_progress(skin: &ClaySkin, share: f32, name: Option<&str>, at: (f32, f32)) {
    let (w, h) = (110.0, 9.0);
    let inset = 2.0;
    let top = at.1 - h / 2.0 + 40.0;
    let left = at.0 - w / 2.0;
    draw_piece(skin, "progress", Rect::new(left, top, w, h), 1.0);
    let filled = (w - 2.0 * inset) * share.clamp(0.0, 1.0);
    if filled > 0.0 {
        draw_piece(
            skin,
            "progress_fill",
            Rect::new(left + inset, top + inset, filled, h - 2.0 * inset),
            1.0,
        );
    }
    if let Some(name) = name {
        let size = 11.0;
        let text_w = text_width(skin, name, size);
        draw_label(
            skin,
            name,
            (at.0 - text_w / 2.0, top - 7.0 - size),
            size,
            WHITE,
            rgb(skin.palette.ink, 1.0),
            1.5,
        );
    }
}

/// The picture of a tool for the action button and the stick, and the room a drawing leaves around its shape.
fn tool_art<'a>(skin: &'a ClaySkin, tool: &str) -> Option<(&'a Art, f32)> {
    if let Some(texture) = skin.items.get(tool) {
        return Some((texture, 0.0));
    }
    let name = format!("tool_{tool}");
    let texture = skin.pieces.get(&name)?;
    let piece = skin.manifest.pieces.get(&name)?;
    Some((texture, piece.pad / skin.manifest.scale / 48.0))
}

fn draw_action(skin: &ClaySkin, hud: &ClayHud, action: &UiAction, frame: &UiFrame, rect: Rect) {
    let size = rect.w;
    let ink = rgb(skin.palette.ink, 1.0);
    let (offset, scale, piece) = if hud.held {
        ((4.0, 5.0), (0.95, 0.92), "action_pressed")
    } else {
        ((0.0, 0.0), (1.0, 1.0), "action")
    };
    let pivot = (rect.x + size / 2.0, rect.y + size / 2.0);
    posed(pivot, scale, 0.0, offset, || {
        draw_piece(skin, piece, rect, 1.0);
        if let Some((icon, room_share)) = tool_art(skin, &action.tool) {
            let side = size * 0.42;
            let label = size * 0.18;
            let block = side + 2.0 + label;
            let centre = (pivot.0, pivot.1 - block / 2.0 + side / 2.0);
            let turn = if frame.progress.is_some() {
                motion::chop_angle(hud.clock_ms)
            } else {
                0.0
            };
            let room = room_share * side;
            posed(centre, (1.0, 1.0), turn, (0.0, 0.0), || {
                draw_icon(
                    icon,
                    Rect::new(
                        centre.0 - side / 2.0 - room,
                        centre.1 - side / 2.0 - room,
                        side + 2.0 * room,
                        side + 2.0 * room,
                    ),
                    1.0,
                );
            });
            let w = text_width(skin, &action.verb, label);
            draw_label(
                skin,
                &action.verb,
                (pivot.0 - w / 2.0, centre.1 + side / 2.0 + 2.0),
                label,
                WHITE,
                ink,
                2.0,
            );
        }
        draw_key_badge(skin, Action::Gather, (rect.x + size, rect.y + 2.0));
    });
}

/// Writes the key that asks for `action` on a badge, whose top right corner is at `(right, top)`.
pub(super) fn draw_key_badge(skin: &ClaySkin, action: Action, (right, top): (f32, f32)) {
    const SIDE: f32 = 26.0;
    const TEXT: f32 = 13.0;
    let key = controls::label(action);
    if key.is_empty() {
        return;
    }
    let long = key.chars().count() > 1;
    let text = text_width(skin, &key, TEXT);
    let wide = if long { text + SIDE * 0.7 } else { SIDE };
    let badge = Rect::new(right - wide, top, wide, SIDE);
    draw_piece(skin, if long { "key" } else { "badge" }, badge, 1.0);
    let ink = rgb(skin.palette.ink, 1.0);
    let at = (badge.x + (wide - text) / 2.0, top + 6.0);
    draw_label(skin, &key, at, TEXT, ink, ink, 0.0);
}

fn draw_bubble(skin: &ClaySkin, hud: &ClayHud, layout: &HudLayout) {
    let Some(bubble) = hud.bubble.as_ref() else {
        return;
    };
    let BubbleContent::Warning(text) = &bubble.content;
    let ink = rgb(skin.palette.ink, 1.0);
    let pose = motion::bubble_pose(bubble.age_ms);
    let size = 28.0;
    let name_w = text_width(skin, text, size);
    let (w, h) = (22.0 + name_w + 22.0, 10.0 + size + 12.0);
    let x = layout.panel.x + layout.panel.w / 2.0;
    let bottom = if layout.prompt_below {
        layout.panel.y + layout.panel.h + 120.0
    } else {
        layout.panel.y - 70.0
    };
    let shape = Rect::new(x - w / 2.0, bottom - h, w, h);
    let pivot = (x, bottom - h / 2.0);
    let alpha = pose.opacity;
    posed(
        pivot,
        (pose.scale, pose.scale),
        pose.turn,
        (pose.dx, pose.dy),
        || {
            draw_piece(skin, "bubble_warning", shape, alpha);
            draw_piece(
                skin,
                "bubble_tail_warning",
                Rect::new(shape.x + 0.44 * w, bottom - 5.0, 34.0, 30.0),
                alpha,
            );
            let middle = shape.y + 10.0 + size / 2.0;
            draw_label(
                skin,
                text,
                (shape.x + 22.0, middle - size / 2.0),
                size,
                Color::new(1.0, 1.0, 1.0, alpha),
                ink,
                0.0,
            );
        },
    );
}

fn draw_flights(skin: &ClaySkin, hud: &ClayHud, layout: &HudLayout) {
    let ink = rgb(skin.palette.ink, 1.0);
    for flight in &hud.flights {
        let Some(to) = flight.destination(layout) else {
            continue;
        };
        let pose = motion::fly_pose(flight.age_ms, flight.from, to);
        if pose.opacity <= 0.0 {
            continue;
        }
        let text = format!("+{}", flight.amount);
        let size = 28.0;
        let icon_side = 40.0;
        let text_w = text_width(skin, &text, size);
        let w = text_w + 4.0 + icon_side;
        posed(
            (pose.x, pose.y),
            (pose.scale, pose.scale),
            pose.turn,
            (0.0, 0.0),
            || {
                let left = pose.x - w / 2.0;
                draw_label(
                    skin,
                    &text,
                    (left, pose.y - size / 2.0),
                    size,
                    WHITE,
                    ink,
                    3.0,
                );
                if let Some(icon) = skin.items.get(&flight.item) {
                    draw_icon(
                        icon,
                        Rect::new(
                            left + text_w + 4.0,
                            pose.y - icon_side / 2.0,
                            icon_side,
                            icon_side,
                        ),
                        1.0,
                    );
                }
            },
        );
    }
}

/// Paints the backpack icon with the current mobile inventory state.
fn draw_backpack(skin: &ClaySkin, hud: &ClayHud, layout: &HudLayout) {
    let Some(rect) = layout.backpack.as_ref() else {
        return;
    };
    let piece = if hud.inventory_open {
        "backpack_open"
    } else {
        "backpack_closed"
    };
    let (fresh, news_shaking) = hud.news;
    let shaking = hud.full_shaking().or(news_shaking);
    let pivot = (rect.x + rect.w / 2.0, rect.y + rect.h * 0.2);
    let turn = shaking.map_or(0.0, motion::shake_angle);
    posed(pivot, (1.0, 1.0), turn, (0.0, 0.0), || {
        sunk(*rect, true, |_| draw_piece(skin, piece, *rect, 1.0));
        let mark = super::combat_draw::alert_on(*rect, 26.0);
        super::combat_draw::draw_alert(skin, fresh as u32, mark);
    });
}

/// Paints the floating touch stick with the kit: the base.
pub(crate) fn draw_clay_stick(
    skin: &ClaySkin,
    view: &StickView,
    tool: Option<&str>,
    clock_ms: f64,
) {
    if !view.active {
        return;
    }
    let (cx, cy) = view.center;
    let r = view.radius;
    draw_piece(
        skin,
        "stick_base",
        Rect::new(cx - r, cy - r, 2.0 * r, 2.0 * r),
        0.8,
    );
    let knob = if view.run {
        "stick_knob_run"
    } else {
        "stick_knob"
    };
    let (kx, ky) = view.knob;
    let k = view.knob_radius;
    draw_piece(skin, knob, Rect::new(kx - k, ky - k, 2.0 * k, 2.0 * k), 1.0);
    let Some(tool) = tool else {
        return;
    };
    let Some((icon, room_share)) = tool_art(skin, tool) else {
        return;
    };
    let side = k * 1.3;
    let room = room_share * side;
    let turn = if view.resting {
        motion::chop_angle(clock_ms)
    } else {
        0.0
    };
    posed((kx, ky), (1.0, 1.0), turn, (0.0, 0.0), || {
        draw_icon(
            icon,
            Rect::new(
                kx - side / 2.0 - room,
                ky - side / 2.0 - room,
                side + 2.0 * room,
                side + 2.0 * room,
            ),
            1.0,
        );
    });
}

/// Whether a button at `rect` shows whole beside the open `panel`, if one is open.
fn in_the_clear(rect: Rect, panel: Option<Rect>) -> bool {
    panel.is_none_or(|panel| !panel.overlaps(&rect))
}

/// Paints the whole HUD for `frame` with `skin`, as `hud` animates it.
pub(crate) fn draw_clay_hud(skin: &ClaySkin, hud: &ClayHud, frame: &UiFrame, layout: &HudLayout) {
    if !frame.visible || hud.menu_up {
        return;
    }
    if let (Some(share), Some(at)) = (frame.progress, frame.progress_at) {
        draw_progress(skin, share, frame.progress_name.as_deref(), at);
    }
    let pack_open = hud.inventory_open;
    let panel = pack_open.then(|| {
        let (slots, tools) = (frame.slots.len(), frame.tools.len());
        super::pack::PackLayout::new(screen_width(), screen_height(), slots, tools).panel
    });
    if layout.backpack.is_none_or(|rect| in_the_clear(rect, panel)) {
        draw_backpack(skin, hud, layout);
    }
    if !hud.lacks_compass && in_the_clear(layout.compass, panel) {
        super::minimap_draw::draw_compass(skin, hud, layout);
    }
    super::minimap_draw::draw_minimap(skin, hud, layout);
    if !hud.lacks_clock && in_the_clear(layout.clock, panel) {
        super::clock_draw::draw_clock_button(skin, hud, layout);
    }
    super::clock_draw::draw_dial(skin, hud, layout);
    if pack_open {
        super::pack_draw::draw_pack(skin, hud, frame, layout, |slots| {
            draw_slots(skin, hud, frame, slots);
        });
    }
    if !pack_open
        && let Some(action) = frame.action.as_ref()
        && let Some(rect) = layout.action
    {
        draw_action(skin, hud, action, frame, rect);
    }
    draw_bubble(skin, hud, layout);
    draw_flights(skin, hud, layout);
}

#[cfg(test)]
#[path = "draw.test.rs"]
mod tests;
