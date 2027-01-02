use iso_engine::guide::{Hand, HandSheet, HandShow};
use macroquad::prelude::*;

use super::draw::{draw_clay_stick, draw_piece};
use super::sheet::Art;
use super::skin::ClaySkin;

/// The sheet of the glove among the icons: `content/ui/items/glove.png`.
pub(crate) const GLOVE: &str = "glove";
/// Its cells and where in one the fingertip touches (`scripts/build-ui-icons.py`).
const SHEET: HandSheet = HandSheet {
    columns: 4,
    rows: 2,
    tip: (0.16, 0.2),
};
/// The side of the ring where a finger lands as it starts and once open, in sides of the hand.
const RING: (f32, f32) = (0.22, 0.72);

/// Paints one hand from its sheet.
fn draw_hand(sheet: &Art, hand: &Hand, side: f32, alpha: f32) {
    let cell = vec2(
        sheet.area.w / SHEET.columns as f32,
        sheet.area.h / SHEET.rows as f32,
    );
    let (column, row) = SHEET.cell(hand);
    let rect = SHEET.place(hand, side);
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
            rotation: HandSheet::turn(hand),
            pivot: Some(vec2(hand.at.0, hand.at.1)),
            ..Default::default()
        },
    );
}

/// Paints the glove that shows where to touch: the stick it drags, the rings where it lands and its hands.
pub(crate) fn draw_glove(skin: &ClaySkin, show: &HandShow) {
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
