use iso::combat::{StructureKind, stands_as, stood_blueprint};
use iso::entities::Entity;
use iso::grid::{WorldCoord, to_chunk_coord};
use iso::projection::GridPoint;
use iso::services::{AudioService, SoundEvent};

use super::session::point_of;
use crate::game::Game;

/// Columns from the player at which a gate swings open, and from which it shuts again.
const OPENS: f64 = 1.45;
const SHUTS: f64 = 1.9;

/// Whether a gate `far` columns from the player is open, given whether it was.
pub(crate) fn swings_open(far: f64, open: bool) -> bool {
    far < if open { SHUTS } else { OPENS }
}

/// A fence, a wall or a gate whose entity no longer matches how it stands.
struct Change {
    cell: WorldCoord,
    ground: i32,
    blueprint: String,
    /// Whether it is a gate that opens or shuts.
    swings: bool,
}

impl Game {
    /// The type of the entity anchored on `cell`.
    fn stands_there(&self, cell: WorldCoord) -> Option<&str> {
        self.manager
            .entities_chunk(to_chunk_coord(cell))?
            .iter()
            .find(|entity| (entity.x(), entity.y()) == (cell.x, cell.y))
            .map(Entity::type_)
    }

    /// Has every fence join its neighbours and every gate open for a player at `hero`.
    pub(crate) fn dress_fences(&mut self, hero: GridPoint) {
        let mut changes = Vec::new();
        for one in self.combat.fight.structures() {
            if !one.kind.bars() {
                continue;
            }
            let base = &one.stats(&self.combat.catalog).blueprint;
            let Some(now) = self.stands_there(one.cell) else {
                continue;
            };
            if !stands_as(one.kind, base, now) {
                continue;
            }
            let mut stand = self.combat.fight.stand_on(one.cell);
            let gate = one.kind == StructureKind::Gate;
            if gate {
                let at = point_of(one.cell);
                let far = (at.x - hero.x).hypot(at.y - hero.y);
                stand.open = swings_open(far, now.ends_with("_open"));
            }
            let due = stood_blueprint(one.kind, base, stand);
            if due != now {
                changes.push(Change {
                    cell: one.cell,
                    ground: one.ground,
                    swings: gate && due.ends_with("_open") != now.ends_with("_open"),
                    blueprint: due,
                });
            }
        }
        for change in changes {
            self.redress(&change);
        }
    }

    /// Swaps the entity of a fence for the one it stands as now.
    fn redress(&mut self, change: &Change) {
        let cell = change.cell;
        let Some(blueprint) = self.blueprint(&change.blueprint).cloned() else {
            return;
        };
        let _ = self.manager.remove_entity_at(cell.x, cell.y);
        let entity = Entity::new(cell.x, cell.y, &blueprint, change.ground);
        let _ = self.manager.put_entity(entity);
        if let Some(shadows) = self.shadows.as_mut() {
            shadows.erase(&self.manager, iso::harvest::shadow_area(cell));
        }
        if change.swings && self.combat.first_heard(SoundEvent::GateSwing) {
            self.audio.play(SoundEvent::GateSwing);
        }
    }
}

#[cfg(test)]
#[path = "fencing.test.rs"]
mod tests;
