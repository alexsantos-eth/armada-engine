use super::ground::{Drops, Left};
use crate::debris::PartsCatalog;
use crate::items::ItemCatalog;
use crate::projection::GridPoint;
use crate::random::RandomStream;
use crate::terrain::TerrainMaterial;

/// The most loose items lying around the player at once.
pub const LOOSE_MAX: usize = 14;
/// Columns from the player a loose item turns up at, the nearest and the furthest: out of a phone's screen.
pub const LOOSE_RING: (f64, f64) = (8.5, 15.0);
/// The nearest one may lie when the world opens, so there is something to walk to from the start.
const LOOSE_OPENING: f64 = 2.5;
/// Columns from the player past which a loose item is forgotten.
pub const LOOSE_LOST: f64 = 24.0;
/// Columns the player walks between two that turn up.
pub const LOOSE_EVERY: f64 = 2.4;
/// Places tried for each one.
const LOOSE_TRIES: usize = 6;
/// Columns two loose items keep between them.
const LOOSE_APART: f64 = 2.0;

/// What the ground of a column offers a loose item.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub surface: TerrainMaterial,
    pub elevation: f64,
}

/// Leaves loose items on the ground as the player explores: walking brings them, waiting does not.
#[derive(Clone, Debug)]
pub struct Forage {
    /// Where the player was when the last one turned up.
    last: Option<GridPoint>,
    random: RandomStream,
}

impl Forage {
    /// The one of a world, its scatter drawn from `seed`.
    pub fn new(seed: u64) -> Self {
        Self {
            last: None,
            random: RandomStream::new(seed),
        }
    }

    /// Follows the player to `at`; `spot_at` tells what a column offers, if it is free.
    pub fn step(
        &mut self,
        at: GridPoint,
        drops: &mut Drops,
        (items, looks): (&ItemCatalog, &PartsCatalog),
        spot_at: &dyn Fn(i32, i32) -> Option<Spot>,
    ) {
        let opening = self.last.is_none();
        let walked = self
            .last
            .map_or(f64::INFINITY, |last| (at.x - last.x).hypot(at.y - last.y));
        if walked < LOOSE_EVERY {
            return;
        }
        self.last = Some(at);
        drops.forget_loose(at, LOOSE_LOST);
        let (nearest, count) = if opening {
            (LOOSE_OPENING, LOOSE_MAX)
        } else {
            (LOOSE_RING.0, 1)
        };
        for _ in 0..count {
            if drops.loose().count() < LOOSE_MAX {
                self.leave_one(at, nearest, drops, (items, looks), spot_at);
            }
        }
    }

    /// Leaves one between `nearest` columns and the end of the ring, if a place turns up.
    fn leave_one(
        &mut self,
        at: GridPoint,
        nearest: f64,
        drops: &mut Drops,
        (items, looks): (&ItemCatalog, &PartsCatalog),
        spot_at: &dyn Fn(i32, i32) -> Option<Spot>,
    ) {
        for _ in 0..LOOSE_TRIES {
            let angle = self.random.roll() * std::f64::consts::TAU;
            let far = nearest + self.random.roll() * (LOOSE_RING.1 - nearest);
            let place = GridPoint {
                x: (at.x + angle.cos() * far).round(),
                y: (at.y + angle.sin() * far).round(),
            };
            let crowded = drops
                .loose()
                .any(|other| (other.at.x - place.x).hypot(other.at.y - place.y) < LOOSE_APART);
            let Some(spot) = spot_at(place.x as i32, place.y as i32).filter(|_| !crowded) else {
                continue;
            };
            let Some((item, piece)) = self
                .pick(spot.surface, items)
                .and_then(|item| Some((item, looks.look(item)?)))
            else {
                continue;
            };
            drops.leave(Left {
                item,
                amount: 1,
                at: place,
                from: place,
                elevation: spot.elevation,
                loose: true,
                piece: piece.clone(),
            });
            return;
        }
    }

    /// An item that lies loose on `surface`, by weight.
    fn pick<'a>(&mut self, surface: TerrainMaterial, items: &'a ItemCatalog) -> Option<&'a str> {
        let found: Vec<(&str, u32)> = items
            .item_ids()
            .into_iter()
            .filter_map(|id| {
                let loose = items.item(id)?.loose.as_ref()?;
                loose
                    .surfaces
                    .contains(&surface)
                    .then_some((id, loose.weight))
            })
            .collect();
        let total: u32 = found.iter().map(|(_, weight)| weight).sum();
        let mut left = self.random.roll() * f64::from(total);
        found.into_iter().find_map(|(id, weight)| {
            left -= f64::from(weight);
            (left < 0.0).then_some(id)
        })
    }
}

#[cfg(test)]
#[path = "forage.test.rs"]
mod tests;
