use super::ailments::Ailment;
use super::arena::{Blow, Combat, CombatEvent, HeroAt};
use super::hero::Upgrade;
use super::raider::distance;
use crate::projection::GridPoint;

/// Ticks between two bolts of the storm at its first rank, and what each rank takes off.
const STORM_TICKS: (f64, f64) = (78.0, 9.0);
/// Damage of a bolt at its first rank and what each rank adds.
const STORM_DAMAGE: (f64, f64) = (12.0, 7.0);
/// Columns from the player a bolt falls within, and how wide it bursts.
const STORM_RANGE: f64 = 6.5;
pub const STORM_RADIUS: f64 = 1.15;
/// Columns the player walks between two embers of its trail.
const EMBER_EVERY: f64 = 0.65;
/// Ticks an ember glows for, and what each rank adds.
const EMBER_TICKS: (u32, u32) = (50, 14);
/// Columns from which an ember sets fire to a raider.
const EMBER_HIT: f64 = 0.5;
/// Damage of each beat of the fire it sets, what each rank adds, and the ticks it lasts.
const EMBER_BURN: (f64, f64, u32) = (0.7, 0.5, 30);
/// The most embers that glow at once.
pub const EMBERS_MAX: usize = 28;

/// An ember the player left behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ember {
    pub at: GridPoint,
    pub level: f64,
    /// Ticks it still glows for, and the ones it began with.
    pub left: u32,
    pub full: u32,
}

impl Ember {
    /// The share of its glow that is left.
    pub fn glow(&self) -> f64 {
        f64::from(self.left) / f64::from(self.full.max(1))
    }
}

impl Combat {
    /// The embers of the player's trail.
    pub fn embers(&self) -> &[Ember] {
        &self.embers
    }

    /// The share of a tick of what the player's upgrades do on their own: the storm and the trail.
    pub(super) fn step_powers(&mut self, hero: HeroAt) {
        self.step_storm(hero);
        self.step_trail(hero);
    }

    /// Lightning falls on one of the raiders close by, and bursts over whoever is next to it.
    fn step_storm(&mut self, hero: HeroAt) {
        let rank = f64::from(self.hero.rank(Upgrade::Storm));
        self.storm -= 1.0;
        if rank == 0.0 || self.storm > 0.0 {
            return;
        }
        let near = self.nearest(hero.at, STORM_RANGE, usize::MAX);
        if near.is_empty() {
            return;
        }
        let pick = (self.random.roll() * near.len() as f64) as usize;
        let chosen = near[pick.min(near.len() - 1)];
        self.storm = (STORM_TICKS.0 - STORM_TICKS.1 * rank) * self.hero.haste();
        let (at, level) = (self.raiders[chosen].at, self.raiders[chosen].level);
        self.events.push(CombatEvent::Lightning { at, level });
        let damage = (STORM_DAMAGE.0 + STORM_DAMAGE.1 * (rank - 1.0)) * self.hero.might();
        for index in self.nearest(at, STORM_RADIUS, usize::MAX) {
            let share = if index == chosen { 1.0 } else { 0.6 };
            self.strike(index, damage * share, at, (0.25, Blow::Bolt));
        }
    }

    /// The embers fade, burn whoever steps on them and new ones fall behind a player on the move.
    fn step_trail(&mut self, hero: HeroAt) {
        self.embers.retain_mut(|ember| {
            ember.left = ember.left.saturating_sub(1);
            ember.left > 0
        });
        let rank = self.hero.rank(Upgrade::Trail);
        if rank == 0 {
            return;
        }
        let burn = (EMBER_BURN.0 + EMBER_BURN.1 * f64::from(rank)) * self.hero.might();
        for index in 0..self.raiders.len() {
            let raider = &self.raiders[index];
            let on_fire = self.embers.iter().any(|ember| {
                distance(ember.at, raider.at) <= EMBER_HIT
                    && (ember.level - raider.level).abs() <= 1.0
            });
            if on_fire {
                self.afflict(index, Ailment::Burn, burn, EMBER_BURN.2);
            }
        }
        let walked = self
            .last_ember
            .is_none_or(|last| distance(last, hero.at) >= EMBER_EVERY);
        if !walked || !self.raids.raging() {
            return;
        }
        self.last_ember = Some(hero.at);
        if self.embers.len() >= EMBERS_MAX {
            self.embers.remove(0);
        }
        let full = EMBER_TICKS.0 + EMBER_TICKS.1 * u32::from(rank);
        self.embers.push(Ember {
            at: hero.at,
            level: hero.level,
            left: full,
            full,
        });
    }
}

#[cfg(test)]
#[path = "powers.test.rs"]
mod tests;
