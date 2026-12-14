//! The lit windows of the buildings, which glow at night: a warm core with soft layers around it,
//! drawn over the graded scene so the night tint does not dim them.

use iso::projection::ProjectionConfig;
use iso::windows::Window;

use crate::assets::sprites::SpriteDraw;
use crate::effects::fire::{FireSpot, VoxelAt, colour, sort_key, voxel_draw};

/// The glow around a window: layers of `(size as a multiple of the glass's, alpha)`.
const WINDOW_HALO: [(f64, f32); 3] = [(5.0, 0.05), (3.0, 0.09), (1.7, 0.16)];
/// The tone of that glow and of the glass at its core, as `0xRRGGBB`.
const WINDOW_TONE: u32 = 0xffc866;
const WINDOW_CORE: [u32; 3] = [0xffe9a8, 0xffd66b, 0xf0b04a];
/// How far the glow stands off the wall, in columns, so it is not cut by the wall's own edge.
const WINDOW_LIFT: f64 = 0.0;

/// A lit window of a building standing on `spot`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowGlow {
    pub spot: FireSpot,
    pub window: Window,
}

/// Queues the glow of every window in `glows` for the emissive pass, `night` of the way into the
/// night (nothing by day).
pub fn collect(
    glows: &[WindowGlow],
    projection: ProjectionConfig,
    emissive: &mut Vec<SpriteDraw>,
    night: f32,
) {
    let night = night.clamp(0.0, 1.0);
    if night <= 0.0 {
        return;
    }
    let box_height = projection.elevation_step.unwrap_or(projection.tile_height);
    for glow in glows {
        let at = VoxelAt {
            x: glow.spot.x + glow.window.at.x + WINDOW_LIFT,
            y: glow.spot.y + glow.window.at.y + WINDOW_LIFT,
            height: glow.spot.ground + glow.window.height,
        };
        let key = sort_key(&glow.spot, projection);
        for (scale, strength) in WINDOW_HALO {
            let tone = colour(WINDOW_TONE, strength * night);
            emissive.push(
                voxel_draw(
                    at,
                    key,
                    glow.window.width * scale,
                    [tone; 3],
                    projection,
                    box_height,
                )
                .cloud(),
            );
        }
        let core = WINDOW_CORE.map(|c| colour(c, 0.9 * night));
        emissive.push(voxel_draw(
            at,
            key,
            glow.window.width * 0.7,
            core,
            projection,
            box_height,
        ));
    }
}

#[cfg(test)]
#[path = "windows.test.rs"]
mod tests;
