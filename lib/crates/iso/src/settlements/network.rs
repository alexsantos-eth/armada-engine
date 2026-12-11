//! The road network between sites: every site joins its east and south neighbours, so all the
//! world is connected and a chunk paves the same columns whoever its neighbours are.

use std::collections::HashMap;

use super::field::WorldSettlements;
use crate::grid::{WorldCoord, WorldRect};
use crate::terrain::noise::lattice_at;

/// Columns kept clear of the cell's edge when a junction is dropped in an empty site.
const JUNCTION_INSET: i32 = 10;
/// Columns a road runs straight off its endpoint before it may bend.
const STRAIGHT: i32 = 2;

/// West, east, north, south.
const WEST: usize = 0;
const EAST: usize = 1;
const NORTH: usize = 2;
const SOUTH: usize = 3;

impl WorldSettlements {
    /// Whether each column of `coords` lies on a road between sites, in the same order. A road
    /// leaves each settlement by the end of one of its exits and runs, with one bend, to the same
    /// end of the next settlement; a site without a village holds a junction instead, so the roads
    /// still pass through it. Pure in the seed and the coordinates, so chunks agree on the seam.
    pub fn roads_over(&self, coords: &[WorldCoord]) -> Vec<bool> {
        let Some(first) = coords.first() else {
            return Vec::new();
        };
        let spacing = self.catalog().spacing;
        let bounds = coords.iter().fold(
            WorldRect {
                min_x: first.x,
                min_y: first.y,
                max_x: first.x,
                max_y: first.y,
            },
            |area, c| WorldRect {
                min_x: area.min_x.min(c.x),
                min_y: area.min_y.min(c.y),
                max_x: area.max_x.max(c.x),
                max_y: area.max_y.max(c.y),
            },
        );
        let (x0, x1) = (
            bounds.min_x.div_euclid(spacing) - 1,
            bounds.max_x.div_euclid(spacing),
        );
        let (y0, y1) = (
            bounds.min_y.div_euclid(spacing) - 1,
            bounds.max_y.div_euclid(spacing),
        );
        let mut anchors: HashMap<(i32, i32), [WorldCoord; 4]> = HashMap::new();
        let mut anchor = |sx: i32, sy: i32, side: usize| -> WorldCoord {
            anchors
                .entry((sx, sy))
                .or_insert_with(|| self.anchors_of(sx, sy))[side]
        };
        let mut segments: Vec<WorldRect> = Vec::new();
        for sy in y0..=y1 {
            for sx in x0..=x1 {
                let east = (anchor(sx, sy, EAST), anchor(sx + 1, sy, WEST));
                let south = (anchor(sx, sy, SOUTH), anchor(sx, sy + 1, NORTH));
                let bend =
                    |salt: i64| lattice_at(self.road, i64::from(sx) * 2 + salt, i64::from(sy));
                segments.extend(route(east.0, east.1, true, bend(0)));
                segments.extend(route(south.0, south.1, false, bend(1)));
            }
        }
        segments.retain(|s| {
            s.max_x >= bounds.min_x
                && s.min_x <= bounds.max_x
                && s.max_y >= bounds.min_y
                && s.min_y <= bounds.max_y
        });
        coords
            .iter()
            .map(|c| {
                segments
                    .iter()
                    .any(|s| c.x >= s.min_x && c.x <= s.max_x && c.y >= s.min_y && c.y <= s.max_y)
            })
            .collect()
    }

    /// Where the roads meet site `(sx, sy)` on each side: the ends of the village's exits, or the
    /// junction of an empty site on all four.
    fn anchors_of(&self, sx: i32, sy: i32) -> [WorldCoord; 4] {
        if let Some(settlement) = self.settlement_of_site(sx, sy) {
            return settlement.gates();
        }
        let spacing = self.catalog().spacing;
        let span = (spacing - 2 * JUNCTION_INSET).max(1);
        let pick = |salt: i64| {
            ((lattice_at(self.road, i64::from(sx) * 2 + salt, i64::from(sy) + 40_000)
                * f64::from(span))
            .floor() as i32)
                .min(span - 1)
        };
        let junction = WorldCoord {
            x: sx * spacing + JUNCTION_INSET + pick(0),
            y: sy * spacing + JUNCTION_INSET + pick(1),
        };
        [junction; 4]
    }
}

/// The three straight legs of a road from `from` to `to`: out along the main axis, across at a
/// bend picked by `roll`, and in along the main axis again.
fn route(from: WorldCoord, to: WorldCoord, along_x: bool, roll: f64) -> [WorldRect; 3] {
    let (a, b) = if along_x {
        (from, to)
    } else {
        (
            WorldCoord {
                x: from.y,
                y: from.x,
            },
            WorldCoord { x: to.y, y: to.x },
        )
    };
    let gap = b.x - a.x;
    let bend = if gap > 2 * STRAIGHT {
        a.x + STRAIGHT + (roll * f64::from(gap - 2 * STRAIGHT + 1)).floor() as i32
    } else {
        a.x + gap / 2
    };
    let leg = |x0: i32, y0: i32, x1: i32, y1: i32| {
        let (min_x, max_x) = (x0.min(x1), x0.max(x1));
        let (min_y, max_y) = (y0.min(y1), y0.max(y1));
        if along_x {
            WorldRect {
                min_x,
                min_y,
                max_x,
                max_y,
            }
        } else {
            WorldRect {
                min_x: min_y,
                min_y: min_x,
                max_x: max_y,
                max_y: max_x,
            }
        }
    };
    [
        leg(a.x, a.y, bend, a.y),
        leg(bend, a.y, bend, b.y),
        leg(bend, b.y, b.x, b.y),
    ]
}

#[cfg(test)]
#[path = "network.test.rs"]
mod tests;
