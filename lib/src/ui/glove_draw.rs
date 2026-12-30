use macroquad::prelude::*;

use super::draw::{draw_clay_stick, draw_piece};
use super::sheet::Art;
use super::skin::ClaySkin;
use crate::guide::{GloveShow, Hand};

/// The sheet of the glove among the icons: `content/ui/items/glove.png`.
pub(crate) const GLOVE: &str = "glove";
/// Its cells to a row, its rows, and where in a cell its fingertip touches (`scripts/build-ui-icons.py`).
const COLUMNS: usize = 4;
const ROWS: usize = 2;
const HOT: (f32, f32) = (0.16, 0.2);
/// The side of the ring where a finger lands as it starts and once open, in sides of the hand.
const RING: (f32, f32) = (0.22, 0.72);

/// The cell of the sheet, by column and row, of a finger `press` of the way down.
fn cell_of(press: f32) -> (usize, usize) {
    let last = COLUMNS * ROWS - 1;
    let frame = (press.clamp(0.0, 1.0) * last as f32).round() as usize;
    (frame % COLUMNS, frame / COLUMNS)
}

/// Where a hand `side` wide goes for its fingertip to be on `hand.at`.
fn hand_rect(hand: &Hand, side: f32) -> Rect {
    let across = if hand.left { 1.0 - HOT.0 } else { HOT.0 };
    Rect::new(
        hand.at.0 - side * across,
        hand.at.1 - side * HOT.1,
        side,
        side,
    )
}

/// How far a hand turns around its fingertip, in radians: a quarter for one that comes from above.
fn turn_of(hand: &Hand) -> f32 {
    match (hand.above, hand.left) {
        (false, _) => 0.0,
        (true, true) => std::f32::consts::FRAC_PI_2,
        (true, false) => -std::f32::consts::FRAC_PI_2,
    }
}

/// Paints one hand from its sheet.
fn draw_hand(sheet: &Art, hand: &Hand, side: f32, alpha: f32) {
    let cell = vec2(sheet.area.w / COLUMNS as f32, sheet.area.h / ROWS as f32);
    let (column, row) = cell_of(hand.press);
    let rect = hand_rect(hand, side);
    draw_texture_ex(
        &sheet.texture,
        rect.x,
        rect.y,
        Color::new(1.0, 1.0, 1.0, alpha),
        DrawTextureParams {
            dest_size: Some(vec2(rect.w, rect.h)),
            source: Some(sheet.part(Rect::new(
                column as f32 * cell.x,
                row as f32 * cell.y,
                cell.x,
                cell.y,
            ))),
            flip_x: hand.left,
            rotation: turn_of(hand),
            pivot: Some(vec2(hand.at.0, hand.at.1)),
            ..Default::default()
        },
    );
}

/// Paints the glove that shows where to touch: the stick it drags, the rings where it lands and its hands.
pub(crate) fn draw_glove(skin: &ClaySkin, show: &GloveShow) {
    if let Some(stick) = &show.stick {
        draw_clay_stick(skin, stick, None, 0.0);
    }
    for ring in &show.rings {
        let side = show.side * (RING.0 + (RING.1 - RING.0) * ring.open.sqrt());
        let rect = Rect::new(ring.at.0 - side / 2.0, ring.at.1 - side / 2.0, side, side);
        draw_piece(skin, "touch_ring", rect, show.alpha * (1.0 - ring.open));
    }
    let Some(sheet) = skin.items.get(GLOVE) else {
        return;
    };
    for hand in &show.hands {
        draw_hand(sheet, hand, show.side, show.alpha);
    }
}

#[cfg(test)]
#[path = "glove_draw.test.rs"]
mod tests;
