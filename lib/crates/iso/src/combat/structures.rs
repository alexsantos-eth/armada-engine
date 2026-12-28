use super::catalog::{CombatCatalog, StructureKind, StructureLevel};
use crate::grid::WorldCoord;
use crate::projection::GridPoint;

/// The share of its health a structure gets back a tick while it is calm.
const REPAIR_STEP: f64 = 0.0015;
/// Ticks a hit shows on a structure.
pub const SHAKEN_TICKS: u32 = 6;

/// A tower, a totem or a beacon standing in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Structure {
    pub cell: WorldCoord,
    /// The level of the ground it stands on.
    pub ground: i32,
    pub kind: StructureKind,
    /// Its level, from 1.
    pub level: u8,
    pub health: f64,
    /// Ticks until its next blow.
    pub cooldown: u32,
    /// Ticks the last hit still shows.
    pub shaken: u32,
}

impl Structure {
    /// A structure just built, whole and ready.
    pub fn built(
        catalog: &CombatCatalog,
        kind: StructureKind,
        cell: WorldCoord,
        ground: i32,
    ) -> Self {
        Self {
            cell,
            ground,
            kind,
            level: 1,
            health: catalog.structure(kind).levels[0].health,
            cooldown: 0,
            shaken: 0,
        }
    }

    /// The point of the ground it stands on.
    pub fn at(&self) -> GridPoint {
        GridPoint {
            x: f64::from(self.cell.x),
            y: f64::from(self.cell.y),
        }
    }

    /// The numbers of its level.
    pub fn stats<'a>(&self, catalog: &'a CombatCatalog) -> &'a StructureLevel {
        let levels = &catalog.structure(self.kind).levels;
        &levels[usize::from(self.level.max(1) - 1).min(levels.len() - 1)]
    }

    /// The numbers of the level above, if there is one.
    pub fn above<'a>(&self, catalog: &'a CombatCatalog) -> Option<&'a StructureLevel> {
        catalog.level(self.kind, self.level + 1)
    }

    /// The share of its health it has left.
    pub fn share(&self, catalog: &CombatCatalog) -> f64 {
        (self.health / self.stats(catalog).health).clamp(0.0, 1.0)
    }

    /// Goes up a level, whole again; tells whether there was one.
    pub fn raise(&mut self, catalog: &CombatCatalog) -> bool {
        let Some(above) = self.above(catalog) else {
            return false;
        };
        self.health = above.health;
        self.level += 1;
        true
    }

    /// Takes a blow; tells whether it came down.
    pub fn hit(&mut self, damage: f64) -> bool {
        self.health -= damage;
        self.shaken = SHAKEN_TICKS;
        self.health <= 0.0
    }

    /// Lets a tick go by; `calm` closes its cracks.
    pub fn age(&mut self, catalog: &CombatCatalog, calm: bool) {
        self.cooldown = self.cooldown.saturating_sub(1);
        self.shaken = self.shaken.saturating_sub(1);
        if calm {
            let full = self.stats(catalog).health;
            self.health = (self.health + full * REPAIR_STEP).min(full);
        }
    }
}

#[cfg(test)]
#[path = "structures.test.rs"]
mod tests;
