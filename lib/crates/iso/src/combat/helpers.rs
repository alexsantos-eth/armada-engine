use super::arena::{Combat, CombatEvent, HeroAt};
use super::blows::HERO_HAND;
use super::catalog::{CombatCatalog, HELPER_KINDS, HelperKind, StructureKind, StructureLevel};
use super::field::{ArenaGround, ArenaMap, FlowField};
use super::raider::{column_of, direction, distance};
use super::shots::{Launch, ShotKind};
use crate::grid::WorldCoord;
use crate::player::physics::{
    PlayerGround, PlayerObstacle, PlayerState, create_player, jump_player, step_player,
};
use crate::projection::GridPoint;
use crate::terrain::TerrainColumn;
use crate::terrain::TerrainMaterial;

/// The most helpers that follow the player, whatever the camps.
pub const HELPERS_MAX: usize = 6;
/// Ticks a helper takes to do its work once, and the one it is done on.
pub const WORK_TICKS: u32 = 15;
pub const WORK_LANDS: u32 = 6;
/// The share of the player's walk a helper goes at: it never outpaces the player.
const PACE: f64 = 0.7;
/// Columns from the player past which a helper makes up its mind to follow, and the ticks it takes to.
const FAR: f64 = 4.0;
const REACTS: u32 = 14;
/// Ticks more each one after the first takes, so they do not set off as one.
const REACTS_LATER: u32 = 7;
/// Columns from the player at which it stops, and how much further back each one after the first does.
const STOPS: f64 = 1.7;
const STOPS_BACK: f64 = 0.45;
/// Columns from the player past which it catches up at once, and how near it turns up.
const LOST: f64 = 12.0;
const TURNS_UP: f64 = 3.0;
/// Columns one moves a tick below which it is stuck, the ticks of that before it jumps and before it gives up.
const STUCK_STEP: f64 = 0.012;
const STUCK_JUMP: u32 = 7;
const STUCK_LOST: u32 = 90;
/// Ticks a way is good for before it is looked for again.
const ROUTE_TICKS: u32 = 16;
/// The side of the square a helper and the player block for a helper, and how tall they are.
const BODY_SIDE: f64 = 0.26;
const BODY_TALL: f64 = 0.8;
/// Columns ahead at which it turns aside from a body, how wide that is, and its way then: on and aside.
const SKIRTS: f64 = 0.9;
const BODY_WIDE: f64 = 0.55;
const SKIRT_KEEPS: f64 = 0.4;
const SKIRT_TURNS: f64 = 0.9;
/// Columns ahead at which it waits for the one before it.
const QUEUE: f64 = 0.75;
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

/// The way to `goal`, looked for `age` ticks ago.
#[derive(Clone, Debug)]
struct Route {
    goal: WorldCoord,
    field: FlowField,
    age: u32,
}

/// One of those who live in a camp and go with the player; nobody hurts them.
#[derive(Clone, Debug)]
pub struct Helper {
    pub id: u64,
    pub kind: HelperKind,
    /// The camp it lives in.
    pub camp: WorldCoord,
    /// Its body, which walks, climbs, jumps, swims and bumps into things just as the player's.
    pub body: PlayerState,
    /// Where it looks, as a direction over the ground.
    pub heading: GridPoint,
    pub act: HelperAct,
    /// Ticks until it can work again.
    pub rest: u32,
    /// Whether it is on its way to the player.
    following: bool,
    /// Ticks the player has been too far.
    noticed: u32,
    /// Ticks it has been walking without getting anywhere.
    stuck: u32,
    route: Option<Route>,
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

/// The world as the body of a helper finds it: the ground of the fight and whoever stands in the way.
struct HelperGround<'a, G: ?Sized> {
    ground: &'a G,
    others: &'a [(GridPoint, f64)],
}

impl<G: ArenaGround + ?Sized> PlayerGround<TerrainMaterial> for HelperGround<'_, G> {
    fn column_at(&self, x: i32, y: i32) -> Option<TerrainColumn> {
        self.ground.column_under(x, y)
    }

    fn obstacles_at(&self, x: i32, y: i32) -> Vec<PlayerObstacle> {
        let mut bodies = self.ground.bodies_on(x, y);
        let here = self
            .others
            .iter()
            .filter(|(at, _)| column_of(*at) == WorldCoord { x, y });
        bodies.extend(here.map(|(at, level)| PlayerObstacle {
            walkable: false,
            height: Some(BODY_TALL),
            elevation: Some(*level),
            side: Some(BODY_SIDE),
            centre: Some(*at),
        }));
        bodies
    }
}

impl Helper {
    /// A helper of `kind` from `camp`, standing at `at` on `ground`.
    fn new<G: ArenaGround + ?Sized>(
        id: u64,
        kind: HelperKind,
        camp: WorldCoord,
        (ground, at): (&G, GridPoint),
    ) -> Self {
        let others = &[];
        Self {
            id,
            kind,
            camp,
            body: create_player(&HelperGround { ground, others }, at),
            heading: GridPoint { x: 1.0, y: 1.0 },
            act: HelperAct::Following,
            rest: 0,
            following: false,
            noticed: 0,
            stuck: 0,
            route: None,
        }
    }

    /// The point of the ground its feet are over.
    pub fn at(&self) -> GridPoint {
        GridPoint {
            x: self.body.x,
            y: self.body.y,
        }
    }

    /// The level of its feet, in the air too.
    pub fn level(&self) -> f64 {
        self.body.elevation + self.body.height
    }

    /// Whether it is on its feet, neither in the air, in the water nor on its way up a block.
    fn stands(&self) -> bool {
        let body = &self.body;
        body.climb.is_none() && body.swim.is_none() && body.vertical_speed.is_none()
    }

    /// Lets one tick of its timers go by.
    fn age(&mut self) {
        self.rest = self.rest.saturating_sub(1);
        if let Some(route) = self.route.as_mut() {
            route.age += 1;
        }
    }

    /// Looks towards `to`.
    fn face(&mut self, to: GridPoint) {
        if let Some(way) = direction(self.at(), to) {
            self.heading = way;
        }
    }

    /// Stands still.
    fn halt(&mut self) {
        self.body.walk = GridPoint::default();
        self.stuck = 0;
    }

    /// Heads for `goal` by the way there is around what stands in between, and jumps when it gets stuck.
    fn walk(&mut self, map: &ArenaMap, goal: GridPoint) {
        let (from, to) = (column_of(self.at()), column_of(goal));
        let fresh = |route: &Route| route.goal == to && route.age < ROUTE_TICKS;
        if !self.route.as_ref().is_some_and(fresh) {
            self.route = Some(Route {
                goal: to,
                field: FlowField::flood(map, &[(to, 0.0)]),
                age: 0,
            });
        }
        let next = self
            .route
            .as_ref()
            .and_then(|route| route.field.toward(map, from));
        let step = next
            .filter(|next| *next != to)
            .map_or(goal, |next| GridPoint {
                x: f64::from(next.x),
                y: f64::from(next.y),
            });
        let Some(way) = direction(self.at(), step).or_else(|| direction(self.at(), goal)) else {
            return self.halt();
        };
        self.heading = way;
        self.body.walk = GridPoint {
            x: way.x * PACE,
            y: way.y * PACE,
        };
        if self.stuck > 0 && self.stuck.is_multiple_of(STUCK_JUMP) {
            jump_player(&mut self.body);
        }
    }

    /// Turns aside from whoever of `others` stands right ahead of it.
    fn skirt(&mut self, others: &[(GridPoint, f64)]) {
        let (at, way) = (self.at(), self.body.walk);
        let ahead = others.iter().find_map(|(other, _)| {
            let (dx, dy) = (other.x - at.x, other.y - at.y);
            let (along, aside) = (dx * way.x + dy * way.y, dy * way.x - dx * way.y);
            let blocks = along > 0.0 && dx.hypot(dy) < SKIRTS && aside.abs() < BODY_WIDE * PACE;
            blocks.then_some(if aside > 0.0 { -1.0 } else { 1.0 })
        });
        if let Some(side) = ahead {
            self.body.walk = GridPoint {
                x: way.x * SKIRT_KEEPS - way.y * side * SKIRT_TURNS,
                y: way.y * SKIRT_KEEPS + way.x * side * SKIRT_TURNS,
            };
        }
    }

    /// Whether it goes after a player at `hero`, the `index`th of them: late to notice, and only from afar.
    fn follows(&mut self, index: usize, hero: GridPoint) -> bool {
        let (far, late) = (distance(self.at(), hero), index as u32 * REACTS_LATER);
        self.noticed = if far > FAR { self.noticed + 1 } else { 0 };
        let stop = STOPS + STOPS_BACK * index as f64;
        self.following = if self.following {
            far > stop
        } else {
            self.noticed > REACTS + late
        };
        self.following
    }

    /// Moves its body a tick over `ground`, among `others`.
    fn step<G: ArenaGround + ?Sized>(&mut self, ground: &G, others: &[(GridPoint, f64)]) {
        let from = self.at();
        step_player(&mut self.body, &HelperGround { ground, others }, 1);
        let walks = self.body.walk != GridPoint::default() && self.body.climb.is_none();
        self.stuck = if walks && distance(from, self.at()) < STUCK_STEP {
            self.stuck + 1
        } else {
            0
        };
    }
}

impl Combat {
    /// Those who help the player.
    pub fn helpers(&self) -> &[Helper] {
        &self.helpers
    }

    /// The helpers' share of a tick: who moves in or out, what each does and where its body goes.
    pub(super) fn step_helpers<G: ArenaGround + ?Sized>(
        &mut self,
        catalog: &CombatCatalog,
        (map, ground): (&ArenaMap, &G),
        hero: HeroAt,
    ) {
        self.muster((map, ground), hero);
        let mut helpers = std::mem::take(&mut self.helpers);
        for index in 0..helpers.len() {
            let mut others: Vec<(GridPoint, f64)> = helpers
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, other)| (other.at(), other.level()))
                .collect();
            let helper = &mut helpers[index];
            helper.age();
            if distance(helper.at(), hero.at) > LOST || helper.stuck > STUCK_LOST {
                let taken: Vec<GridPoint> = others.iter().map(|(at, _)| *at).collect();
                self.catch_up(helper, (map, ground, &taken), hero);
                continue;
            }
            self.direct(helper, index, (catalog, map), hero);
            if waits(helper, &others, hero.at) {
                helper.halt();
            }
            others.push((hero.at, hero.level));
            helper.skirt(&others);
            helper.step(ground, &others);
        }
        self.helpers = helpers;
    }

    /// Has `helper`, the `index`th, do its work if there is any in reach, or go where it has to.
    fn direct(
        &mut self,
        helper: &mut Helper,
        index: usize,
        (catalog, map): (&CombatCatalog, &ArenaMap),
        hero: HeroAt,
    ) {
        let Some(stats) = self
            .structure_at(helper.camp)
            .map(|camp| camp.stats(catalog))
        else {
            return;
        };
        let task = self.task_of(helper, (catalog, stats), hero);
        let goal = self.goal_of_task((task, helper.at()), stats, hero);
        let near = goal.filter(|(goal, reach)| distance(helper.at(), *goal) <= *reach);
        let follows = helper.follows(index, hero.at);
        if let HelperAct::Working(ticks) = helper.act {
            helper.halt();
            helper.act = HelperAct::Working(ticks + 1);
            if ticks == WORK_LANDS
                && let Some(task) = task
            {
                helper.rest = self.work(helper, task, (catalog, stats), hero);
            } else if ticks >= WORK_TICKS {
                helper.act = HelperAct::Following;
            }
            return;
        }
        let ready = helper.rest == 0 && helper.stands();
        match (task, goal, near) {
            (_, _, Some((at, _))) if ready => {
                helper.halt();
                helper.face(at);
                helper.act = HelperAct::Working(0);
            }
            (Some(Task::Mend(_)), _, Some(_)) => helper.halt(),
            (Some(Task::Mend(_) | Task::Cure), Some((at, _)), None) => helper.walk(map, at),
            _ if follows => helper.walk(map, hero.at),
            _ => helper.halt(),
        }
    }

    /// Has the helpers of every camp around: the new ones come out of it and those without one leave.
    fn muster<G: ArenaGround + ?Sized>(&mut self, (map, ground): (&ArenaMap, &G), hero: HeroAt) {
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
                    at: helper.at(),
                    level: helper.level(),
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
            let taken: Vec<GridPoint> = self.helpers.iter().map(Helper::at).collect();
            let spot = |at| spot_near(map, at, &taken);
            let Some(spot) = spot(door).or_else(|| spot(hero.at)) else {
                continue;
            };
            self.helpers
                .push(Helper::new(self.next_id, kind, camp, (ground, spot.0)));
            self.next_id += 1;
            self.events.push(CombatEvent::HelperMoved {
                at: spot.0,
                level: spot.1,
            });
        }
    }

    /// Has a helper left far behind turn up a few columns from the player, on the side it was coming from.
    fn catch_up<G: ArenaGround + ?Sized>(
        &mut self,
        helper: &mut Helper,
        (map, ground, taken): (&ArenaMap, &G, &[GridPoint]),
        hero: HeroAt,
    ) {
        let way = direction(hero.at, helper.at()).unwrap_or_default();
        let beside = GridPoint {
            x: hero.at.x + way.x * TURNS_UP,
            y: hero.at.y + way.y * TURNS_UP,
        };
        let spot = |at| spot_near(map, at, taken);
        let Some((at, level)) = spot(beside).or_else(|| spot(hero.at)) else {
            return;
        };
        let new = Helper::new(helper.id, helper.kind, helper.camp, (ground, at));
        *helper = new;
        helper.face(hero.at);
        self.events.push(CombatEvent::HelperMoved { at, level });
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
                .unspoken(helper.at(), stats.range, 1)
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
                    distance(a.at(), helper.at()).total_cmp(&distance(b.at(), helper.at()))
                })
                .map(|(index, _)| Task::Mend(index)),
        }
    }

    /// Where a helper at `from` does `task`, and from how far.
    fn goal_of_task(
        &self,
        (task, from): (Option<Task>, GridPoint),
        stats: &StructureLevel,
        hero: HeroAt,
    ) -> Option<(GridPoint, f64)> {
        Some(match task? {
            Task::Sling(raider) => (self.raiders[raider].at, stats.range),
            Task::Cure => (hero.at, CURE_REACH),
            Task::Mend(index) => (self.structures[index].near(from), MASON_REACH),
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
                    from: helper.at(),
                    height: helper.level() + HERO_HAND,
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
                    from: helper.at(),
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

/// The middle and level of the open cell nearest to `at` with nobody of `taken` on it; its own the last.
fn spot_near(map: &ArenaMap, at: GridPoint, taken: &[GridPoint]) -> Option<(GridPoint, f64)> {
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
        if taken.iter().any(|at| column_of(*at) == cell) {
            return None;
        }
        let level = map.level(cell)?;
        let at = GridPoint {
            x: f64::from(cell.x),
            y: f64::from(cell.y),
        };
        Some((at, f64::from(level)))
    })
}

/// Whether `helper` waits for one of `others` right ahead of it on the way to `hero`.
fn waits(helper: &Helper, others: &[(GridPoint, f64)], hero: GridPoint) -> bool {
    let (at, way) = (helper.at(), helper.body.walk);
    helper.following
        && others.iter().any(|(other, _)| {
            let ahead = (other.x - at.x) * way.x + (other.y - at.y) * way.y;
            let apart = distance(*other, at);
            apart < QUEUE
                && ahead > 0.6 * PACE * apart
                && distance(*other, hero) < distance(at, hero)
        })
}

#[cfg(test)]
#[path = "helpers.test.rs"]
mod tests;
