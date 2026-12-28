use super::catalog::{CombatCatalog, StructureKind, StructureLevel};
use super::raider::direction;
use crate::grid::WorldCoord;
use crate::projection::GridPoint;

/// The share of its health a structure gets back a tick while it is calm.
const REPAIR_STEP: f64 = 0.0015;
/// Ticks a hit shows on a structure.
pub const SHAKEN_TICKS: u32 = 8;
/// Ticks a new structure takes to put itself together, and one more level.
pub const BUILD_TICKS: u32 = 30;
pub const RAISE_TICKS: u32 = 16;
/// Ticks a structure recoils after its blow.
pub const RECOIL_TICKS: u32 = 7;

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
    /// Ticks until it is put together; meanwhile it does nothing.
    pub rising: u32,
    /// Ticks the recoil of its last blow still shows, and the way it looks: to its raider.
    pub recoil: u32,
    pub aim: GridPoint,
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
            rising: BUILD_TICKS,
            recoil: 0,
            aim: GridPoint { x: 1.0, y: 0.0 },
        }
    }

    /// The middle of the ground it stands on.
    pub fn at(&self) -> GridPoint {
        let half = f64::from(self.kind.side() - 1) / 2.0;
        GridPoint {
            x: f64::from(self.cell.x) + half,
            y: f64::from(self.cell.y) + half,
        }
    }

    /// The cells it takes.
    pub fn cells(&self) -> impl Iterator<Item = WorldCoord> + use<> {
        let (cell, side) = (self.cell, i32::from(self.kind.side()));
        (0..side * side).map(move |step| WorldCoord {
            x: cell.x + step % side,
            y: cell.y + step / side,
        })
    }

    /// The point of its ground nearest to `from`, where whoever comes for it stops.
    pub fn near(&self, from: GridPoint) -> GridPoint {
        let far = f64::from(self.kind.side() - 1);
        let within = |at: f64, corner: i32| at.clamp(f64::from(corner), f64::from(corner) + far);
        GridPoint {
            x: within(from.x, self.cell.x),
            y: within(from.y, self.cell.y),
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
        self.rising = self.rising.max(RAISE_TICKS);
        true
    }

    /// Whether it is put together and does its work.
    pub const fn works(&self) -> bool {
        self.rising == 0
    }

    /// Kicks back from a blow sent towards `to`.
    pub fn kick(&mut self, to: GridPoint) {
        self.recoil = RECOIL_TICKS;
        self.face(to);
    }

    /// Looks towards `to`.
    pub fn face(&mut self, to: GridPoint) {
        if let Some(way) = direction(self.at(), to) {
            self.aim = way;
        }
    }

    /// Takes a blow; tells whether it came down.
    pub fn hit(&mut self, damage: f64) -> bool {
        self.health -= damage;
        self.shaken = SHAKEN_TICKS;
        self.health <= 0.0
    }

    /// Lets a tick go by; `calm` closes its cracks. Tells whether it was just put together.
    pub fn age(&mut self, catalog: &CombatCatalog, calm: bool) -> bool {
        let rose = self.rising == 1;
        if rose {
            self.shaken = SHAKEN_TICKS + 1;
        }
        self.rising = self.rising.saturating_sub(1);
        self.recoil = self.recoil.saturating_sub(1);
        self.cooldown = self.cooldown.saturating_sub(1);
        self.shaken = self.shaken.saturating_sub(1);
        if calm {
            let full = self.stats(catalog).health;
            self.health = (self.health + full * REPAIR_STEP).min(full);
        }
        rose
    }
}

#[cfg(test)]
#[path = "structures.test.rs"]
mod tests;
