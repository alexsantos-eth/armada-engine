use super::arena::{Combat, CombatEvent, HeroAt};
use super::blows::HERO_HAND;
use super::catalog::{CombatCatalog, HELPER_KINDS, HelperKind, StructureKind, StructureLevel};
use super::field::ArenaMap;
use super::raider::{column_of, direction, distance};
use super::shots::{Launch, ShotKind};
use crate::grid::WorldCoord;
use crate::projection::GridPoint;
use crate::time::TICKS_PER_SECOND;

/// The most helpers that follow the player, whatever the camps.
pub const HELPERS_MAX: usize = 6;
/// Ticks a helper takes to do its work once, and the one it is done on.
pub const WORK_TICKS: u32 = 15;
pub const WORK_LANDS: u32 = 6;
/// Columns a second a helper walks, and what that is multiplied by when it is left behind.
const WALK: f64 = 3.1;
const HURRY: f64 = 1.5;
/// Columns from its place at which it hurries, and at which it sets off and stops.
const BEHIND: f64 = 2.6;
const SETS_OFF: f64 = 0.8;
const STOPS: f64 = 0.15;
/// Columns from the player past which it catches up at once.
const LOST: f64 = 9.0;
/// Columns from the player its place is, and radians between the places of two of them.
const PLACE: f64 = 1.5;
const PLACE_TURN: f64 = 1.25;
/// Columns two helpers keep between them, and a helper and the player.
const ELBOW: f64 = 0.55;
/// Levels its feet climb or drop a tick.
const LEVEL_STEP: f64 = 0.16;
/// Columns from which the healer cures the player, and ticks between two cures.
const CURE_REACH: f64 = 3.2;
const CURE_REST: u32 = 110;
/// The share of its health below which the player gets a cure.
const CURE_BELOW: f64 = 0.92;
/// Columns from the player the mason goes for a cracked structure, and from which it hits it.
const MASON_SIGHT: f64 = 9.0;
const MASON_REACH: f64 = 1.25;
/// The share of a structure's health each hit of the mason gives back, and ticks between two.
const MASON_MENDS: f64 = 0.05;
const MASON_REST: u32 = 6;

/// What a helper is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HelperAct {
    /// Keeping by the player's side, or on its way to its work.
    Following,
    /// Doing what it knows, this many ticks in.
    Working(u32),
}

/// One of those who live in a camp and go with the player; nobody hurts them.
#[derive(Clone, Debug, PartialEq)]
pub struct Helper {
    pub id: u64,
    pub kind: HelperKind,
    /// The camp it lives in.
    pub camp: WorldCoord,
    pub at: GridPoint,
    /// Where it was the tick before, for the drawing between two ticks.
    pub was: GridPoint,
    /// The level of its feet, now and the tick before.
    pub level: f64,
    pub level_was: f64,
    /// Where it looks, as a direction over the ground.
    pub heading: GridPoint,
    pub act: HelperAct,
    /// Ticks until it can work again.
    pub rest: u32,
    /// Whether it is on its way to its place.
    walking: bool,
}

/// What a helper works on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Task {
    /// A stone at the raider at this index.
    Sling(usize),
    /// A cure for the player.
    Cure,
    /// A hit on the cracks of the structure at this index.
    Mend(usize),
}

impl Helper {
    /// A helper of `kind` from `camp`, standing at `at`.
    fn new(id: u64, kind: HelperKind, camp: WorldCoord, (at, level): (GridPoint, f64)) -> Self {
        Self {
            id,
            kind,
            camp,
            at,
            was: at,
            level,
            level_was: level,
            heading: GridPoint { x: 1.0, y: 1.0 },
            act: HelperAct::Following,
            rest: 0,
            walking: false,
        }
    }

    /// Where it is drawn `alpha` of the way between the last tick and this one, and its level.
    pub fn shown(&self, alpha: f64) -> (GridPoint, f64) {
        let mix = |from: f64, to: f64| from + (to - from) * alpha;
        let at = GridPoint {
            x: mix(self.was.x, self.at.x),
            y: mix(self.was.y, self.at.y),
        };
        (at, mix(self.level_was, self.level))
    }

    /// Lets one tick of its timers go by and settles its feet on the ground.
    fn age(&mut self, map: &ArenaMap) {
        self.was = self.at;
        self.level_was = self.level;
        self.rest = self.rest.saturating_sub(1);
        if let Some(level) = map.level(column_of(self.at)) {
            let gap = f64::from(level) - self.level;
            self.level += gap.clamp(-LEVEL_STEP, LEVEL_STEP);
        }
    }

    /// Looks towards `to`.
    fn face(&mut self, to: GridPoint) {
        if let Some(way) = direction(self.at, to) {
            self.heading = way;
        }
    }

    /// Moves it by `(dx, dy)`, sliding along whatever closes the way.
    fn push_by(&mut self, map: &ArenaMap, dx: f64, dy: f64) {
        if let Some(to) = map.slide((self.at, self.level), (dx, dy)) {
            self.at = to;
        }
    }

    /// Walks a tick towards `goal`, faster the further it was left behind.
    fn walk(&mut self, map: &ArenaMap, goal: GridPoint) {
        let far = distance(self.at, goal);
        self.walking = far > if self.walking { STOPS } else { SETS_OFF };
        if !self.walking {
            return;
        }
        let Some(way) = direction(self.at, goal) else {
            return;
        };
        self.face(goal);
        let hurry = if far > BEHIND { HURRY } else { 1.0 };
        let pace = (WALK * hurry / TICKS_PER_SECOND as f64).min(far);
        self.push_by(map, way.x * pace, way.y * pace);
    }

    /// Stands at `(at, level)` at once.
    fn appear(&mut self, (at, level): (GridPoint, f64)) {
        (self.at, self.was) = (at, at);
        (self.level, self.level_was) = (level, level);
        self.act = HelperAct::Following;
        self.walking = false;
    }
}

/// Where the helper at `index` keeps, around a player at `hero`.
fn place_of(index: usize, hero: GridPoint) -> GridPoint {
    let angle = 2.4 + PLACE_TURN * index as f64;
    let far = PLACE + 0.35 * (index / 3) as f64;
    GridPoint {
        x: hero.x + angle.cos() * far,
        y: hero.y + angle.sin() * far,
    }
}

impl Combat {
    /// Those who help the player.
    pub fn helpers(&self) -> &[Helper] {
        &self.helpers
    }

    /// The helpers' share of a tick: who moves in or out, and what each does.
    pub(super) fn step_helpers(&mut self, catalog: &CombatCatalog, map: &ArenaMap, hero: HeroAt) {
        self.muster(map, hero);
        let mut helpers = std::mem::take(&mut self.helpers);
        for (index, helper) in helpers.iter_mut().enumerate() {
            helper.age(map);
            let place = place_of(index, hero.at);
            if distance(helper.at, hero.at) > LOST {
                self.catch_up(helper, map, hero, place);
                continue;
            }
            let Some(stats) = self
                .structure_at(helper.camp)
                .map(|camp| camp.stats(catalog))
            else {
                continue;
            };
            let task = self.task_of(helper, (catalog, stats), hero);
            let goal = self.goal_of_task(task, stats, hero);
            let near = goal.filter(|(goal, reach)| distance(helper.at, *goal) <= *reach);
            if let HelperAct::Working(ticks) = helper.act {
                helper.act = HelperAct::Working(ticks + 1);
                if ticks == WORK_LANDS
                    && let Some(task) = task
                {
                    helper.rest = self.work(helper, task, (catalog, stats), hero);
                } else if ticks >= WORK_TICKS {
                    helper.act = HelperAct::Following;
                }
                continue;
            }
            match (task, goal, near) {
                (_, _, Some((at, _))) if helper.rest == 0 => {
                    helper.face(at);
                    helper.act = HelperAct::Working(0);
                }
                (Some(Task::Mend(_)), _, Some(_)) => {}
                (Some(Task::Mend(_)), Some((at, _)), None) => helper.walk(map, at),
                _ => helper.walk(map, place),
            }
        }
        keep_apart(&mut helpers, map, hero);
        self.helpers = helpers;
    }

    /// Has the helpers of every camp around: the new ones come out of it and those without one leave.
    fn muster(&mut self, map: &ArenaMap, hero: HeroAt) {
        let due: Vec<(WorldCoord, HelperKind)> = self
            .structures
            .iter()
            .filter(|one| one.kind == StructureKind::Camp && one.works())
            .flat_map(|one| {
                let living = usize::from(one.level).min(HELPER_KINDS.len());
                HELPER_KINDS[..living].iter().map(|kind| (one.cell, *kind))
            })
            .take(HELPERS_MAX)
            .collect();
        let events = &mut self.events;
        self.helpers.retain(|helper| {
            let stays = due.contains(&(helper.camp, helper.kind));
            if !stays {
                events.push(CombatEvent::HelperMoved {
                    at: helper.at,
                    level: helper.level,
                });
            }
            stays
        });
        for (camp, kind) in due {
            let here = |helper: &Helper| (helper.camp, helper.kind) == (camp, kind);
            if self.helpers.iter().any(here) {
                continue;
            }
            let door = GridPoint {
                x: f64::from(camp.x),
                y: f64::from(camp.y),
            };
            let Some(spot) = spot_near(map, door).or_else(|| spot_near(map, hero.at)) else {
                continue;
            };
            self.helpers
                .push(Helper::new(self.next_id, kind, camp, spot));
            self.next_id += 1;
            self.events.push(CombatEvent::HelperMoved {
                at: spot.0,
                level: spot.1,
            });
        }
    }

    /// Brings a helper left far behind to the player's side, where there is ground for it.
    fn catch_up(&mut self, helper: &mut Helper, map: &ArenaMap, hero: HeroAt, place: GridPoint) {
        let spot = map
            .level(column_of(place))
            .map(|level| (place, f64::from(level)))
            .or_else(|| spot_near(map, hero.at));
        let Some(spot) = spot else {
            return;
        };
        helper.appear(spot);
        self.events.push(CombatEvent::HelperMoved {
            at: spot.0,
            level: spot.1,
        });
    }

    /// What there is for `helper` to do now, if anything.
    fn task_of(
        &self,
        helper: &Helper,
        (catalog, stats): (&CombatCatalog, &StructureLevel),
        hero: HeroAt,
    ) -> Option<Task> {
        match helper.kind {
            HelperKind::Slinger => self
                .unspoken(helper.at, stats.range, 1)
                .first()
                .map(|raider| Task::Sling(*raider)),
            HelperKind::Healer => {
                let ails = self.hero.ails.shown().is_some();
                (ails || self.hero.share() < CURE_BELOW).then_some(Task::Cure)
            }
            HelperKind::Mason => self
                .structures
                .iter()
                .enumerate()
                .filter(|(_, one)| one.works() && one.share(catalog) < 1.0)
                .filter(|(_, one)| distance(one.at(), hero.at) <= MASON_SIGHT)
                .min_by(|(_, a), (_, b)| {
                    distance(a.at(), helper.at).total_cmp(&distance(b.at(), helper.at))
                })
                .map(|(index, _)| Task::Mend(index)),
        }
    }

    /// Where `task` is done and from how far.
    fn goal_of_task(
        &self,
        task: Option<Task>,
        stats: &StructureLevel,
        hero: HeroAt,
    ) -> Option<(GridPoint, f64)> {
        Some(match task? {
            Task::Sling(raider) => (self.raiders[raider].at, stats.range),
            Task::Cure => (hero.at, CURE_REACH),
            Task::Mend(index) => (self.structures[index].at(), MASON_REACH),
        })
    }

    /// Does `task`; answers with the ticks `helper` rests after it.
    fn work(
        &mut self,
        helper: &Helper,
        task: Task,
        (catalog, stats): (&CombatCatalog, &StructureLevel),
        hero: HeroAt,
    ) -> u32 {
        match task {
            Task::Sling(raider) => {
                let launch = Launch {
                    kind: ShotKind::Stone,
                    from: helper.at,
                    height: helper.level + HERO_HAND,
                    damage: stats.damage * self.hero.masonry(StructureKind::Camp),
                    splash: 0.0,
                    venom: 0.0,
                };
                self.launch(launch, raider);
                stats.cooldown
            }
            Task::Cure => {
                self.hero.ails.clear();
                self.hero.mend(stats.mend);
                self.events.push(CombatEvent::Cured {
                    from: helper.at,
                    to: hero.at,
                });
                CURE_REST
            }
            Task::Mend(index) => {
                let one = &mut self.structures[index];
                let full = one.stats(catalog).health;
                one.health = (one.health + full * MASON_MENDS).min(full);
                self.events.push(CombatEvent::Mended { cell: one.cell });
                MASON_REST
            }
        }
    }
}

/// The middle of the open cell nearest to `at` with its level, `at`'s own the last.
fn spot_near(map: &ArenaMap, at: GridPoint) -> Option<(GridPoint, f64)> {
    let cell = column_of(at);
    [
        (1, 0),
        (0, 1),
        (1, 1),
        (-1, 0),
        (0, -1),
        (1, -1),
        (-1, 1),
        (-1, -1),
        (0, 0),
    ]
    .into_iter()
    .find_map(|(dx, dy)| {
        let cell = WorldCoord {
            x: cell.x + dx,
            y: cell.y + dy,
        };
        let level = map.level(cell)?;
        let at = GridPoint {
            x: f64::from(cell.x),
            y: f64::from(cell.y),
        };
        Some((at, f64::from(level)))
    })
}

/// Pushes apart the helpers that stand on each other or on the player.
fn keep_apart(helpers: &mut [Helper], map: &ArenaMap, hero: HeroAt) {
    for one in 0..helpers.len() {
        let at = helpers[one].at;
        let others = helpers[..one].iter().map(|other| other.at);
        let push: Vec<GridPoint> = others
            .chain([hero.at])
            .filter(|other| distance(*other, at) < ELBOW)
            .map(|other| direction(other, at).unwrap_or(GridPoint { x: 0.7, y: -0.7 }))
            .collect();
        for way in push {
            helpers[one].push_by(map, way.x * 0.06, way.y * 0.06);
        }
    }
}

#[cfg(test)]
#[path = "helpers.test.rs"]
mod tests;
