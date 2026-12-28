use super::arena::{Blow, Combat, CombatEvent, HeroAt, LEVEL_REACH};
use super::catalog::{CombatCatalog, RaiderKind, StructureKind, StructureLevel};
use super::hero::Upgrade;
use super::raider::distance;
use super::shots::{Launch, Shot, ShotKind};
use super::structures::Structure;
use super::wisp::{WispCue, WispSkill};
use crate::projection::GridPoint;

/// Height the player's stones leave from, over the feet.
pub const HERO_HAND: f64 = 0.62;
/// Height a tower shoots from, over the ground.
pub const TOWER_TOP: f64 = 1.25;
/// Columns past its range a tower already looks at whoever comes.
const LOOKOUT: f64 = 2.0;
/// The player's stones: reach, damage, ticks between two throws.
const SLING_RANGE: f64 = 5.0;
const SLING_DAMAGE: f64 = 5.0;
const SLING_TICKS: f64 = 17.0;
/// Ticks before a throw the arm winds back for it.
const WIND_TICKS: f64 = 3.0;
/// The coconuts: how far they circle, how much they turn a tick and how far they hit.
pub const ORBIT_RADIUS: f64 = 1.35;
const ORBIT_TURN: f64 = 0.17;
const ORBIT_HIT: f64 = 0.42;
const ORBIT_AGAIN: u32 = 9;
/// Columns the wisp leaps, and what each rank adds.
const WISP_RANGE: (f64, f64) = (3.4, 0.3);
/// Ticks the wisp rests between two leaps, and what each rank takes off.
const WISP_REST: (f64, f64) = (44.0, 4.0);
/// What the wisp takes off a raider, and what each rank adds.
const WISP_DAMAGE: (f64, f64) = (4.0, 3.0);
/// What each bite of its fire takes, what each rank adds, and the ticks it burns.
const WISP_BURN: (f64, f64, u32) = (0.5, 0.5, 40);
/// The rank from which the fire jumps to whoever is near, how far, and what each rank adds.
const WISP_SPREAD: (u8, f64, f64) = (3, 0.55, 0.15);
/// The ring of a new upgrade: how far it goes, what it takes off and how far it shoves.
pub const NOVA_RADIUS: f64 = 3.2;
const NOVA_DAMAGE: f64 = 5.0;
const NOVA_PUSH: f64 = 0.9;
/// Health the beacon gives back a tick to a player in its light.
const BEACON_MEND: f64 = 0.12;

impl ShotKind {
    /// What a raider it hits was hit by.
    const fn blow(self) -> Blow {
        match self {
            Self::Stone => Blow::Stone,
            Self::Dart => Blow::Dart,
            Self::Boulder => Blow::Boulder,
        }
    }
}

impl Combat {
    /// Where each coconut is over the ground around `hero`, `alpha` of the way between two ticks.
    pub fn orbit(&self, hero: GridPoint, alpha: f64) -> Vec<GridPoint> {
        let rank = self.hero.rank(Upgrade::Orbit);
        if rank == 0 {
            return Vec::new();
        }
        let count = usize::from(rank) + 1;
        let turn = self.spin.0 + (self.spin.1 - self.spin.0) * alpha;
        (0..count)
            .map(|index| {
                let angle = turn + std::f64::consts::TAU * index as f64 / count as f64;
                GridPoint {
                    x: hero.x + angle.cos() * ORBIT_RADIUS,
                    y: hero.y + angle.sin() * ORBIT_RADIUS,
                }
            })
            .collect()
    }

    /// The player's own share of a tick: stones, coconuts, the wisp and the ring of a new upgrade.
    pub(super) fn step_blows(&mut self, hero: HeroAt) {
        self.step_sling(hero);
        self.step_orbit(hero);
        self.step_wisp(hero);
        if std::mem::take(&mut self.nova) {
            self.events.push(CombatEvent::Nova {
                radius: NOVA_RADIUS,
            });
            let damage = NOVA_DAMAGE * self.hero.might();
            for index in self.nearest(hero.at, NOVA_RADIUS, usize::MAX) {
                self.strike(index, damage, hero.at, (NOVA_PUSH, Blow::Nova));
            }
        }
    }

    /// Hits the raider at `index` for `damage` from `from`, shoving it `push` columns.
    fn strike(&mut self, index: usize, damage: f64, from: GridPoint, (push, by): (f64, Blow)) {
        let raider = &mut self.raiders[index];
        if !raider.stands() {
            return;
        }
        let push = if raider.kind == RaiderKind::King {
            push * 0.2
        } else {
            push
        };
        if !raider.hit(damage, from, push) {
            self.events.push(CombatEvent::Hurt {
                kind: raider.kind,
                at: raider.at,
                level: raider.level,
                by,
            });
        }
    }

    /// The `count` raiders nearest to `at` within `range` columns, the nearest first.
    fn nearest(&self, at: GridPoint, range: f64, count: usize) -> Vec<usize> {
        let mut near: Vec<(f64, usize)> = self
            .raiders
            .iter()
            .enumerate()
            .filter(|(_, raider)| raider.stands())
            .map(|(index, raider)| (distance(raider.at, at), index))
            .filter(|(far, _)| *far <= range)
            .collect();
        near.sort_by(|a, b| a.0.total_cmp(&b.0));
        near.into_iter().take(count).map(|(_, at)| at).collect()
    }

    /// Like `nearest`, without the raiders that what is in the air already beats.
    fn unspoken(&self, at: GridPoint, range: f64, count: usize) -> Vec<usize> {
        self.nearest(at, range, usize::MAX)
            .into_iter()
            .filter(|index| {
                let raider = &self.raiders[*index];
                let due: f64 = self
                    .shots
                    .iter()
                    .filter(|shot| shot.target() == raider.id)
                    .map(|shot| shot.damage)
                    .sum();
                due < raider.health
            })
            .take(count)
            .collect()
    }

    /// Sends a shot after the raider at `target`.
    fn launch(&mut self, launch: Launch, target: usize) {
        let raider = &self.raiders[target];
        self.events.push(CombatEvent::Threw {
            kind: launch.kind,
            at: launch.from,
            height: launch.height,
            to: raider.at,
        });
        self.shots.push(Shot::at_raider(launch, raider));
    }

    /// The stones, at the nearest raiders; full hands throw none and the arm winds back once they are free.
    fn step_sling(&mut self, hero: HeroAt) {
        self.sling -= 1.0;
        if hero.busy {
            self.sling = self.sling.max(WIND_TICKS + 1.0);
            return;
        }
        let rank = self.hero.rank(Upgrade::Sling);
        if self.sling > 0.0 || rank == 0 {
            return;
        }
        let stones = 1 + usize::from(rank >= 3) + usize::from(rank >= 5);
        let targets = self.unspoken(hero.at, SLING_RANGE * self.hero.reach(), stones);
        if targets.is_empty() {
            return;
        }
        self.sling = SLING_TICKS * self.hero.haste();
        let launch = Launch {
            kind: ShotKind::Stone,
            from: hero.at,
            height: hero.level + HERO_HAND,
            damage: SLING_DAMAGE * (1.0 + 0.25 * f64::from(rank - 1)) * self.hero.might(),
            splash: 0.0,
        };
        for index in targets {
            self.launch(launch, index);
        }
    }

    /// Where the next stone of a player at `hero` goes, once its arm winds back for it.
    pub fn winds_up(&self, hero: GridPoint) -> Option<GridPoint> {
        if self.sling <= 0.0 || self.sling > WIND_TICKS {
            return None;
        }
        let near = self.unspoken(hero, SLING_RANGE * self.hero.reach(), 1);
        near.first().map(|index| self.raiders[*index].at)
    }

    /// The coconuts turn and hit whoever they meet.
    fn step_orbit(&mut self, hero: HeroAt) {
        self.spin = (self.spin.1, self.spin.1 + ORBIT_TURN);
        if self.spin.0 > std::f64::consts::TAU {
            let turn = std::f64::consts::TAU;
            self.spin = (self.spin.0 - turn, self.spin.1 - turn);
        }
        let rank = f64::from(self.hero.rank(Upgrade::Orbit));
        let damage = (3.0 + 1.5 * rank) * self.hero.might();
        for coconut in self.orbit(hero.at, 1.0) {
            for index in 0..self.raiders.len() {
                let raider = &self.raiders[index];
                if raider.spun == 0
                    && raider.stands()
                    && (raider.level - hero.level).abs() <= LEVEL_REACH
                    && distance(raider.at, coconut) <= ORBIT_HIT
                {
                    self.raiders[index].spun = ORBIT_AGAIN;
                    self.strike(index, damage, hero.at, (0.3, Blow::Coconut));
                }
            }
        }
    }

    /// The wisp leaps at a raider, sets it on fire and comes back.
    fn step_wisp(&mut self, hero: HeroAt) {
        let rank = self.hero.rank(Upgrade::Flame);
        let (more, might) = (f64::from(rank), self.hero.might());
        let skill = WispSkill {
            range: (WISP_RANGE.0 + WISP_RANGE.1 * more) * self.hero.reach(),
            hops: 1 + usize::from(rank.div_ceil(2)),
            rest: (WISP_REST.0 - WISP_REST.1 * more) * self.hero.haste(),
        };
        let cue = self.wisp.step((hero.at, hero.level), &self.raiders, skill);
        let index = match cue {
            WispCue::Nothing => return,
            WispCue::Leapt => {
                let near = self.nearest(hero.at, skill.range * 2.0, 1);
                let to = near.first().map_or(hero.at, |one| self.raiders[*one].at);
                self.events.push(CombatEvent::WispLeapt { at: hero.at, to });
                return;
            }
            WispCue::Struck(index) => index,
        };
        let radius = if rank >= WISP_SPREAD.0 {
            WISP_SPREAD.1 + WISP_SPREAD.2 * more
        } else {
            0.0
        };
        let (at, level) = (self.raiders[index].at, self.raiders[index].level);
        self.events
            .push(CombatEvent::WispStruck { at, level, radius });
        let damage = (WISP_DAMAGE.0 + WISP_DAMAGE.1 * more) * might;
        let burn = (WISP_BURN.0 + WISP_BURN.1 * more) * might;
        for near in self.nearest(at, radius, usize::MAX) {
            if near != index {
                self.strike(near, damage * 0.5, at, (0.2, Blow::Wisp));
                self.raiders[near].ignite(burn, WISP_BURN.2);
            }
        }
        self.strike(index, damage, self.wisp.was, (0.3, Blow::Wisp));
        self.raiders[index].ignite(burn, WISP_BURN.2);
    }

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
                StructureKind::Beacon => {
                    if distance(one.at(), hero.at) <= stats.range {
                        self.hero.mend(BEACON_MEND);
                    }
                }
                StructureKind::ResinTotem => self.pulse(index, &one, stats),
                StructureKind::DartTower => self.shoot(index, &one, stats, ShotKind::Dart),
                StructureKind::BoulderTower => self.shoot(index, &one, stats, ShotKind::Boulder),
            }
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

    /// A tower's turn: it looks at the raider it will shoot and, once it is loaded, shoots it.
    fn shoot(&mut self, index: usize, one: &Structure, stats: &StructureLevel, kind: ShotKind) {
        let Some(&target) = self.unspoken(one.at(), stats.range + LOOKOUT, 1).first() else {
            return;
        };
        let to = self.raiders[target].at;
        self.structures[index].face(to);
        if one.cooldown > 0 || distance(one.at(), to) > stats.range {
            return;
        }
        let launch = Launch {
            kind,
            from: one.at(),
            height: f64::from(one.ground) + TOWER_TOP,
            damage: stats.damage * self.hero.masonry(one.kind),
            splash: stats.splash,
        };
        self.launch(launch, target);
        self.structures[index].cooldown = stats.cooldown;
        self.structures[index].kick(to);
    }

    /// Everything in the air flies a tick, and what arrives hits.
    pub(super) fn step_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|shot| {
            if !shot.fly(&self.raiders) {
                return true;
            }
            for index in shot.struck(&self.raiders) {
                let push = (shot.kind.push(), shot.kind.blow());
                self.strike(index, shot.damage, shot.was, push);
            }
            if shot.splash > 0.0 {
                self.events.push(CombatEvent::Burst {
                    at: shot.at,
                    level: shot.height,
                    radius: shot.splash,
                });
            }
            false
        });
        self.shots = shots;
    }
}

#[cfg(test)]
#[path = "blows.test.rs"]
mod tests;
