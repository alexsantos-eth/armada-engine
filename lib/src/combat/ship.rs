use iso::combat::{RAISE_TICKS, StructureKind};
use iso::entities::Entity;
use iso::entities::crash_site::CRASHED_SHIP;
use iso::grid::WorldCoord;
use iso::items::HarvestYield;

use super::owned::Owned;
use crate::game::Game;

/// Adds `more` to `yields`, the same items together.
fn gathered(mut yields: Vec<HarvestYield>, more: &[HarvestYield]) -> Vec<HarvestYield> {
    for one in more {
        match yields.iter_mut().find(|held| held.item == one.item) {
            Some(held) => held.amount += one.amount,
            None => yields.push(one.clone()),
        }
    }
    yields
}

impl Game {
    /// What taking `ship` apart gives: its own parts and most of what was spent on it.
    pub(super) fn scrap_of(&self, ship: &Owned) -> Vec<HarvestYield> {
        let yields = |blueprint: &str| {
            let rule = self.items.harvest_rule(blueprint);
            rule.map_or(&[][..], |rule| &rule.yields)
        };
        let own = yields(CRASHED_SHIP).to_vec();
        if ship.blueprint == CRASHED_SHIP {
            own
        } else {
            gathered(own, yields(&ship.blueprint))
        }
    }

    /// Puts the mended ship where the wreck of `ship` lies.
    pub(super) fn raise_wreck(&mut self, ship: &Owned) -> bool {
        let first = self.combat.catalog.level(StructureKind::Ship, 1);
        let Some(blueprint) = first
            .and_then(|level| self.blueprint(&level.blueprint))
            .cloned()
        else {
            return false;
        };
        let (cell, ground) = (ship.cell, ship.ground);
        let _ = self.manager.remove_entity_at(cell.x, cell.y);
        let _ = self
            .manager
            .put_entity(Entity::new(cell.x, cell.y, &blueprint, ground));
        let (fight, catalog) = (&mut self.combat.fight, &self.combat.catalog);
        fight.build(catalog, StructureKind::Ship, cell, ground);
        self.assemble_structure((StructureKind::Ship, 1), (cell, ground), RAISE_TICKS);
        self.settle_structure(cell, ground);
        true
    }

    /// Leaves the wreck again where the mended ship came down.
    pub(super) fn leave_wreck(&mut self, cell: WorldCoord, ground: i32) {
        if let Some(blueprint) = self.blueprint(CRASHED_SHIP).cloned() {
            let wreck = Entity::new(cell.x, cell.y, &blueprint, ground);
            let _ = self.manager.put_entity(wreck);
        }
    }
}

#[cfg(test)]
#[path = "ship.test.rs"]
mod tests;
