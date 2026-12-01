//! Grass seen in layers and underfoot: which entities have a front layer, how each clump bends
//! under the player and in the wind, and where that puts the corners of its sprites.

use std::collections::HashMap;

use iso::assets::SpriteLayout;
use iso::entities::EntitySway;
use iso::wind::{Trample, TrampleTarget};

/// The wind on a clump: a gentler sway than a tree's, at its own pace.
pub(crate) const GRASS_SWAY: EntitySway = EntitySway {
    cut: 0.5,
    amplitude: 1.1,
    period: 2600.0,
};

/// How far the top of a clump leans along the ground for a full push, as a share of a tile's width.
const LEAN: f64 = 0.03;

/// How far a player standing in the grass sinks into it, as a share of a tile's width.
pub(crate) const SINK: f64 = 0.16;

/// How much of its height a fully pressed clump loses.
const FLATTEN: f64 = 0.03;

/// What the grass draws from: the front layers it has found in the atlas and the bend of every
/// clump that is not at rest.
#[derive(Default)]
pub(crate) struct GrassView {
    fronts: HashMap<String, Option<String>>,
    bends: HashMap<String, Trample>,
    /// How deep in the grass the player stands this frame, `0..=1`: the most pressed clump near it.
    pub(crate) pressed: f64,
}

impl GrassView {
    /// The sprite of the front layer of the entity drawn from `source`: the same name with
    /// `_front` before the extension, if the atlas has it. What has none is no grass.
    pub(crate) fn front_of(
        &mut self,
        source: &str,
        has: impl FnOnce(&str) -> bool,
    ) -> Option<&str> {
        if !self.fronts.contains_key(source) {
            let front = source
                .strip_suffix(".png")
                .map(|stem| format!("{stem}_front.png"))
                .filter(|front| has(front));
            self.fronts.insert(source.to_owned(), front);
        }
        self.fronts.get(source)?.as_deref()
    }

    /// The bend of the clump `id` after `dt_ms` more towards `target`; a clump that is at rest and
    /// is not pushed costs nothing.
    pub(crate) fn bend(&mut self, id: &str, target: TrampleTarget, dt_ms: f64) -> Trample {
        if target == TrampleTarget::default() && !self.bends.contains_key(id) {
            return Trample::default();
        }
        let bend = self.bends.entry(id.to_owned()).or_default();
        bend.step(target, dt_ms);
        let now = *bend;
        if now.at_rest() && target == TrampleTarget::default() {
            self.bends.remove(id);
            return Trample::default();
        }
        now
    }
}

/// How a clump is warped on screen: the top moves by `lean` and loses `flatten` of its height.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct Warp {
    pub(crate) ground_y: f64,
    pub(crate) height: f64,
    pub(crate) lean: (f64, f64),
    pub(crate) flatten: f64,
}

impl Warp {
    /// The warp of a clump with this bend and wind, on tiles `tile_width` wide, standing on
    /// `ground_y` and `height` tall on screen (the whole sprite's, so both layers move as one).
    pub(crate) fn of(
        bend: &Trample,
        wind: f64,
        tile_width: f64,
        ground_y: f64,
        height: f64,
    ) -> Self {
        let (px, py) = bend.push;
        Self {
            ground_y,
            height,
            lean: (
                (px - py) * tile_width * 0.5 * LEAN * 2.0 + wind,
                (px + py) * tile_width * 0.25 * LEAN * 2.0,
            ),
            flatten: bend.press * FLATTEN,
        }
    }

    /// Where a point of the artwork goes: the higher it is above the ground the further it moves.
    fn point(&self, (x, y): (f64, f64)) -> (f64, f64) {
        let rise = ((self.ground_y - y) / self.height).clamp(0.0, 1.5);
        (
            x + self.lean.0 * rise,
            y + self.lean.1 * rise + (self.ground_y - y).max(0.0) * self.flatten,
        )
    }

    /// The corners of `layout` after the warp, from the top left, clockwise.
    pub(crate) fn corners(&self, layout: SpriteLayout) -> [(f64, f64); 4] {
        let (right, bottom) = (layout.x + layout.width, layout.y + layout.height);
        [
            self.point((layout.x, layout.y)),
            self.point((right, layout.y)),
            self.point((right, bottom)),
            self.point((layout.x, bottom)),
        ]
    }
}

#[cfg(test)]
#[path = "grass_view.test.rs"]
mod tests;
