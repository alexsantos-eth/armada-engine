use std::collections::HashMap;

use iso::combat::{CombatCatalog, Structure, StructureKind};
use iso::grid::WorldCoord;
use iso::projection::GridPoint;

/// The directions a machine is drawn in (`TURNS` in artifacts/vox/clay/vox_turrets.py).
pub(crate) const TURNS: usize = 16;
/// Radians a second a machine turns at.
const TURN_PACE: f64 = 8.0;
/// The share of its reload a tower that shot stays loosed for.
const LOOSED: f64 = 0.45;

/// Where every tower that aims is looking: it turns towards its raider instead of jumping there.
#[derive(Clone, Debug, Default)]
pub(crate) struct Turrets {
    angles: HashMap<WorldCoord, f64>,
}

/// The two sprites of a tower that aims: the tower without its machine, and the machine as it looks now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TurretArt {
    pub(crate) body: String,
    pub(crate) machine: String,
}

/// Whether `one` carries a machine that looks at who it shoots; the ship does from its second level.
pub(crate) const fn aims(one: &Structure) -> bool {
    match one.kind {
        StructureKind::DartTower
        | StructureKind::BoulderTower
        | StructureKind::FlameTower
        | StructureKind::AmberSpire => true,
        StructureKind::Ship => one.level > 1,
        _ => false,
    }
}

/// The angle of a direction of the ground about the model: 0 along its +x, which runs down-right on screen.
fn angle_of(way: GridPoint) -> f64 {
    (-way.x).atan2(-way.y)
}

/// The shortest way round from one angle to another, from half a turn back to half a turn on.
fn way_round(from: f64, to: f64) -> f64 {
    let whole = std::f64::consts::TAU;
    (to - from + whole / 2.0).rem_euclid(whole) - whole / 2.0
}

/// The drawn direction closest to an angle.
fn turn_of(angle: f64) -> usize {
    let step = std::f64::consts::TAU / TURNS as f64;
    (angle / step).round().rem_euclid(TURNS as f64) as usize % TURNS
}

impl Turrets {
    /// Turns every machine towards where its tower aims for `elapsed_ms`; a tower that is gone is forgotten.
    pub(crate) fn advance(&mut self, structures: &[Structure], elapsed_ms: f64) {
        let most = TURN_PACE * elapsed_ms.max(0.0) / 1000.0;
        let last = std::mem::take(&mut self.angles);
        for one in structures.iter().filter(|one| aims(one)) {
            let wanted = angle_of(one.aim);
            let angle = last.get(&one.cell).map_or(wanted, |angle| {
                angle + way_round(*angle, wanted).clamp(-most, most)
            });
            self.angles.insert(one.cell, angle);
        }
    }

    /// The sprites `one` is drawn with, or `None` if it does not aim.
    pub(crate) fn art_of(&self, one: &Structure, catalog: &CombatCatalog) -> Option<TurretArt> {
        if !aims(one) {
            return None;
        }
        let angle = self.angles.get(&one.cell).copied();
        let turn = turn_of(angle.unwrap_or_else(|| angle_of(one.aim)));
        let reload = f64::from(one.stats(catalog).cooldown);
        let loosed = f64::from(one.cooldown) > reload * (1.0 - LOOSED);
        let pose = if loosed { "loosed" } else { "loaded" };
        let name = format!("/assets/turret/{}_{}", one.kind.key(), one.level);
        Some(TurretArt {
            body: format!("{name}_body.png"),
            machine: format!("{name}_{pose}_{turn:02}.png"),
        })
    }
}

#[cfg(test)]
#[path = "turret.test.rs"]
mod tests;
