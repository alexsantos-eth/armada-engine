use super::catalog::{CombatCatalog, RaiderKind, StructureKind};
use super::field::{ArenaGround, ArenaMap, FlowField};
use super::hero::{Hero, Upgrade};
use super::raider::{
    FALL_TICKS, RISE_TICKS, Raider, RaiderAct, STRIKE_LANDS, STRIKE_REST, STRIKE_TICKS, column_of,
    distance,
};
use super::shots::{Launch, Shot, ShotKind};
use super::sparks::Sparks;
use super::structures::Structure;
use super::waves::{RaidCue, RaidPhase, Raids, fury_of};
use crate::grid::WorldCoord;
use crate::player::DustRandom;
use crate::projection::GridPoint;
use crate::terrain::derive_seed;

/// Columns around the player the raid is played on.
pub const ARENA_RADIUS: i32 = 17;
/// Columns from the player a raider rises at, the nearest and the furthest.
pub const RISE_RING: (f64, f64) = (7.0, 10.0);
/// Columns from the player past which a raider has lost the trail.
pub const TRAIL_LOST: f64 = 16.0;
/// Ticks between two readings of the ground and of the way to the prey.
const MAP_EVERY: u32 = 40;
const FIELD_EVERY: u32 = 6;
/// The head start of each prey in the flood, in columns: the beacon tempts most, a tower least.
const HERO_LURE: f64 = 0.0;
const BEACON_LURE: f64 = -2.0;
const TOWER_LURE: f64 = 2.5;
/// Columns from which a raider of the player's size reaches the player and a structure.
const HERO_REACH: f64 = 0.62;
const STRUCTURE_REACH: f64 = 1.05;
/// Columns more its blow still reaches once the swing began.
const BLOW_SLACK: f64 = 0.35;
/// Levels between a raider and the player past which neither reaches the other.
const LEVEL_REACH: f64 = 1.3;
/// Columns two raiders of the player's size keep between them.
const ELBOW: f64 = 0.5;
/// Height the player's stones leave from, over the feet.
const HERO_HAND: f64 = 0.45;
/// Height a tower shoots from, over the ground.
const TOWER_TOP: f64 = 1.25;

/// The player's stones: reach, damage, ticks between two throws.
const SLING_RANGE: f64 = 5.0;
const SLING_DAMAGE: f64 = 5.0;
const SLING_TICKS: f64 = 17.0;
/// The coconuts: how far they circle, how much they turn a tick and how far they hit.
pub const ORBIT_RADIUS: f64 = 1.35;
const ORBIT_TURN: f64 = 0.17;
const ORBIT_HIT: f64 = 0.42;
const ORBIT_AGAIN: u32 = 9;
/// Ticks between two bursts of the wisp.
const FLAME_TICKS: f64 = 30.0;
/// Health the beacon gives back a tick to a player in its light.
const BEACON_MEND: f64 = 0.12;
/// Coins of a raid survived, and what each raid adds.
const SPOILS: (u32, u32) = (4, 2);
/// Ticks of quiet after the player falls.
const FALLEN_CALM: u32 = 20 * 40;

/// The player as a raid sees it, this tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeroAt {
    pub at: GridPoint,
    /// The level of the ground under it.
    pub level: f64,
    pub night: bool,
}

/// What happened in a tick, for the sounds, the clay that flies and the coins.
#[derive(Clone, Debug, PartialEq)]
pub enum CombatEvent {
    RaidNears {
        wave: u32,
    },
    RaidStarts {
        wave: u32,
        king: bool,
    },
    /// A raid survived and the coins it left.
    RaidCleared {
        wave: u32,
        coins: u32,
    },
    Rose {
        kind: RaiderKind,
        at: GridPoint,
        level: f64,
    },
    Threw {
        kind: ShotKind,
        at: GridPoint,
    },
    Hurt {
        kind: RaiderKind,
        at: GridPoint,
        level: f64,
    },
    Fell {
        kind: RaiderKind,
        at: GridPoint,
        level: f64,
        coins: u32,
    },
    /// A boulder burst here, this many columns wide.
    Burst {
        at: GridPoint,
        level: f64,
        radius: f64,
    },
    /// The wisp burst around the player.
    Flared {
        radius: f64,
    },
    HeroHurt {
        damage: f64,
    },
    /// The player fell; it wakes at the beacon if one stands.
    HeroFell {
        wake: Option<WorldCoord>,
    },
    StructureHurt {
        cell: WorldCoord,
    },
    /// A structure came down: its entity has to leave the world.
    StructureFell {
        cell: WorldCoord,
        kind: StructureKind,
    },
    Sparks {
        worth: u32,
    },
    LevelUp {
        level: u32,
    },
}

/// The fight: raiders, the player's blows, what flies, the sparks and what the player built.
#[derive(Clone, Debug)]
pub struct Combat {
    pub hero: Hero,
    pub raids: Raids,
    seed: u64,
    raiders: Vec<Raider>,
    shots: Vec<Shot>,
    sparks: Sparks,
    structures: Vec<Structure>,
    map: Option<(ArenaMap, WorldCoord)>,
    field: Option<FlowField>,
    map_age: u32,
    field_age: u32,
    next_id: u64,
    random: DustRandom,
    sling: f64,
    flame: f64,
    /// The turn of the coconuts, in radians, now and the tick before.
    spin: (f64, f64),
    events: Vec<CombatEvent>,
}

impl Combat {
    /// The fight of the world of `seed`, before its first raid.
    pub fn new(seed: u64) -> Self {
        let seed = derive_seed(seed, "combat");
        Self {
            hero: Hero::default(),
            raids: Raids::default(),
            seed,
            raiders: Vec::new(),
            shots: Vec::new(),
            sparks: Sparks::default(),
            structures: Vec::new(),
            map: None,
            field: None,
            map_age: 0,
            field_age: 0,
            next_id: 1,
            random: DustRandom::new(seed),
            sling: 0.0,
            flame: 0.0,
            spin: (0.0, 0.0),
            events: Vec::new(),
        }
    }

    /// The fight a save remembers: the player, the raid to come and what stands.
    pub fn restored(seed: u64, hero: Hero, wave: u32, structures: Vec<Structure>) -> Self {
        Self {
            hero,
            raids: Raids::before(wave),
            structures,
            ..Self::new(seed)
        }
    }

    /// Every raider, the falling ones too.
    pub fn raiders(&self) -> &[Raider] {
        &self.raiders
    }

    /// Everything in the air.
    pub fn shots(&self) -> &[Shot] {
        &self.shots
    }

    /// The sparks on the ground.
    pub fn sparks(&self) -> &Sparks {
        &self.sparks
    }

    /// What the player built.
    pub fn structures(&self) -> &[Structure] {
        &self.structures
    }

    /// Raiders on their feet.
    pub fn standing(&self) -> usize {
        self.raiders.iter().filter(|raider| raider.stands()).count()
    }

    /// The upgrades the player has to choose from; empty when no level waits.
    pub fn offer(&self) -> Vec<Upgrade> {
        self.hero.offer(self.seed)
    }

    /// Spends the waiting level on the upgrade at `index` of the offer.
    pub fn choose(&mut self, index: usize) -> Option<Upgrade> {
        let upgrade = *self.offer().get(index)?;
        self.hero.pick(upgrade).then_some(upgrade)
    }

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

    /// The structure standing on `cell`, if one does.
    pub fn structure_at(&self, cell: WorldCoord) -> Option<&Structure> {
        self.structures.iter().find(|one| one.cell == cell)
    }

    /// The structure of `kind` nearest to `at` within `reach` columns.
    pub fn nearest_of(&self, kind: StructureKind, at: GridPoint, reach: f64) -> Option<&Structure> {
        self.structures
            .iter()
            .filter(|one| one.kind == kind && distance(one.at(), at) <= reach)
            .min_by(|a, b| distance(a.at(), at).total_cmp(&distance(b.at(), at)))
    }

    /// Puts a new structure of `kind` on `cell`; tells whether the cell was free.
    pub fn build(
        &mut self,
        catalog: &CombatCatalog,
        kind: StructureKind,
        cell: WorldCoord,
        ground: i32,
    ) -> bool {
        if self.structure_at(cell).is_some() {
            return false;
        }
        self.structures
            .push(Structure::built(catalog, kind, cell, ground));
        self.read_again();
        true
    }

    /// Raises the structure on `cell` a level; tells whether it had one more.
    pub fn raise(&mut self, catalog: &CombatCatalog, cell: WorldCoord) -> bool {
        self.structures
            .iter_mut()
            .find(|one| one.cell == cell)
            .is_some_and(|one| one.raise(catalog))
    }

    /// Forgets the structures `keep` turns down: whose entity is no longer in the world.
    pub fn retain_structures(&mut self, keep: impl FnMut(&Structure) -> bool) {
        let before = self.structures.len();
        self.structures.retain(keep);
        if self.structures.len() != before {
            self.read_again();
        }
    }

    /// Has the ground and the way to the prey read again on the next tick.
    pub fn read_again(&mut self) {
        self.map_age = MAP_EVERY;
        self.field_age = FIELD_EVERY;
    }

    /// What happened since the last call.
    pub fn take_events(&mut self) -> Vec<CombatEvent> {
        std::mem::take(&mut self.events)
    }

    /// One tick of the fight around `hero`.
    pub fn step<G: ArenaGround + ?Sized>(
        &mut self,
        catalog: &CombatCatalog,
        ground: &G,
        hero: HeroAt,
    ) {
        self.read_ground(ground, hero);
        let Some((map, _)) = self.map.take() else {
            return;
        };
        let centre = column_of(hero.at);
        self.hero.age();
        for raider in &mut self.raiders {
            raider.age(&map);
        }
        self.step_raids(catalog, &map, hero);
        self.step_raiders(catalog, &map, hero);
        self.step_blows(hero);
        self.step_structures(catalog, hero);
        self.step_shots();
        self.settle_fallen(catalog);
        let taken = self.sparks.step(hero.at, hero.level, self.hero.magnet());
        if taken > 0 {
            self.events.push(CombatEvent::Sparks { worth: taken });
            if self.hero.learn(taken) > 0 {
                if self.offer().is_empty() {
                    self.hero.forget_pending();
                }
                self.events.push(CombatEvent::LevelUp {
                    level: self.hero.level,
                });
            }
        }
        self.map = Some((map, centre));
        if self.hero.health <= 0.0 {
            self.fall(hero);
        }
    }

    /// Reads the ground and floods it again when they are due or the player went far.
    fn read_ground<G: ArenaGround + ?Sized>(&mut self, ground: &G, hero: HeroAt) {
        let centre = column_of(hero.at);
        self.map_age += 1;
        self.field_age += 1;
        let far = self
            .map
            .as_ref()
            .is_none_or(|(_, read)| (read.x - centre.x).abs().max((read.y - centre.y).abs()) > 2);
        let idle = !self.raids.raging() && self.raiders.is_empty();
        if self.map.is_none() || !idle && (far || self.map_age >= MAP_EVERY) {
            self.map = Some((ArenaMap::read(ground, centre, ARENA_RADIUS), centre));
            self.map_age = 0;
            self.field_age = FIELD_EVERY;
        }
        if idle || self.field_age < FIELD_EVERY {
            return;
        }
        self.field_age = 0;
        let mut prey = vec![(centre, HERO_LURE)];
        prey.extend(self.structures.iter().map(|one| {
            let lure = if one.kind == StructureKind::Beacon {
                BEACON_LURE
            } else {
                TOWER_LURE
            };
            (one.cell, lure)
        }));
        self.field = self
            .map
            .as_ref()
            .map(|(map, _)| FlowField::flood(map, &prey));
    }

    /// The raids' share of a tick: warnings, who rises and what a raid survived gives.
    fn step_raids(&mut self, catalog: &CombatCatalog, map: &ArenaMap, hero: HeroAt) {
        let wave = self.raids.wave;
        match self
            .raids
            .step(catalog, self.standing(), hero.night, self.seed)
        {
            RaidCue::Nothing => {}
            RaidCue::Warned => self.events.push(CombatEvent::RaidNears { wave }),
            RaidCue::Started { king } => {
                self.read_again();
                self.events.push(CombatEvent::RaidStarts { wave, king });
            }
            RaidCue::Rise(kind) => {
                if !self.rise(catalog, map, kind, hero) {
                    self.raids.requeue(kind);
                }
            }
            RaidCue::Cleared => {
                for raider in &mut self.raiders {
                    if raider.stands() {
                        raider.act = RaiderAct::Falling(0);
                    }
                }
                self.sparks.call_all();
                let mut coins = SPOILS.0 + SPOILS.1 * wave;
                if self
                    .nearest_of(StructureKind::Beacon, hero.at, f64::from(ARENA_RADIUS))
                    .is_some()
                {
                    coins *= 2;
                }
                self.events.push(CombatEvent::RaidCleared { wave, coins });
            }
        }
    }

    /// Has a raider of `kind` rise around the player, where it has a way to its prey.
    fn rise(
        &mut self,
        catalog: &CombatCatalog,
        map: &ArenaMap,
        kind: RaiderKind,
        hero: HeroAt,
    ) -> bool {
        let Some(field) = self.field.as_ref() else {
            return false;
        };
        for _ in 0..12 {
            let angle = self.random.roll() * std::f64::consts::TAU;
            let far = RISE_RING.0 + self.random.roll() * (RISE_RING.1 - RISE_RING.0);
            let cell = column_of(GridPoint {
                x: hero.at.x + angle.cos() * far,
                y: hero.at.y + angle.sin() * far,
            });
            let Some(level) = map.level(cell) else {
                continue;
            };
            if !field.cost(map, cell).is_finite() {
                continue;
            }
            let raider = Raider::risen(
                self.next_id,
                catalog.raider(kind),
                cell,
                level,
                self.raids.wave,
            );
            self.next_id += 1;
            self.events.push(CombatEvent::Rose {
                kind,
                at: raider.at,
                level: raider.level,
            });
            self.raiders.push(raider);
            return true;
        }
        false
    }

    /// The nearest prey `raider` reaches from where it is: the player, or the cell of a structure.
    fn prey_of(
        &self,
        raider: &Raider,
        size: f64,
        hero: HeroAt,
        slack: f64,
    ) -> Option<Option<usize>> {
        let wide = (size - 1.0) * 0.35 + slack;
        if distance(raider.at, hero.at) <= HERO_REACH + wide
            && (raider.level - hero.level).abs() <= LEVEL_REACH
        {
            return Some(None);
        }
        self.structures
            .iter()
            .enumerate()
            .filter(|(_, one)| distance(raider.at, one.at()) <= STRUCTURE_REACH + wide)
            .min_by(|(_, a), (_, b)| {
                distance(raider.at, a.at()).total_cmp(&distance(raider.at, b.at()))
            })
            .map(|(index, _)| Some(index))
    }

    /// The raiders' share of a tick: rising, chasing, striking and keeping apart.
    fn step_raiders(&mut self, catalog: &CombatCatalog, map: &ArenaMap, hero: HeroAt) {
        let fury = fury_of(self.raids.wave);
        let mut lost = Vec::new();
        for index in 0..self.raiders.len() {
            let mut raider = self.raiders[index].clone();
            let def = catalog.raider(raider.kind);
            match raider.act {
                RaiderAct::Rising(ticks) if ticks >= RISE_TICKS => raider.act = RaiderAct::Chasing,
                RaiderAct::Rising(ticks) => raider.act = RaiderAct::Rising(ticks + 1),
                RaiderAct::Falling(ticks) => raider.act = RaiderAct::Falling(ticks + 1),
                RaiderAct::Striking(ticks) => {
                    raider.act = if ticks >= STRIKE_TICKS {
                        raider.rest = STRIKE_REST;
                        RaiderAct::Chasing
                    } else {
                        RaiderAct::Striking(ticks + 1)
                    };
                    if ticks == STRIKE_LANDS
                        && let Some(prey) = self.prey_of(&raider, def.size, hero, BLOW_SLACK)
                    {
                        self.land_blow(prey, def.damage * fury);
                    }
                }
                RaiderAct::Chasing => {
                    if distance(raider.at, hero.at) > TRAIL_LOST {
                        lost.push(raider.id);
                    }
                    if let Some(prey) = self.prey_of(&raider, def.size, hero, 0.0) {
                        let at = prey.map_or(hero.at, |one| self.structures[one].at());
                        if let Some(way) = super::raider::direction(raider.at, at) {
                            raider.heading = way;
                        }
                        if raider.rest == 0 {
                            raider.act = RaiderAct::Striking(0);
                        }
                    } else {
                        let goal = self.goal_of(map, &raider, hero);
                        raider.walk(map, def, goal);
                    }
                }
            }
            self.raiders[index] = raider;
        }
        self.keep_apart(catalog, map);
        for id in lost {
            if let Some(at) = self.raiders.iter().position(|raider| raider.id == id) {
                let gone = self.raiders.swap_remove(at);
                self.raids.requeue(gone.kind);
            }
        }
    }

    /// Where `raider` heads this tick: straight at a player close by, or along the way of the flood.
    fn goal_of(&self, map: &ArenaMap, raider: &Raider, hero: HeroAt) -> GridPoint {
        let here = column_of(raider.at);
        let next = self
            .field
            .as_ref()
            .and_then(|field| field.toward(map, here));
        let hero_cell = column_of(hero.at);
        match next {
            Some(cell) if cell != hero_cell => GridPoint {
                x: f64::from(cell.x),
                y: f64::from(cell.y),
            },
            _ => hero.at,
        }
    }

    /// Pushes apart the raiders that stand on each other.
    fn keep_apart(&mut self, catalog: &CombatCatalog, map: &ArenaMap) {
        for one in 0..self.raiders.len() {
            for other in one + 1..self.raiders.len() {
                let (a, b) = (&self.raiders[one], &self.raiders[other]);
                if !a.stands() || !b.stands() {
                    continue;
                }
                let sizes = catalog.raider(a.kind).size + catalog.raider(b.kind).size;
                let room = ELBOW * sizes / 2.0;
                let far = distance(a.at, b.at);
                if far >= room {
                    continue;
                }
                let way = super::raider::direction(a.at, b.at).unwrap_or_else(|| {
                    let angle = (a.id % 16) as f64;
                    GridPoint {
                        x: angle.cos(),
                        y: angle.sin(),
                    }
                });
                let push = (room - far) * 0.25;
                self.raiders[one].push_by(map, -way.x * push, -way.y * push);
                self.raiders[other].push_by(map, way.x * push, way.y * push);
            }
        }
    }

    /// A raider's blow on the player (`None`) or on the structure at that index.
    fn land_blow(&mut self, prey: Option<usize>, damage: f64) {
        let Some(index) = prey else {
            if let Some(damage) = self.hero.wound(damage) {
                self.events.push(CombatEvent::HeroHurt { damage });
            }
            return;
        };
        let cell = self.structures[index].cell;
        if self.structures[index].hit(damage) {
            let gone = self.structures.remove(index);
            self.read_again();
            self.events.push(CombatEvent::StructureFell {
                cell,
                kind: gone.kind,
            });
        } else {
            self.events.push(CombatEvent::StructureHurt { cell });
        }
    }

    /// Hits the raider at `index` for `damage` from `from`, shoving it `push` columns.
    fn strike(&mut self, index: usize, damage: f64, from: GridPoint, push: f64) {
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

    /// The player's own blows: stones, coconuts and the wisp's heat, each at its own pace.
    fn step_blows(&mut self, hero: HeroAt) {
        let (might, haste) = (self.hero.might(), self.hero.haste());
        self.sling -= 1.0;
        let rank = self.hero.rank(Upgrade::Sling);
        if self.sling <= 0.0 && rank > 0 {
            let stones = 1 + usize::from(rank >= 3) + usize::from(rank >= 5);
            let targets = self.nearest(hero.at, SLING_RANGE * self.hero.reach(), stones);
            if !targets.is_empty() {
                self.sling = SLING_TICKS * haste;
                self.events.push(CombatEvent::Threw {
                    kind: ShotKind::Stone,
                    at: hero.at,
                });
            }
            let launch = Launch {
                kind: ShotKind::Stone,
                from: hero.at,
                height: hero.level + HERO_HAND,
                damage: SLING_DAMAGE * (1.0 + 0.25 * f64::from(rank - 1)) * might,
                splash: 0.0,
            };
            for index in targets {
                self.shots
                    .push(Shot::at_raider(launch, &self.raiders[index]));
            }
        }
        self.spin = (self.spin.1, self.spin.1 + ORBIT_TURN);
        if self.spin.0 > std::f64::consts::TAU {
            let turn = std::f64::consts::TAU;
            self.spin = (self.spin.0 - turn, self.spin.1 - turn);
        }
        let damage = (3.0 + 1.5 * f64::from(self.hero.rank(Upgrade::Orbit))) * might;
        for coconut in self.orbit(hero.at, 1.0) {
            for index in 0..self.raiders.len() {
                let raider = &self.raiders[index];
                if raider.spun == 0
                    && raider.stands()
                    && (raider.level - hero.level).abs() <= LEVEL_REACH
                    && distance(raider.at, coconut) <= ORBIT_HIT
                {
                    self.raiders[index].spun = ORBIT_AGAIN;
                    self.strike(index, damage, hero.at, 0.3);
                }
            }
        }
        self.flame -= 1.0;
        let rank = f64::from(self.hero.rank(Upgrade::Flame));
        if rank > 0.0 && self.flame <= 0.0 {
            let radius = 1.4 + 0.22 * rank;
            let caught = self.nearest(hero.at, radius, usize::MAX);
            if !caught.is_empty() {
                self.flame = FLAME_TICKS * haste;
                self.events.push(CombatEvent::Flared { radius });
            }
            for index in caught {
                self.strike(index, (3.0 + 2.0 * rank) * might, hero.at, 0.12);
            }
        }
    }

    /// What stands in the arena takes its turn: towers shoot, totems slow and the beacon heals.
    fn step_structures(&mut self, catalog: &CombatCatalog, hero: HeroAt) {
        let calm = !self.raids.raging();
        for index in 0..self.structures.len() {
            self.structures[index].age(catalog, calm);
            let one = self.structures[index].clone();
            let at = one.at();
            let stats = one.stats(catalog);
            if one.kind == StructureKind::Beacon {
                if distance(at, hero.at) <= stats.range {
                    self.hero.mend(BEACON_MEND);
                }
                continue;
            }
            let masonry = self.hero.masonry(one.kind);
            if one.kind == StructureKind::ResinTotem {
                for near in self.nearest(at, stats.range, usize::MAX) {
                    self.raiders[near].slow_down(stats.slow, 4);
                    if one.cooldown == 0 {
                        self.strike(near, stats.damage * masonry, at, 0.0);
                        self.structures[index].cooldown = stats.cooldown;
                    }
                }
                continue;
            }
            if one.cooldown > 0 {
                continue;
            }
            let Some(&target) = self.nearest(at, stats.range, 1).first() else {
                continue;
            };
            let kind = if one.kind == StructureKind::BoulderTower {
                ShotKind::Boulder
            } else {
                ShotKind::Dart
            };
            let launch = Launch {
                kind,
                from: at,
                height: f64::from(one.ground) + TOWER_TOP,
                damage: stats.damage * masonry,
                splash: stats.splash,
            };
            self.shots
                .push(Shot::at_raider(launch, &self.raiders[target]));
            self.structures[index].cooldown = stats.cooldown;
            self.events.push(CombatEvent::Threw { kind, at });
        }
    }

    /// Everything in the air flies a tick, and what arrives hits.
    fn step_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|shot| {
            if !shot.fly(&self.raiders) {
                return true;
            }
            for index in shot.struck(&self.raiders) {
                self.strike(index, shot.damage, shot.was, shot.kind.push());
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

    /// The raiders just beaten leave their spark and coins; the ones long down are gone.
    fn settle_fallen(&mut self, catalog: &CombatCatalog) {
        for raider in &self.raiders {
            if raider.act != RaiderAct::Falling(0) || raider.health > 0.0 {
                continue;
            }
            let def = catalog.raider(raider.kind);
            self.sparks.drop(raider.at, raider.level, def.xp);
            self.events.push(CombatEvent::Fell {
                kind: raider.kind,
                at: raider.at,
                level: raider.level,
                coins: def.coins,
            });
        }
        self.raiders.retain(
            |raider| !matches!(raider.act, RaiderAct::Falling(ticks) if ticks >= FALL_TICKS),
        );
        for raider in &mut self.raiders {
            if raider.act == RaiderAct::Falling(0) {
                raider.act = RaiderAct::Falling(1);
            }
        }
    }

    /// The player is down: the raid breaks off, to be faced again, and it wakes whole.
    fn fall(&mut self, hero: HeroAt) {
        self.raiders.clear();
        self.shots.clear();
        self.sparks.clear();
        self.raids.phase = RaidPhase::Calm(FALLEN_CALM);
        self.hero.health = self.hero.full_health();
        let wake = self
            .structures
            .iter()
            .filter(|one| one.kind == StructureKind::Beacon)
            .min_by(|a, b| distance(a.at(), hero.at).total_cmp(&distance(b.at(), hero.at)))
            .map(|one| one.cell);
        self.events.push(CombatEvent::HeroFell { wake });
    }
}

#[cfg(test)]
#[path = "arena.test.rs"]
mod tests;
