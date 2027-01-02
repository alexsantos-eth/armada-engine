use super::ailments::Ailment;
use super::boons::{Boon, BoonKind};
use super::catalog::{CombatCatalog, RaiderKind, StructureKind};
use super::field::{ArenaGround, ArenaMap, FlowField};
use super::helpers::Helper;
use super::hero::{Hero, Upgrade};
use super::powers::Ember;
use super::raider::{
    FALL_TICKS, RISE_TICKS, Raider, RaiderAct, STRIKE_LANDS, STRIKE_REST, STRIKE_TICKS, column_of,
    distance,
};
use super::shots::{Shot, ShotKind};
use super::sparks::Sparks;
use super::structures::Structure;
use super::waves::{Muster, RaidCue, RaidPhase, Raids, fury_of, muster_lineup};
use super::wisp::WispFighter;
use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use crate::random::RandomStream;
use crate::terrain::derive_seed;
use crate::time::Sky;

/// Columns around the player the raid is played on.
pub const ARENA_RADIUS: i32 = 17;
/// Columns from the player a raider rises at, the nearest and the furthest.
pub const RISE_RING: (f64, f64) = (7.0, 10.0);
/// Columns from the player past which a raider has lost the trail.
pub const TRAIL_LOST: f64 = 16.0;
/// Ticks between two readings of the ground and of the way to the prey.
const MAP_EVERY: u32 = 40;
const FIELD_EVERY: u32 = 6;
/// The head start of each prey in the flood, in columns: the beacon tempts most, then a barricade.
const HERO_LURE: f64 = 0.0;
const BEACON_LURE: f64 = -2.0;
const TOWER_LURE: f64 = 2.5;
const BARRICADE_LURE: f64 = -1.0;
/// The columns raiders walk around a fence, a wall or a gate before breaking through.
const BAR_LURE: f64 = 9.0;
/// Columns from which a raider of the player's size reaches the player and a structure.
const HERO_REACH: f64 = 0.62;
const STRUCTURE_REACH: f64 = 1.05;
/// Columns more its blow still reaches once the swing began.
const BLOW_SLACK: f64 = 0.35;
/// Levels between a raider and the player past which neither reaches the other.
pub(super) const LEVEL_REACH: f64 = 1.3;
/// Columns two raiders of the player's size keep between them.
const ELBOW: f64 = 0.5;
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
    /// Where the clock stands among the phases of the day.
    pub sky: Sky,
    /// Whether its hands are full gathering: it throws nothing meanwhile.
    pub busy: bool,
    /// Whether it is in water, which puts out a burn.
    pub wet: bool,
}

/// What a raider was hit by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Blow {
    Stone,
    Dart,
    Boulder,
    Fireball,
    Wisp,
    Resin,
    /// The fire the wisp left on it.
    Fire,
    /// The ring a new level lets out.
    Nova,
    /// The breath of a flame tower.
    Flame,
    /// A bolt of a spire or of the storm.
    Bolt,
    /// What stings back whoever strikes.
    Thorns,
    /// The bomb a raider left.
    Bomb,
    /// A mine under its feet.
    Blast,
}

impl Blow {
    /// Whether the player deals it, and so its eye counts.
    pub const fn is_the_players(self) -> bool {
        matches!(
            self,
            Self::Stone | Self::Fireball | Self::Wisp | Self::Nova | Self::Bolt | Self::Thorns
        )
    }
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
    /// Something left `at`, that many levels up, towards `to`.
    Threw {
        kind: ShotKind,
        at: GridPoint,
        height: f64,
        to: GridPoint,
    },
    Hurt {
        kind: RaiderKind,
        at: GridPoint,
        level: f64,
        by: Blow,
    },
    Fell {
        kind: RaiderKind,
        at: GridPoint,
        level: f64,
        coins: u32,
    },
    /// The clay of a beaten raider burst and is gone.
    Gone {
        kind: RaiderKind,
        at: GridPoint,
        level: f64,
    },
    /// A boulder burst here, this many columns wide.
    Burst {
        at: GridPoint,
        level: f64,
        radius: f64,
    },
    /// The wisp left the player's side for a raider at `to`.
    WispLeapt {
        at: GridPoint,
        to: GridPoint,
    },
    /// The wisp went through a raider; `radius` is how far its fire jumped, `0` when it did not.
    WispStruck {
        at: GridPoint,
        level: f64,
        radius: f64,
    },
    /// The ring of a new upgrade went out from the player.
    Nova {
        radius: f64,
    },
    /// A totem stung everything within `radius` columns.
    Pulsed {
        cell: WorldCoord,
        radius: f64,
    },
    /// A blow landed far harder than the rest.
    LandedHard {
        at: GridPoint,
        level: f64,
    },
    /// Lightning fell here.
    Lightning {
        at: GridPoint,
        level: f64,
    },
    /// A flame tower breathed fire `reach` columns along `way`.
    Breathed {
        cell: WorldCoord,
        way: GridPoint,
        reach: f64,
    },
    /// A spire's bolt went through these points, the crystal first, each with its height.
    Discharged {
        path: Vec<(GridPoint, f64)>,
    },
    /// A fallen raider left an item.
    Loot {
        item: String,
        amount: u32,
        at: GridPoint,
        level: f64,
    },
    /// The player touched a boon.
    BoonTaken {
        kind: BoonKind,
    },
    /// A mine blew up, this many columns wide.
    Blasted {
        cell: WorldCoord,
        radius: f64,
    },
    /// A helper came out of its camp, left it or caught up with the player here.
    HelperMoved {
        at: GridPoint,
        level: f64,
    },
    /// The healer at `from` cured the player at `to`.
    Cured {
        from: GridPoint,
        to: GridPoint,
    },
    /// The mason closed some of the cracks of the structure on `cell`.
    Mended {
        cell: WorldCoord,
    },
    /// A structure finished putting itself together.
    Built {
        cell: WorldCoord,
    },
    HeroHurt {
        damage: f64,
    },
    /// A blow left `ailment` on the player.
    HeroAiled {
        ailment: Ailment,
    },
    /// Something left `ailment` on a raider that did not carry it.
    Ailed {
        ailment: Ailment,
        at: GridPoint,
        level: f64,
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
        level: u8,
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
    pub(super) raiders: Vec<Raider>,
    pub(super) shots: Vec<Shot>,
    pub(super) sparks: Sparks,
    pub(super) structures: Vec<Structure>,
    /// Those who live in the camps and go with the player.
    pub(super) helpers: Vec<Helper>,
    map: Option<(ArenaMap, WorldCoord)>,
    field: Option<FlowField>,
    map_age: u32,
    field_age: u32,
    pub(super) next_id: u64,
    pub(super) random: RandomStream,
    /// Ticks until the next stone.
    pub(super) sling: f64,
    /// The player's flame, out hunting or beside it.
    pub(super) wisp: WispFighter,
    /// Whether an upgrade was just picked and its ring is due.
    pub(super) nova: bool,
    /// Ticks until the next bolt of the storm.
    pub(super) storm: f64,
    /// The embers of the player's trail and where the last one fell.
    pub(super) embers: Vec<Ember>,
    pub(super) last_ember: Option<GridPoint>,
    /// What the raiders left that works when touched.
    pub(super) boons: Vec<Boon>,
    /// The turn of the balls of fire, in radians, now and the tick before.
    pub(super) spin: (f64, f64),
    pub(super) events: Vec<CombatEvent>,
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
            helpers: Vec::new(),
            map: None,
            field: None,
            map_age: 0,
            field_age: 0,
            next_id: 1,
            random: RandomStream::new(seed),
            sling: 0.0,
            wisp: WispFighter::default(),
            nova: false,
            storm: 0.0,
            embers: Vec::new(),
            last_ember: None,
            boons: Vec::new(),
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

    /// Starts the raid `muster` describes now, with nobody left from before.
    pub fn call_raid(&mut self, catalog: &CombatCatalog, muster: &Muster, night: bool) {
        self.raiders.clear();
        self.shots.clear();
        let lineup = muster_lineup(catalog, muster, night, self.seed);
        let king = lineup.contains(&RaiderKind::King);
        self.raids.call(muster.wave, lineup);
        self.read_again();
        self.events.push(CombatEvent::RaidStarts {
            wave: muster.wave,
            king,
        });
    }

    /// Calls the raid off and sends every raider away.
    pub fn stand_down(&mut self) {
        self.raiders.clear();
        self.shots.clear();
        self.raids.dismiss();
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

    /// The player's flame.
    pub const fn wisp(&self) -> &WispFighter {
        &self.wisp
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
        let picked = self.hero.pick(upgrade);
        self.nova |= picked;
        picked.then_some(upgrade)
    }

    /// The structure standing on `cell`, if one does.
    pub fn structure_at(&self, cell: WorldCoord) -> Option<&Structure> {
        self.structures.iter().find(|one| one.cell == cell)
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
        if hero.wet {
            self.hero.ails.cure(Ailment::Burn);
        }
        self.hero.age();
        for raider in &mut self.raiders {
            raider.age(&map);
            raider.suffer();
        }
        self.step_raids(catalog, &map, hero);
        self.step_raiders(catalog, &map, hero);
        self.step_blows(hero);
        self.step_structures(catalog, hero);
        self.step_helpers(catalog, (&map, ground), hero);
        self.step_shots();
        self.settle_fallen(catalog);
        self.step_boons(hero);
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
        let unread = idle && self.helpers.is_empty();
        if self.map.is_none() || !unread && (far || self.map_age >= MAP_EVERY) {
            let mut map = ArenaMap::read(ground, centre, ARENA_RADIUS);
            for one in self.structures.iter().filter(|one| one.kind.bars()) {
                map.close(one.cell);
            }
            self.map = Some((map, centre));
            self.map_age = 0;
            self.field_age = FIELD_EVERY;
        }
        if idle || self.field_age < FIELD_EVERY {
            return;
        }
        self.field_age = 0;
        let mut prey = vec![(centre, HERO_LURE)];
        let tempting = self.structures.iter().filter(|one| one.kind.tempts());
        prey.extend(tempting.flat_map(|one| {
            let lure = match one.kind {
                kind if kind.shelters() => BEACON_LURE,
                StructureKind::Barricade => BARRICADE_LURE,
                kind if kind.bars() => BAR_LURE,
                _ => TOWER_LURE,
            };
            one.cells().map(move |cell| (cell, lure))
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
            .step(catalog, self.standing(), hero.night, self.seed, hero.sky)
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
                if self.structures.iter().any(|one| {
                    one.kind.shelters() && distance(one.at(), hero.at) <= f64::from(ARENA_RADIUS)
                }) {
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
        map: &ArenaMap,
        raider: &Raider,
        (size, slack): (f64, f64),
        hero: HeroAt,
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
            .filter(|(_, one)| one.kind.tempts())
            .filter(|(_, one)| distance(raider.at, one.near(raider.at)) <= STRUCTURE_REACH + wide)
            .filter(|(_, one)| !one.kind.bars() || self.breaks_through(map, raider, one.cell))
            .min_by(|(_, a), (_, b)| {
                distance(raider.at, a.at()).total_cmp(&distance(raider.at, b.at()))
            })
            .map(|(index, _)| Some(index))
    }

    /// Whether the way of `raider` to its prey goes through what bars it on `cell`.
    fn breaks_through(&self, map: &ArenaMap, raider: &Raider, cell: WorldCoord) -> bool {
        let field = self.field.as_ref();
        field.is_none_or(|field| field.toward(map, column_of(raider.at)) == Some(cell))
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
                        && let Some(prey) = self.prey_of(map, &raider, (def.size, BLOW_SLACK), hero)
                    {
                        self.raiders[index] = raider;
                        self.land_blow(prey, def.damage * fury, (index, hero, catalog));
                        raider = self.raiders[index].clone();
                    }
                }
                RaiderAct::Chasing => {
                    if distance(raider.at, hero.at) > TRAIL_LOST {
                        lost.push(raider.id);
                    }
                    if let Some(prey) = self.prey_of(map, &raider, (def.size, 0.0), hero) {
                        let at = prey.map_or(hero.at, |one| self.structures[one].at());
                        if let Some(way) = super::raider::direction(raider.at, at) {
                            raider.heading = way;
                        }
                        if raider.rest == 0 && !raider.reels() {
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
    fn land_blow(
        &mut self,
        prey: Option<usize>,
        damage: f64,
        (raider, hero, catalog): (usize, HeroAt, &CombatCatalog),
    ) {
        let Some(index) = prey else {
            if let Some(damage) = self.hero.wound(damage) {
                self.events.push(CombatEvent::HeroHurt { damage });
                self.sicken(raider, catalog);
                self.sting(raider, self.hero.thorns(), hero.at);
            }
            return;
        };
        let (cell, at) = (self.structures[index].cell, self.structures[index].at());
        let thorns = self.structures[index].stats(catalog).thorns;
        self.sting(raider, thorns, at);
        if self.structures[index].hit(damage) {
            let gone = self.structures.remove(index);
            self.read_again();
            self.events.push(CombatEvent::StructureFell {
                cell,
                kind: gone.kind,
                level: gone.level,
            });
        } else {
            self.events.push(CombatEvent::StructureHurt { cell });
        }
    }

    /// Whoever just hit the player may leave its ailment on it.
    fn sicken(&mut self, raider: usize, catalog: &CombatCatalog) {
        let Some(ail) = catalog.raider(self.raiders[raider].kind).ail else {
            return;
        };
        if self.random.roll() >= ail.chance {
            return;
        }
        if self.hero.ails.catch(ail.kind, ail.bite, ail.ticks) {
            self.events
                .push(CombatEvent::HeroAiled { ailment: ail.kind });
        }
    }

    /// Leaves `ailment` on the raider at `index`, `bite` health a bite for `ticks`.
    pub fn afflict(&mut self, index: usize, ailment: Ailment, bite: f64, ticks: u32) {
        let raider = &mut self.raiders[index];
        if raider.afflict(ailment, bite, ticks) {
            self.events.push(CombatEvent::Ailed {
                ailment,
                at: raider.at,
                level: raider.level,
            });
        }
    }

    /// The raiders just beaten leave their spark and coins; the ones long down are gone.
    fn settle_fallen(&mut self, catalog: &CombatCatalog) {
        let mut boons = Vec::new();
        for raider in &self.raiders {
            if raider.act != RaiderAct::Falling(0) || raider.health > 0.0 {
                continue;
            }
            let def = catalog.raider(raider.kind);
            self.sparks.scatter(raider.at, raider.level, def.xp);
            self.events.push(CombatEvent::Fell {
                kind: raider.kind,
                at: raider.at,
                level: raider.level,
                coins: def.coins,
            });
            for loot in &def.loot {
                if self.random.roll() < loot.chance {
                    self.events.push(CombatEvent::Loot {
                        item: loot.item.clone(),
                        amount: loot.amount,
                        at: raider.at,
                        level: raider.level,
                    });
                }
            }
            if def.boon > 0.0 && self.random.roll() < def.boon {
                boons.push((raider.at, raider.level, self.random.roll()));
            }
        }
        for (at, level, roll) in boons {
            self.leave_boon(BoonKind::rolled(roll), at, level);
        }
        let events = &mut self.events;
        self.raiders.retain(|raider| {
            let gone = matches!(raider.act, RaiderAct::Falling(ticks) if ticks >= FALL_TICKS);
            if gone {
                events.push(CombatEvent::Gone {
                    kind: raider.kind,
                    at: raider.at,
                    level: raider.level,
                });
            }
            !gone
        });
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
        self.wisp.recall();
        self.sparks.clear();
        self.boons.clear();
        self.embers.clear();
        self.raids.phase = RaidPhase::Calm(FALLEN_CALM);
        self.hero.health = self.hero.full_health();
        self.hero.ails.clear();
        let wake = self
            .structures
            .iter()
            .filter(|one| one.kind.shelters())
            .min_by(|a, b| distance(a.at(), hero.at).total_cmp(&distance(b.at(), hero.at)))
            .map(|one| one.cell);
        self.events.push(CombatEvent::HeroFell { wake });
    }
}

#[cfg(test)]
#[path = "arena.test.rs"]
pub(crate) mod tests;
