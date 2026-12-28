use iso::assets::SpriteLayout;
use iso::combat::{RAISE_TICKS, RECOIL_TICKS, SHAKEN_TICKS, Structure, StructureKind};
use iso::projection::{GridPoint, ProjectionConfig, ScreenPoint, project_grid_point};

use crate::player::body_motion::BodyScale;

/// The share of a tile's width a shaken structure swings and one that shoots kicks back.
const SWING: f64 = 0.035;
const KICK: f64 = 0.09;
/// How much a structure is squashed by its own shot and stretched by a new level.
const SQUASH: f64 = 0.1;
const STRETCH: f64 = 0.2;

/// How flat a mine lies while it loads, and the ticks it takes to come up again.
const SPENT: f64 = 0.4;
const LOADS: f64 = 10.0;

/// How a structure is drawn this frame against how it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Stance {
    /// Pixels it is moved over the screen.
    pub(crate) shift: (f64, f64),
    /// How it is stretched about its foot.
    pub(crate) scale: BodyScale,
}

/// How far sideways a shaken structure is drawn, as a share of a tile's width.
fn swing_of(shaken: u32, alpha: f64) -> f64 {
    let left = (f64::from(shaken) - alpha).max(0.0) / f64::from(SHAKEN_TICKS);
    SWING * left.min(1.0) * (left * 3.0 * std::f64::consts::TAU).sin()
}

/// The share of its kick a structure still shows `alpha` into this tick: at once, then back.
fn kick_of(recoil: u32, alpha: f64) -> f64 {
    let left = ((f64::from(recoil) - alpha) / f64::from(RECOIL_TICKS)).clamp(0.0, 1.0);
    left * left
}

/// The stance of what kicks back by `share`, `alpha` of the way between two ticks; `None` while it just stands.
pub(crate) fn stance_of(
    one: &Structure,
    (alpha, share): (f64, f64),
    projection: ProjectionConfig,
) -> Option<Stance> {
    if one.kind == StructureKind::Mine && one.rising == 0 && one.cooldown > 0 {
        let up = 1.0 - ((f64::from(one.cooldown) - alpha) / LOADS).clamp(0.0, 1.0);
        let over = STRETCH * (up * std::f64::consts::PI).sin();
        return Some(Stance {
            shift: (0.0, 0.0),
            scale: BodyScale {
                x: 1.0,
                y: SPENT + (1.0 - SPENT) * up + over,
            },
        });
    }
    if one.shaken == 0 && one.recoil == 0 && one.rising == 0 {
        return None;
    }
    let kick = kick_of(one.recoil, alpha);
    let origin = project_grid_point(GridPoint { x: 0.0, y: 0.0 }, projection);
    let aimed = project_grid_point(one.aim, projection);
    let back = if one.kind == StructureKind::ResinTotem {
        0.0
    } else {
        KICK * kick * share
    };
    let left = ((f64::from(one.rising) - alpha) / f64::from(RAISE_TICKS)).clamp(0.0, 1.0);
    let bounce = STRETCH * left * (left * 1.5 * std::f64::consts::TAU).sin();
    let tall = 1.0 + bounce - SQUASH * kick * share;
    Some(Stance {
        shift: (
            swing_of(one.shaken, alpha) * projection.tile_width - (aimed.x - origin.x) * back,
            -(aimed.y - origin.y) * back,
        ),
        scale: BodyScale {
            x: 2.0 - tall,
            y: tall,
        },
    })
}

/// `layout` in `stance`, with its foot at `foot`.
pub(crate) fn posed(layout: SpriteLayout, foot: ScreenPoint, stance: Stance) -> SpriteLayout {
    let BodyScale { x, y } = stance.scale;
    SpriteLayout {
        x: foot.x + (layout.x - foot.x) * x + stance.shift.0,
        y: foot.y + (layout.y - foot.y) * y + stance.shift.1,
        width: layout.width * x,
        height: layout.height * y,
    }
}

#[cfg(test)]
#[path = "stance.test.rs"]
mod tests;
