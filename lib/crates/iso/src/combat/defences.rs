use super::ailments::Ailment;
use super::arena::{Blow, Combat, CombatEvent, HeroAt};
use super::blows::TOWER_TOP;
use super::catalog::{CombatCatalog, StructureKind, StructureLevel};
use super::raider::{direction, distance};
use super::shots::{Launch, ShotKind};
use super::structures::Structure;
use crate::projection::GridPoint;

/// Columns past its range a tower already looks at whoever comes.
const LOOKOUT: f64 = 2.0;
/// Columns the light of the beacon and the ship's lantern reach.
const BEACON_REACH: f64 = 3.5;
const SHIP_REACH: f64 = 4.0;
/// Health the beacon gives back a tick to a player in its light.
const BEACON_MEND: f64 = 0.12;
/// How wide the breath of a flame tower opens: the cosine of half its angle.
const BREATH_WIDE: f64 = 0.72;
/// Ticks the fire of a tower lasts on a raider.
const BREATH_BURNS: u32 = 48;
/// How far a mine throws whoever it blows up, in columns.
const BLAST_PUSH: f64 = 0.8;
/// Columns a bolt leaps between two raiders, and the share of its damage each leap keeps.
pub const BOLT_LEAP: f64 = 2.8;
const BOLT_KEEPS: f64 = 0.8;
/// Blocks over the feet a bolt goes through a raider.
const BOLT_CHEST: f64 = 0.35;
/// Blocks over the ground the crystal of a spire is.
pub const SPIRE_TOP: f64 = 1.04;

impl Combat {
    /// What stands in the arena takes its turn: towers shoot, totems slow and the beacon heals.
    pub(super) fn step_structures(&mut self, catalog: &CombatCatalog, hero: HeroAt) {
        let calm = !self.raids.raging();
        for index in 0..self.structures.len() {
            if self.structures[index].age(catalog, calm) {
                let cell = self.structures[index].cell;
                self.events.push(CombatEvent::Built { cell });
            }
            let one = self.structures[index].clone();
            if !one.works() {
                continue;
            }
            let stats = one.stats(catalog);
            match one.kind {
                StructureKind::Beacon => self.shelter(&one, BEACON_REACH, hero),
                StructureKind::Ship => {
                    self.shelter(&one, SHIP_REACH, hero);
                    if stats.damage > 0.0 {
                        self.shoot(index, &one, stats, ShotKind::Dart);
                    }
                }
                StructureKind::ResinTotem => self.pulse(index, &one, stats),
                StructureKind::Barricade
                | StructureKind::Camp
                | StructureKind::Fence
                | StructureKind::Wall
                | StructureKind::Gate => {}
                StructureKind::Mine => self.trip(index, &one, stats),
                StructureKind::FlameTower => self.breathe(index, &one, stats),
                StructureKind::AmberSpire => self.discharge(index, &one, stats),
                StructureKind::DartTower => self.shoot(index, &one, stats, ShotKind::Dart),
                StructureKind::BoulderTower => self.shoot(index, &one, stats, ShotKind::Boulder),
            }
        }
    }

    /// A haven's turn: it cures and heals a player within `reach` columns.
    fn shelter(&mut self, one: &Structure, reach: f64, hero: HeroAt) {
        if distance(one.at(), hero.at) <= reach {
            self.hero.ails.clear();
            self.hero.mend(BEACON_MEND);
        }
    }

    /// A totem's turn: it slows whoever is near and, when it is time, stings them all.
    fn pulse(&mut self, index: usize, one: &Structure, stats: &StructureLevel) {
        let near = self.nearest(one.at(), stats.range, usize::MAX);
        let stings = one.cooldown == 0 && !near.is_empty();
        let damage = stats.damage * self.hero.masonry(one.kind);
        for raider in near {
            self.raiders[raider].slow_down(stats.slow, 4);
            if stings {
                self.strike(raider, damage, one.at(), (0.0, Blow::Resin));
            }
        }
        if stings {
            self.structures[index].cooldown = stats.cooldown;
            self.structures[index].kick(one.at());
            self.events.push(CombatEvent::Pulsed {
                cell: one.cell,
                radius: stats.range,
            });
        }
    }

    /// A mine's turn: loaded and stepped on, it blows up everyone around and starts loading again.
    fn trip(&mut self, index: usize, one: &Structure, stats: &StructureLevel) {
        if one.cooldown > 0 || self.nearest(one.at(), stats.range, 1).is_empty() {
            return;
        }
        let masonry = self.hero.masonry(one.kind);
        self.events.push(CombatEvent::Blasted {
            cell: one.cell,
            radius: stats.splash,
        });
        for raider in self.nearest(one.at(), stats.splash, usize::MAX) {
            self.strike(
                raider,
                stats.damage * masonry,
                one.at(),
                (BLAST_PUSH, Blow::Blast),
            );
            if stats.burn > 0.0 {
                self.afflict(raider, Ailment::Burn, stats.burn * masonry, BREATH_BURNS);
            }
            self.afflict(raider, Ailment::Daze, 0.0, stats.daze);
        }
        self.structures[index].cooldown = stats.cooldown;
    }

    /// Has the defence at `index` look at `target`, and tells whether it can strike it now.
    fn aims_at(&mut self, index: usize, target: usize, stats: &StructureLevel) -> bool {
        let to = self.raiders[target].at;
        let one = &mut self.structures[index];
        one.face(to);
        one.cooldown == 0 && distance(one.at(), to) <= stats.range
    }

    /// A tower's turn: it looks at the raider it will shoot and, once it is loaded, shoots it.
    fn shoot(&mut self, index: usize, one: &Structure, stats: &StructureLevel, kind: ShotKind) {
        let Some(&target) = self.unspoken(one.at(), stats.range + LOOKOUT, 1).first() else {
            return;
        };
        if !self.aims_at(index, target, stats) {
            return;
        }
        let to = self.raiders[target].at;
        let launch = Launch {
            kind,
            from: one.at(),
            height: f64::from(one.ground) + TOWER_TOP,
            damage: stats.damage * self.hero.masonry(one.kind),
            splash: stats.splash,
            venom: stats.venom * self.hero.masonry(one.kind),
        };
        self.launch(launch, target);
        self.structures[index].cooldown = stats.cooldown;
        self.structures[index].kick(to);
    }

    /// A flame tower's turn: once loaded, fire over everyone in the cone towards the nearest raider.
    fn breathe(&mut self, index: usize, one: &Structure, stats: &StructureLevel) {
        let Some(&first) = self.nearest(one.at(), stats.range + LOOKOUT, 1).first() else {
            return;
        };
        if !self.aims_at(index, first, stats) {
            return;
        }
        let near = self.nearest(one.at(), stats.range, usize::MAX);
        let to = self.raiders[first].at;
        let way = direction(one.at(), to).unwrap_or_default();
        let masonry = self.hero.masonry(one.kind);
        for raider in near {
            let at = self.raiders[raider].at;
            let towards = direction(one.at(), at).unwrap_or(way);
            if towards.x * way.x + towards.y * way.y < BREATH_WIDE {
                continue;
            }
            self.strike(raider, stats.damage * masonry, one.at(), (0.1, Blow::Flame));
            self.afflict(raider, Ailment::Burn, stats.burn * masonry, BREATH_BURNS);
        }
        self.events.push(CombatEvent::Breathed {
            cell: one.cell,
            way,
            reach: stats.range,
        });
        self.structures[index].cooldown = stats.cooldown;
        self.structures[index].kick(to);
    }

    /// A spire's turn: once loaded, a bolt at the nearest raider that leaps on to the next ones.
    fn discharge(&mut self, index: usize, one: &Structure, stats: &StructureLevel) {
        let Some(&first) = self.nearest(one.at(), stats.range + LOOKOUT, 1).first() else {
            return;
        };
        if !self.aims_at(index, first, stats) {
            return;
        }
        let to = self.raiders[first].at;
        let mut hit = vec![first];
        while hit.len() <= stats.chain as usize {
            let from = self.raiders[hit[hit.len() - 1]].at;
            let next = self
                .nearest(from, BOLT_LEAP, usize::MAX)
                .into_iter()
                .find(|other| !hit.contains(other));
            match next {
                Some(next) => hit.push(next),
                None => break,
            }
        }
        let mut path = vec![(one.at(), f64::from(one.ground) + SPIRE_TOP)];
        let mut damage = stats.damage * self.hero.masonry(one.kind);
        let mut from = one.at();
        for raider in hit {
            let (at, level) = (self.raiders[raider].at, self.raiders[raider].level);
            path.push((at, level + BOLT_CHEST));
            self.strike(raider, damage, from, (0.15, Blow::Bolt));
            self.afflict(raider, Ailment::Daze, 0.0, stats.daze);
            damage *= BOLT_KEEPS;
            from = at;
        }
        self.events.push(CombatEvent::Discharged { path });
        self.structures[index].cooldown = stats.cooldown;
        self.structures[index].kick(to);
    }

    /// Whoever strikes the player or a barricade is stung back for `damage` from `from`.
    pub(super) fn sting(&mut self, raider: usize, damage: f64, from: GridPoint) {
        if damage > 0.0 {
            self.strike(raider, damage, from, (0.45, Blow::Thorns));
        }
    }
}

#[cfg(test)]
#[path = "defences.test.rs"]
mod tests;
