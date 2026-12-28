use std::cmp::Ordering;
use std::collections::BinaryHeap;

use super::raider::column_of;
use crate::grid::WorldCoord;
use crate::player::physics::PlayerObstacle;
use crate::projection::GridPoint;
use crate::terrain::{TerrainColumn, TerrainMaterial};

/// What a raid needs to know of the world: the dry level of a column and what stands in the way.
pub trait ArenaGround {
    /// The level of the column at `(x, y)`, or `None` where nobody walks (water, unknown ground).
    fn level_at(&self, x: i32, y: i32) -> Option<i32>;
    /// The cells something solid stands on within `radius` columns of `centre`.
    fn solids_around(&self, centre: WorldCoord, radius: i32) -> Vec<WorldCoord>;
    /// The column at `(x, y)` as whoever walks like the player finds it; meadow where only the level is known.
    fn column_under(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        self.level_at(x, y).map(|elevation| TerrainColumn {
            coord: WorldCoord { x, y },
            elevation,
            surface: TerrainMaterial::Grass,
            walkable: true,
        })
    }
    /// What stands on `(x, y)` for them to bump into.
    fn bodies_on(&self, _: i32, _: i32) -> Vec<PlayerObstacle> {
        Vec::new()
    }
}

/// The ground of the raid: a square of columns around the player, each open at a level or closed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArenaMap {
    corner: WorldCoord,
    side: i32,
    levels: Vec<Option<i32>>,
}

impl ArenaMap {
    /// The square of `radius` columns around `centre`, read once from the ground.
    pub fn read<G: ArenaGround + ?Sized>(ground: &G, centre: WorldCoord, radius: i32) -> Self {
        let side = radius * 2 + 1;
        let corner = WorldCoord {
            x: centre.x - radius,
            y: centre.y - radius,
        };
        let levels = (0..side * side)
            .map(|at| ground.level_at(corner.x + at % side, corner.y + at / side))
            .collect();
        let mut map = Self {
            corner,
            side,
            levels,
        };
        for cell in ground.solids_around(centre, radius) {
            if let Some(at) = map.index(cell) {
                map.levels[at] = None;
            }
        }
        map
    }

    /// Where `cell` is kept, if it is inside the square.
    fn index(&self, cell: WorldCoord) -> Option<usize> {
        let (x, y) = (cell.x - self.corner.x, cell.y - self.corner.y);
        ((0..self.side).contains(&x) && (0..self.side).contains(&y))
            .then(|| (y * self.side + x) as usize)
    }

    /// The cell kept at `index`.
    fn cell(&self, index: usize) -> WorldCoord {
        let at = index as i32;
        WorldCoord {
            x: self.corner.x + at % self.side,
            y: self.corner.y + at / self.side,
        }
    }

    /// The level of `cell`, or `None` when it is closed or outside.
    pub fn level(&self, cell: WorldCoord) -> Option<i32> {
        self.levels[self.index(cell)?]
    }

    /// Closes `cell` to whoever walks.
    pub fn close(&mut self, cell: WorldCoord) {
        if let Some(at) = self.index(cell) {
            self.levels[at] = None;
        }
    }

    /// Whether a raider at level `from` can step onto `cell`: open, and one block up or down at most.
    pub fn opens(&self, cell: WorldCoord, from: i32) -> bool {
        self.level(cell)
            .is_some_and(|level| (level - from).abs() <= 1)
    }

    /// Where someone at `at` ends up going `(dx, dy)`, sliding along whatever closes the way.
    pub fn slide(&self, (at, level): (GridPoint, f64), (dx, dy): (f64, f64)) -> Option<GridPoint> {
        let here = column_of(at);
        let from = self.level(here).unwrap_or(level.round() as i32);
        [(dx, dy), (dx, 0.0), (0.0, dy)]
            .into_iter()
            .map(|(dx, dy)| GridPoint {
                x: at.x + dx,
                y: at.y + dy,
            })
            .find(|to| {
                let cell = column_of(*to);
                cell == here || self.opens(cell, from)
            })
    }
}

/// A cell of the flood and what it costs to walk from it, the cheapest first out of the heap.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reached {
    cost: f64,
    at: usize,
}

impl Eq for Reached {}

impl Ord for Reached {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .total_cmp(&self.cost)
            .then_with(|| other.at.cmp(&self.at))
    }
}

impl PartialOrd for Reached {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// The eight neighbours of a cell, the straight ones first.
const AROUND: [(i32, i32); 8] = [
    (1, 0),
    (0, 1),
    (-1, 0),
    (0, -1),
    (1, 1),
    (-1, 1),
    (-1, -1),
    (1, -1),
];
/// What climbing or dropping a block adds to a step.
const LEVEL_COST: f64 = 0.8;

/// The way to the nearest prey from every cell of the arena.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowField {
    costs: Vec<f64>,
    next: Vec<Option<usize>>,
}

impl FlowField {
    /// Floods `map` from the cells of the prey, each with a head start: the lower, the more tempting.
    pub fn flood(map: &ArenaMap, prey: &[(WorldCoord, f64)]) -> Self {
        let mut costs = vec![f64::INFINITY; map.levels.len()];
        let mut next = vec![None; map.levels.len()];
        let mut heap = BinaryHeap::new();
        for &(cell, cost) in prey {
            if let Some(at) = map.index(cell)
                && cost < costs[at]
            {
                costs[at] = cost;
                heap.push(Reached { cost, at });
            }
        }
        while let Some(Reached { cost, at }) = heap.pop() {
            if cost > costs[at] {
                continue;
            }
            let here = map.cell(at);
            for (dx, dy) in AROUND {
                let cell = WorldCoord {
                    x: here.x + dx,
                    y: here.y + dy,
                };
                let Some(level) = map.level(cell) else {
                    continue;
                };
                let own = map.level(here).unwrap_or(level);
                let corner = dx != 0 && dy != 0;
                let cut = |x: i32, y: i32| !map.opens(WorldCoord { x, y }, level);
                if (level - own).abs() > 1
                    || corner && (cut(here.x + dx, here.y) || cut(here.x, here.y + dy))
                {
                    continue;
                }
                let step = if corner {
                    std::f64::consts::SQRT_2
                } else {
                    1.0
                };
                let total = cost + step + LEVEL_COST * f64::from((level - own).abs());
                let Some(to) = map.index(cell) else {
                    continue;
                };
                if total < costs[to] {
                    costs[to] = total;
                    next[to] = Some(at);
                    heap.push(Reached {
                        cost: total,
                        at: to,
                    });
                }
            }
        }
        Self { costs, next }
    }

    /// The next cell from `cell` on the way to the prey, or `None` where there is none or no way.
    pub fn toward(&self, map: &ArenaMap, cell: WorldCoord) -> Option<WorldCoord> {
        self.next[map.index(cell)?].map(|at| map.cell(at))
    }

    /// What it costs to reach the prey from `cell`; infinite with no way there.
    pub fn cost(&self, map: &ArenaMap, cell: WorldCoord) -> f64 {
        map.index(cell).map_or(f64::INFINITY, |at| self.costs[at])
    }
}

#[cfg(test)]
#[path = "field.test.rs"]
pub(crate) mod tests;
