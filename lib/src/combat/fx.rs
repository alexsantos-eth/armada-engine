use iso::combat::ShotKind;
use iso::projection::{GridPoint, ProjectionConfig};
use iso::scene_order::DrawKey;
use iso_engine::particles::{AirPoint, Births, Scatter, light_by_day, push_glow, tone as colour};
use macroquad::prelude::Color;

use crate::assets::sprites::{GlowQuad, SpriteDraw, scene_key};
use crate::effects::chunk::{Chunk, clay_tones, heat_tones, shine_tones};
use crate::effects::fire::{FireSpot, SPARK};
use crate::effects::flame::SHAPES;
use crate::game::config::ENTITY_LAYER;

use super::blast::Blast;
use super::flare::Flare;

/// The most motes, flashes and rings alive at once; past it the new ones are left out.
pub(crate) const MOTES_MAX: usize = 420;
const FLASHES_MAX: usize = 14;
const RINGS_MAX: usize = 12;
/// The most explosions at once; one more takes the place of the oldest.
pub(crate) const BLASTS_MAX: usize = 7;
/// The lamps the bursts of light, and the stones in the air, throw at once.
pub(crate) const LAMPS_MAX: usize = 3;
/// The lamps of a whole fight the light maps take, balls of fire included: apart from the world's fires.
pub(crate) const FIGHT_LAMPS: usize = 12;
/// Blocks a second squared everything heavy falls at, and the share of its speed a bounce keeps.
const GRAVITY: f64 = 9.0;
const BOUNCE: f64 = 0.35;
/// The longest step a stalled frame moves the motes, in milliseconds.
const STEP_MAX_MS: f64 = 50.0;
/// Points round a ring, and how thick its band is against its radius.
const RING_POINTS: usize = 28;
const RING_BAND: f64 = 0.3;
/// How tall a glow is against its width, and the blocks over a floor from which a mote is in the air.
const GLOW_TALL: f64 = 0.8;
const ALOFT: f64 = 0.75;
/// The spikes a burst of light opens with, how far they reach against its glow and for how much of its life.
const SPIKES: usize = 9;
const SPIKES_REACH: (f64, f64) = (0.9, 0.7);

/// Two tones of something that shines, the core and the body, `0xRRGGBB`.
pub(crate) type Glow = (u32, u32);
/// The tones of fire, of experience, of a new upgrade and of resin.
pub(crate) const FIRE: Glow = (0xffe9a0, 0xff9a30);
pub(crate) const TEAL: Glow = (0xd8fff8, 0x4fd6c4);
pub(crate) const GOLD: Glow = (0xfff6cc, 0xf4c040);
pub(crate) const RESIN: Glow = (0xffe2a0, 0xe8952a);
/// The tones of a fruit.
pub(crate) const LEAF: Glow = (0xf4ffd0, 0x9cd84a);
/// The tones of a spire's bolt and of the storm's.
pub(crate) const AMBER: Glow = (0xfff4cc, 0xffb02e);
pub(crate) const STORM: Glow = (0xeef8ff, 0x86c6ff);
/// The bends of a bolt for each column it runs, how far they stray, and half its width, in tiles.
const BOLT_BENDS: f64 = 3.5;
const BOLT_STRAY: f64 = 0.16;
const BOLT_WIDE: (f64, f64) = (0.085, 0.018);
/// The most bolts alive at once, and the blocks up lightning comes down from.
const BOLTS_MAX: usize = 8;
const SKY: f64 = 5.0;
/// How wide the breath of a flame tower opens, in radians to each side.
const BREATH_OPENS: f64 = 0.5;
/// The share of its reach the middle of its fire is at, and how many blocks it has come down by then.
const BREATH_LIGHT: (f64, f64) = (0.55, 0.5);
/// Sparks the player leaves behind for every column it covers, and what each rank of its trail adds.
const WAKE_RATE: (f64, f64) = (15.0, 5.0);
/// How far to each side of its way and how high over its feet they hang: the room its body takes.
const WAKE_WIDE: f64 = 0.27;
const WAKE_TALL: (f64, f64) = (0.06, 0.8);
/// The longest way between two frames that still leaves sparks, in columns.
const WAKE_LEAP: f64 = 1.6;
/// Seconds of its way a spark of the wake spans, and how fast it glimmers, in radians a second.
const WAKE_STREAK_S: f64 = 0.3;
const WAKE_GLIMMER: f64 = 17.0;
/// The tones a spark of the wake cools through.
const WAKE_TONES: [Glow; 3] = [GOLD, FIRE, (0xffb070, 0xe8562a)];
/// The clay thrown up by the ground.
const EARTH: [u32; 2] = [0x8a6a4a, 0x6f5236];
/// The tones of dust.
const DUST: [u32; 3] = [0xe4d3b4, 0xd6c3a0, 0xc2ae8a];
/// How cold, out of 1, a flame and a coal are as they come out.
const FLAME_COLD: f64 = 0.16;
const SOOT_COLD: f64 = 0.66;
/// Milliseconds after the fire by which the last of its smoke is out.
const PLUME_LATE: f64 = 180.0;
/// The tone of the wave an explosion sends over the ground.
const SHOCK: u32 = 0xfff08a;
/// How fast what tumbles turns, in radians a second.
const TUMBLE: f64 = 7.0;

/// What a mote looks like.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Look {
    /// A point of light with a halo.
    Ember(Glow),
    /// A spark of the player's wake: it hangs where it was left, glimmers and cools.
    Wake,
    /// A lump of clay that tumbles.
    Clay(u32),
    /// A lump of fire that cools down to pale ash.
    Flame,
    /// A dark lump of smoke, red at first.
    Soot,
    /// A lump of light that tumbles and dims.
    Shard(Glow),
    /// A puff of dust.
    Dust,
}

/// Something small in the air.
#[derive(Clone, Copy, Debug)]
struct Mote {
    look: Look,
    /// Columns (x, y) and blocks over elevation zero.
    at: [f64; 3],
    /// Columns and blocks a second.
    speed: [f64; 3],
    /// The share of [`GRAVITY`] that pulls it down; negative ones rise.
    weight: f64,
    /// The share of its speed the air takes a second.
    drag: f64,
    /// The height it bounces on.
    floor: f64,
    size: f64,
    /// A number of its own from 0 to 1, for its shape and its turn.
    seed: f64,
    age_ms: f64,
    life_ms: f64,
}

/// A burst of light: a glow where it is and a lamp on the ground around it.
#[derive(Clone, Debug)]
struct Flash {
    at: AirPoint,
    tones: Glow,
    /// How far the glow reaches, in tiles, and how much it lights against a campfire.
    reach: f64,
    light: f32,
    /// The spikes it opens with; an explosion brings its own.
    flare: Option<Flare>,
    age_ms: f64,
    life_ms: f64,
}

/// A wave that runs over the ground.
#[derive(Clone, Copy, Debug)]
struct Ring {
    at: AirPoint,
    tone: u32,
    alpha: f32,
    radius: f64,
    age_ms: f64,
    life_ms: f64,
}

/// A crooked line of light, fixed as it was born.
#[derive(Clone, Debug)]
struct Bolt {
    points: Vec<AirPoint>,
    tones: Glow,
    age_ms: f64,
    life_ms: f64,
}

/// Everything the fight throws into the air: light, fire, clay, smoke and dust. View state, never saved.
#[derive(Clone, Debug)]
pub(crate) struct Fx {
    motes: Vec<Mote>,
    flashes: Vec<Flash>,
    rings: Vec<Ring>,
    bolts: Vec<Bolt>,
    blasts: Vec<Blast>,
    /// Motes owed by the trails, in fractions of one.
    owed: Births,
    /// Sparks owed by the player's trail, in fractions of one.
    owed_sparks: Births,
    /// Where the player last left sparks.
    wake_from: Option<AirPoint>,
    scatter: Scatter,
}

impl Default for Fx {
    fn default() -> Self {
        Self {
            motes: Vec::with_capacity(MOTES_MAX),
            flashes: Vec::new(),
            rings: Vec::new(),
            bolts: Vec::new(),
            blasts: Vec::new(),
            owed: Births::default(),
            owed_sparks: Births::default(),
            wake_from: None,
            scatter: Scatter::new(0xB1A5_7ED0_C1A7_0001),
        }
    }
}

/// The point over the ground of what is at `at`, `height` blocks up.
pub(crate) fn over(at: GridPoint, height: f64) -> AirPoint {
    AirPoint {
        x: at.x + 0.5,
        y: at.y + 0.5,
        height,
    }
}

impl Fx {
    /// Ages everything by `elapsed_ms` of real time and drops what is spent.
    pub(crate) fn advance(&mut self, elapsed_ms: f64) {
        let elapsed = elapsed_ms.max(0.0);
        let dt = elapsed.min(STEP_MAX_MS) / 1000.0;
        for mote in &mut self.motes {
            mote.age_ms += elapsed;
            if mote.age_ms > 0.0 {
                mote.fly(dt);
            }
        }
        for flash in &mut self.flashes {
            flash.age_ms += elapsed;
            if let Some(flare) = &mut flash.flare {
                let _ = flare.advance(elapsed);
            }
        }
        for ring in &mut self.rings {
            ring.age_ms += elapsed;
        }
        for bolt in &mut self.bolts {
            bolt.age_ms += elapsed;
        }
        self.blasts.retain_mut(|one| one.advance(elapsed));
        let (lit, out): (Vec<Bolt>, Vec<Bolt>) = std::mem::take(&mut self.bolts)
            .into_iter()
            .partition(|one| one.age_ms < one.life_ms);
        self.bolts = lit;
        for bolt in out {
            self.crumble(&bolt.points, bolt.tones);
        }
        self.motes.retain(|one| one.age_ms < one.life_ms);
        self.flashes.retain(|one| one.age_ms < one.life_ms);
        self.rings.retain(|one| one.age_ms < one.life_ms);
    }

    /// How many motes are in the air.
    #[cfg(test)]
    pub(crate) fn live(&self) -> usize {
        self.motes.len()
    }

    /// The lamps the bursts of light are this instant, the brightest first.
    pub(crate) fn lamps(&self) -> Vec<FireSpot> {
        let mut lamps: Vec<FireSpot> = self
            .flashes
            .iter()
            .filter(|flash| flash.light > 0.0)
            .map(|flash| FireSpot {
                x: flash.at.x,
                y: flash.at.y,
                ground: flash.at.height - 0.28,
                light: flash.light * flash.glow() as f32,
                steady: true,
                cold: flash.cold(),
            })
            .collect();
        lamps.sort_by(|a, b| b.light.total_cmp(&a.light));
        lamps.truncate(LAMPS_MAX);
        lamps
    }

    /// The stone leaves the hand: a few sparks the way it goes.
    pub(crate) fn muzzle(&mut self, kind: ShotKind, at: AirPoint, way: GridPoint) {
        match kind {
            ShotKind::Stone => {
                self.flash(at, FIRE, (0.32, 0.5, 120.0));
                self.puffs(at, 2, (0.9, 0.1), Look::Flame, way);
                self.embers(at, 3, (0.8, 1.6), FIRE, way);
            }
            ShotKind::Dart => {
                self.flash(at, GOLD, (0.26, 0.45, 120.0));
                self.puffs(at, 3, (0.5, 0.1), Look::Dust, way);
                self.clay(at, 2, (0.7, 1.2), &[0xb07a45]);
            }
            ShotKind::Boulder => {
                self.flash(at, FIRE, (0.7, 0.9, 170.0));
                self.puffs(at, 4, (1.1, 0.2), Look::Flame, way);
                self.puffs(at, 6, (0.8, 0.19), Look::Soot, way);
                self.embers(at, 6, (1.0, 2.2), FIRE, way);
            }
        }
    }

    /// What a shot at `at` sheds in `elapsed_ms` of flight.
    pub(crate) fn trail(&mut self, kind: ShotKind, at: AirPoint, elapsed_ms: f64) {
        let rate = match kind {
            ShotKind::Stone => 40.0,
            ShotKind::Dart => 16.0,
            ShotKind::Boulder => 60.0,
        };
        self.owed
            .owe(rate * elapsed_ms.clamp(0.0, STEP_MAX_MS) / 1000.0);
        let from = self.motes.len();
        let still = GridPoint { x: 0.0, y: 0.0 };
        while self.owed.take() {
            match kind {
                ShotKind::Stone => self.puffs(at, 1, (0.06, 0.085), Look::Flame, still),
                ShotKind::Dart => self.puffs(at, 1, (0.05, 0.05), Look::Dust, still),
                ShotKind::Boulder => {
                    self.puffs(at, 1, (0.12, 0.16), Look::Flame, still);
                    self.embers(at, 1, (0.1, 0.6), FIRE, still);
                }
            }
        }
        for mote in &mut self.motes[from..] {
            mote.floor = f64::NEG_INFINITY;
        }
    }

    /// The sparks a trail of `rank` leaves hanging along the way of the player, whose feet are now at `at`.
    pub(crate) fn wake(&mut self, at: AirPoint, rank: u8) {
        let Some(from) = self.wake_from.replace(at) else {
            return;
        };
        let (dx, dy) = (at.x - from.x, at.y - from.y);
        let long = dx.hypot(dy);
        if long > WAKE_LEAP || long < 1e-6 {
            return;
        }
        let way = GridPoint {
            x: dx / long,
            y: dy / long,
        };
        self.owed_sparks
            .owe((WAKE_RATE.0 + WAKE_RATE.1 * f64::from(rank)) * long);
        while self.owed_sparks.take() {
            let along = self.scatter.unit();
            let aside = (self.scatter.range(-1.0, 1.0) + self.scatter.range(-1.0, 1.0)) / 2.0;
            let lift = self.scatter.range(WAKE_TALL.0, WAKE_TALL.1);
            let spot = AirPoint {
                x: from.x + dx * along - way.y * aside * WAKE_WIDE,
                y: from.y + dy * along + way.x * aside * WAKE_WIDE,
                height: from.height + (at.height - from.height) * along + lift,
            };
            let (drawn, spread) = (self.scatter.range(0.1, 0.6), aside * 0.24);
            let speed = [
                way.x * drawn - way.y * spread,
                way.y * drawn + way.x * spread,
                self.scatter.range(-0.06, 0.26),
            ];
            let life = self.scatter.range(700.0, 2000.0) * (1.15 - 0.45 * aside.abs());
            let shape = (self.scatter.range(0.014, 0.036), 0.0, 1.5, life);
            self.push(Look::Wake, spot, speed, shape);
        }
    }

    /// The player stands: its wake goes on from wherever it sets off again.
    pub(crate) fn rest_wake(&mut self) {
        self.wake_from = None;
    }

    /// A stone or a dart arrives: a glint, sparks and splinters of `clay`.
    pub(crate) fn hit(&mut self, at: AirPoint, way: GridPoint, clay: u32, hot: bool) {
        self.flash(at, FIRE, (if hot { 0.5 } else { 0.32 }, 0.6, 130.0));
        if hot {
            self.fireball(at, 4, 1.3, 0.13);
            self.embers(at, 5, (0.9, 2.4), FIRE, way);
        } else {
            self.puffs(at, 2, (0.5, 0.11), Look::Dust, way);
        }
        self.clay(at, 4, (0.9, 1.8), &[clay]);
    }

    /// The wisp goes through somebody; a `radius` over zero has its fire jump that far.
    pub(crate) fn scorch(&mut self, at: AirPoint, radius: f64) {
        let wide = radius.max(0.45);
        self.flash(at, FIRE, (0.32 + radius * 0.25, 0.9, 200.0));
        self.fireball(at, 7, wide * 1.5, 0.12 + radius * 0.1);
        self.embers(at, 10, (1.0, 2.8), FIRE, GridPoint { x: 0.0, y: 0.0 });
        if radius > 0.0 {
            let foot = AirPoint {
                height: at.height - 0.3,
                ..at
            };
            self.ring(foot, FIRE.1, (radius * 1.2, 0.55, 340.0));
            self.plume(at, 6, radius * 0.7);
        }
    }

    /// Something blows up over `radius` columns: a [`Blast`], its light, a wave over the ground and sparks.
    pub(crate) fn explode(&mut self, at: AirPoint, radius: f64) {
        self.flash(at, FIRE, (0.5 + radius * 0.25, 1.4, 560.0));
        if let Some(flash) = self.flashes.last_mut() {
            flash.flare = None;
        }
        self.ring(at, SHOCK, (radius * 1.15, 0.42, 380.0));
        self.embers(at, 14, (1.4, 4.2), FIRE, GridPoint { x: 0.0, y: 0.0 });
        if self.blasts.len() >= BLASTS_MAX {
            self.blasts.remove(0);
        }
        let floor = floor_under(at.height);
        let ground = AirPoint {
            height: if floor.is_finite() { floor } else { at.height },
            ..at
        };
        self.blasts
            .push(Blast::new(ground, radius, &mut self.scatter));
    }

    /// A beaten raider bursts into its own clay.
    pub(crate) fn burst(&mut self, at: AirPoint, clay: u32, size: f64) {
        self.flash(at, (0xfff0d0, clay), (0.45 * size, 0.4, 160.0));
        let count = (12.0 * size) as usize;
        self.clay(at, count, (1.0, 2.6), &[clay, clay, 0xe9dcc4]);
        self.puffs(
            at,
            4,
            (0.45, 0.17 * size),
            Look::Dust,
            GridPoint { x: 0.0, y: 0.0 },
        );
    }

    /// Dust runs out over the ground from under something: it rises, lands or is put down.
    pub(crate) fn dust(&mut self, at: AirPoint, radius: f64) {
        self.wave(at, 11, radius * 1.6, 0.15);
        self.clay(at, 5, (0.8, 1.8), &EARTH);
    }

    /// The ring of a new upgrade runs out from the player.
    pub(crate) fn nova(&mut self, at: AirPoint, radius: f64) {
        self.flash(at, GOLD, (0.8, 1.6, 420.0));
        self.ring(at, GOLD.1, (radius, 0.95, 520.0));
        self.ring(at, GOLD.0, (radius * 0.7, 0.7, 420.0));
        self.shards(at, 12, radius * 1.7, (0.15, GOLD));
        for step in 0..14 {
            let angle = std::f64::consts::TAU * f64::from(step) / 14.0;
            let out = radius * 2.0 * self.scatter.range(0.75, 1.0);
            let speed = [
                angle.cos() * out,
                angle.sin() * out,
                self.scatter.range(0.6, 1.6),
            ];
            let life = self.scatter.range(420.0, 700.0);
            self.push(Look::Ember(GOLD), at, speed, (0.055, 0.35, 2.4, life));
        }
    }

    /// A totem stings: a wave of resin over what it reaches.
    pub(crate) fn pulse(&mut self, at: AirPoint, radius: f64) {
        self.ring(at, RESIN.1, (radius, 0.42, 560.0));
        self.shards(at, 10, radius * 1.5, (0.13, RESIN));
        let top = AirPoint {
            height: at.height + 1.1,
            ..at
        };
        self.embers(top, 5, (0.4, 1.2), RESIN, GridPoint { x: 0.0, y: 0.0 });
    }

    /// A bolt runs through `path`: a crooked line, a flash at every raider and sparks off it.
    pub(crate) fn bolt(&mut self, path: &[AirPoint], tones: Glow) {
        let still = GridPoint { x: 0.0, y: 0.0 };
        let mut points = Vec::new();
        for (index, pair) in path.windows(2).enumerate() {
            let (from, to) = (pair[0], pair[1]);
            let long = (to.x - from.x)
                .hypot(to.y - from.y)
                .hypot(to.height - from.height);
            let bends = (long * BOLT_BENDS).ceil().max(2.0) as usize;
            for step in usize::from(index > 0)..=bends {
                let share = step as f64 / bends as f64;
                let stray = if step == 0 || step == bends {
                    0.0
                } else {
                    BOLT_STRAY
                };
                points.push(AirPoint {
                    x: from.x + (to.x - from.x) * share + self.scatter.range(-stray, stray),
                    y: from.y + (to.y - from.y) * share + self.scatter.range(-stray, stray),
                    height: from.height
                        + (to.height - from.height) * share
                        + self.scatter.range(-stray, stray),
                });
            }
        }
        for at in path.iter().skip(1) {
            self.flash(*at, tones, (0.42, 0.9, 200.0));
            self.shards(*at, 4, 1.2, (0.11, tones));
            self.embers(*at, 4, (0.8, 2.2), tones, still);
        }
        if let Some(first) = path.first() {
            self.flash(*first, tones, (0.32, 0.8, 220.0));
        }
        if self.bolts.len() < BOLTS_MAX {
            self.bolts.push(Bolt {
                points,
                tones,
                age_ms: 0.0,
                life_ms: 230.0,
            });
        }
    }

    /// Lightning comes down on `at` and runs out over the ground.
    pub(crate) fn lightning(&mut self, at: AirPoint, radius: f64) {
        let sky = AirPoint {
            x: at.x - 0.5,
            y: at.y - 0.5,
            height: at.height + SKY,
        };
        self.bolt(&[sky, at], STORM);
        self.flash(at, STORM, (0.9, 1.6, 300.0));
        self.ring(at, STORM.1, (radius, 0.7, 360.0));
        self.shards(at, 7, radius * 1.8, (0.16, STORM));
        self.clay(at, 9, (1.2, 2.6), &EARTH);
        self.wave(at, 8, radius * 1.4, 0.15);
    }

    /// A tower breathes fire from `at` along `way`, `reach` columns far.
    pub(crate) fn breath(&mut self, at: AirPoint, way: GridPoint, reach: f64) {
        self.flash(at, FIRE, (0.7, 1.2, 320.0));
        let ahead = AirPoint {
            x: at.x + way.x * reach * BREATH_LIGHT.0,
            y: at.y + way.y * reach * BREATH_LIGHT.0,
            height: at.height - BREATH_LIGHT.1,
        };
        self.flash(ahead, FIRE, (0.3, 1.0, 460.0));
        let heading = way.y.atan2(way.x);
        for index in 0..22 {
            let angle = heading + self.scatter.range(-BREATH_OPENS, BREATH_OPENS);
            let out = reach * self.scatter.range(1.2, 2.7);
            let speed = [
                angle.cos() * out,
                angle.sin() * out,
                self.scatter.range(-1.7, -0.5),
            ];
            let life = self.scatter.range(340.0, 560.0);
            let size = self.scatter.range(0.16, 0.32);
            self.push(Look::Flame, at, speed, (size, 0.0, 1.9, life * 1.25));
            if index % 2 == 0 {
                self.push(Look::Ember(FIRE), at, speed, (0.05, 0.1, 1.4, life * 1.3));
            }
        }
        self.puffs(at, 4, (0.7, 0.18), Look::Soot, way);
    }

    /// A blow landed far harder than the rest: a gold star and a spray.
    pub(crate) fn hard(&mut self, at: AirPoint) {
        self.flash(at, GOLD, (0.75, 0.9, 260.0));
        self.shards(at, 5, 1.8, (0.13, GOLD));
        self.embers(at, 6, (1.4, 3.2), GOLD, GridPoint { x: 0.0, y: 0.0 });
    }

    /// Something good is taken in: a small ring and glints that climb around the player.
    pub(crate) fn boon(&mut self, at: AirPoint, tones: Glow) {
        self.flash(at, tones, (0.8, 0.9, 320.0));
        let foot = AirPoint {
            height: at.height - 0.28,
            ..at
        };
        self.ring(foot, tones.1, (0.9, 0.8, 380.0));
        self.shards(foot, 6, 1.0, (0.11, tones));
        for step in 0..8 {
            let angle = std::f64::consts::TAU * f64::from(step) / 8.0;
            let speed = [
                angle.cos() * 0.35,
                angle.sin() * 0.35,
                self.scatter.range(0.9, 1.9),
            ];
            let life = self.scatter.range(420.0, 700.0);
            self.push(Look::Ember(tones), at, speed, (0.055, 0.1, 0.9, life));
        }
    }

    /// Experience taken in: a few glints that climb around the player.
    pub(crate) fn glint(&mut self, at: AirPoint) {
        for _ in 0..3 {
            let angle = self.scatter.angle();
            let from = AirPoint {
                x: at.x + angle.cos() * 0.22,
                y: at.y + angle.sin() * 0.22,
                height: at.height + self.scatter.range(0.0, 0.3),
            };
            let speed = [
                angle.cos() * 0.2,
                angle.sin() * 0.2,
                self.scatter.range(0.7, 1.3),
            ];
            let life = self.scatter.range(260.0, 430.0);
            self.push(Look::Ember(TEAL), from, speed, (0.045, 0.0, 0.5, life));
        }
    }

    /// Queues everything with the scene and the glows; by day the light goes with the scene.
    pub(crate) fn collect(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        let from = emissive.len();
        for ring in &self.rings {
            ring.collect(projection, emissive);
        }
        for flash in &self.flashes {
            flash.collect(projection, emissive);
        }
        for bolt in &self.bolts {
            bolt.collect(projection, emissive);
        }
        for blast in &self.blasts {
            blast.collect(projection, emissive, night);
        }
        for mote in &self.motes {
            mote.collect(projection, (draws, emissive), night);
        }
        light_by_day((draws, emissive), from, night);
    }

    fn flash(&mut self, at: AirPoint, tones: Glow, (reach, light, life_ms): (f64, f32, f64)) {
        if self.flashes.len() < FLASHES_MAX {
            let (far, lasts) = (reach * SPIKES_REACH.0, life_ms * SPIKES_REACH.1);
            let flare = Flare::new((SPIKES, tones), far, lasts, &mut self.scatter);
            self.flashes.push(Flash {
                at,
                tones,
                reach,
                light,
                flare: Some(flare),
                age_ms: 0.0,
                life_ms,
            });
        }
    }

    fn ring(&mut self, at: AirPoint, tone: u32, (radius, alpha, life_ms): (f64, f32, f64)) {
        if self.rings.len() < RINGS_MAX {
            self.rings.push(Ring {
                at,
                tone,
                alpha,
                radius,
                age_ms: 0.0,
                life_ms,
            });
        }
    }

    fn push(
        &mut self,
        look: Look,
        at: AirPoint,
        speed: [f64; 3],
        (size, weight, drag, life_ms): (f64, f64, f64, f64),
    ) {
        if self.motes.len() < MOTES_MAX {
            let seed = self.scatter.unit();
            self.motes.push(Mote {
                seed,
                look,
                at: [at.x, at.y, at.height],
                speed,
                weight,
                drag,
                floor: floor_under(at.height),
                size,
                age_ms: 0.0,
                life_ms,
            });
        }
    }

    /// A speed somewhere between `(slow, fast)`, half of it along `way` when there is one.
    fn fling(&mut self, (slow, fast): (f64, f64), way: GridPoint) -> [f64; 3] {
        let angle = self.scatter.angle();
        let speed = self.scatter.range(slow, fast);
        let aimed = way.x.hypot(way.y).min(1.0) * 0.8;
        [
            (angle.cos() * (1.0 - aimed) + way.x * aimed) * speed,
            (angle.sin() * (1.0 - aimed) + way.y * aimed) * speed,
            self.scatter.range(0.35, 1.0) * speed,
        ]
    }

    fn embers(
        &mut self,
        at: AirPoint,
        count: usize,
        speeds: (f64, f64),
        tones: Glow,
        way: GridPoint,
    ) {
        for _ in 0..count {
            let speed = self.fling(speeds, way);
            let shape = (
                self.scatter.range(0.03, 0.06),
                0.5,
                1.2,
                self.scatter.range(260.0, 620.0),
            );
            self.push(Look::Ember(tones), at, speed, shape);
        }
    }

    fn clay(&mut self, at: AirPoint, count: usize, speeds: (f64, f64), tones: &[u32]) {
        for index in 0..count {
            let mut speed = self.fling(speeds, GridPoint { x: 0.0, y: 0.0 });
            speed[2] += 1.2;
            let shape = (
                self.scatter.range(0.055, 0.12),
                1.0,
                0.4,
                self.scatter.range(520.0, 900.0),
            );
            self.push(Look::Clay(tones[index % tones.len()]), at, speed, shape);
        }
    }

    fn puffs(
        &mut self,
        at: AirPoint,
        count: usize,
        (speed, size): (f64, f64),
        look: Look,
        way: GridPoint,
    ) {
        for _ in 0..count {
            let speed = self.fling((speed * 0.4, speed), way);
            let shape = (
                size * self.scatter.range(0.75, 1.25),
                -0.05,
                2.2,
                self.scatter.range(520.0, 1050.0),
            );
            self.push(look, at, speed, shape);
        }
    }

    /// Lumps of light `size` wide that hop out of `at` all the way round, `speed` columns a second at first.
    fn shards(&mut self, at: AirPoint, count: usize, speed: f64, (size, tones): (f64, Glow)) {
        let turn = self.scatter.unit();
        for step in 0..count {
            let angle = std::f64::consts::TAU * (step as f64 + turn) / count as f64;
            let out = speed * self.scatter.range(0.75, 1.1);
            let speed = [
                angle.cos() * out,
                angle.sin() * out,
                self.scatter.range(0.9, 2.1),
            ];
            let shape = (
                size * self.scatter.range(0.75, 1.25),
                0.6,
                1.9,
                self.scatter.range(420.0, 720.0),
            );
            self.push(Look::Shard(tones), at, speed, shape);
        }
    }

    /// Lets small lumps of light fall off the line through `points`, as it goes out.
    fn crumble(&mut self, points: &[AirPoint], tones: Glow) {
        for pair in points.windows(2) {
            let share = self.scatter.unit();
            let way = |from: f64, to: f64| (to - from) * share;
            let (from, to) = (pair[0], pair[1]);
            let at = from.moved(
                way(from.x, to.x),
                way(from.y, to.y),
                way(from.height, to.height),
            );
            let speed = [
                self.scatter.range(-0.5, 0.5),
                self.scatter.range(-0.5, 0.5),
                self.scatter.range(-0.2, 0.7),
            ];
            let shape = (
                self.scatter.range(0.05, 0.085),
                0.5,
                0.6,
                self.scatter.range(320.0, 560.0),
            );
            self.push(Look::Shard(tones), at, speed, shape);
        }
    }

    /// Dark lumps that come out of a fire `radius` columns wide as it dies, and climb.
    fn plume(&mut self, at: AirPoint, count: usize, radius: f64) {
        for step in 0..count {
            let angle = self.scatter.angle();
            let out = radius * self.scatter.range(0.05, 0.42);
            let from = AirPoint {
                x: at.x + angle.cos() * out,
                y: at.y + angle.sin() * out,
                height: at.height + self.scatter.range(0.05, 0.35),
            };
            let climb = self.scatter.range(0.35, 1.15);
            let speed = [angle.cos() * out * 0.4, angle.sin() * out * 0.4, climb];
            let shape = (
                self.scatter.range(0.13, 0.24) * (0.7 + 0.3 * radius),
                -0.03,
                0.9,
                self.scatter.range(600.0, 1000.0),
            );
            self.push(Look::Soot, from, speed, shape);
            if let Some(mote) = self.motes.last_mut() {
                mote.age_ms = -PLUME_LATE * step as f64 / count as f64;
            }
        }
    }

    /// Dust that runs out over the ground all the way round, `speed` columns a second at first.
    fn wave(&mut self, at: AirPoint, count: usize, speed: f64, size: f64) {
        let turn = self.scatter.unit();
        for step in 0..count {
            let angle = std::f64::consts::TAU * (step as f64 + turn) / count as f64;
            let out = speed * self.scatter.range(0.8, 1.15);
            let speed = [
                angle.cos() * out,
                angle.sin() * out,
                self.scatter.range(0.05, 0.3),
            ];
            let shape = (
                size * self.scatter.range(0.8, 1.3),
                -0.02,
                3.2,
                self.scatter.range(480.0, 820.0),
            );
            self.push(Look::Dust, at, speed, shape);
        }
    }

    /// Lumps of flame that swell out of `at` at up to `speed` columns a second.
    fn fireball(&mut self, at: AirPoint, count: usize, speed: f64, size: f64) {
        for _ in 0..count {
            let out = self.fling((speed * 0.3, speed), GridPoint { x: 0.0, y: 0.0 });
            let shape = (
                size * self.scatter.range(0.7, 1.2),
                -0.12,
                4.0,
                self.scatter.range(380.0, 620.0),
            );
            self.push(Look::Flame, at, out, shape);
        }
    }
}

impl Mote {
    /// Moves it for `dt` seconds: pulled down or lifted, slowed by the air, bouncing where it lands.
    fn fly(&mut self, dt: f64) {
        self.speed[2] -= GRAVITY * self.weight * dt;
        let kept = (1.0 - self.drag * dt).max(0.0);
        for axis in 0..3 {
            self.speed[axis] *= kept;
            self.at[axis] += self.speed[axis] * dt;
        }
        if self.at[2] < self.floor && self.weight > 0.0 {
            self.at[2] = self.floor;
            self.speed[2] = self.speed[2].abs() * BOUNCE;
            self.speed[0] *= 0.5;
            self.speed[1] *= 0.5;
        }
    }

    fn collect(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        if self.age_ms < 0.0 {
            return;
        }
        let at = AirPoint {
            x: self.at[0],
            y: self.at[1],
            height: self.at[2],
        };
        let key = key_of(at, self.size, projection);
        let life = (self.age_ms / self.life_ms).clamp(0.0, 1.0);
        let shrink = 1.0 - life * life;
        match self.look {
            Look::Ember(tones) => {
                push_ember((key, at), self.size * shrink, tones, projection, emissive);
            }
            Look::Wake => {
                let behind = |axis: usize| self.at[axis] - self.speed[axis] * WAKE_STREAK_S;
                let tail = AirPoint {
                    x: behind(0),
                    y: behind(1),
                    height: behind(2),
                };
                let beat = self.age_ms / 1000.0 * WAKE_GLIMMER + self.life_ms;
                let size = self.size * shrink * (0.72 + 0.28 * beat.sin());
                let tones = WAKE_TONES[((life * 3.0) as usize).min(WAKE_TONES.len() - 1)];
                let line = (at.on_screen(projection), tail.on_screen(projection));
                push_streak(key, line, size, tones, projection, emissive);
            }
            Look::Clay(tone) => {
                let chunk = self.chunk(at, self.size * (1.0 - life.powi(4)));
                chunk.push(key, clay_tones(tone), projection, draws);
            }
            Look::Flame | Look::Soot => {
                let from = if self.look == Look::Flame {
                    FLAME_COLD
                } else {
                    SOOT_COLD
                };
                let cold = (from + (1.0 - from) * life * 1.35).min(1.0);
                let swell = (0.5 + 1.6 * life).min(1.0) * (1.0 - life.powi(3));
                self.chunk(at, self.size * swell).push(
                    key,
                    heat_tones(cold, night),
                    projection,
                    emissive,
                );
            }
            Look::Shard(tones) => {
                let chunk = self.chunk(at, self.size * (1.0 - life.powi(3)));
                chunk.push(key, shine_tones(tones, life), projection, emissive);
            }
            Look::Dust => {
                let swell = (0.55 + 1.8 * life).min(1.0) * (1.0 - life.powi(3));
                let tone = DUST[(self.seed * DUST.len() as f64) as usize % DUST.len()];
                self.chunk(at, self.size * swell)
                    .push(key, clay_tones(tone), projection, draws);
            }
        }
    }

    /// The lump it is when it has a body, `size` tiles wide at `at`, turned as far as its speed has taken it.
    fn chunk(&self, at: AirPoint, size: f64) -> Chunk {
        let pace = match self.look {
            Look::Flame | Look::Soot | Look::Dust => 0.12,
            _ => 1.0,
        };
        let turned = TUMBLE * pace * self.age_ms / 1000.0;
        Chunk {
            at: at.moved(0.0, 0.0, size * 0.4),
            size,
            turn: (self.seed * std::f64::consts::TAU + turned, turned * 0.7),
            seed: self.seed,
        }
    }
}

impl Flash {
    /// Whether its light is blue, as that of lightning.
    fn cold(&self) -> bool {
        let [_, red, _, blue] = self.tones.1.to_be_bytes();
        blue > red
    }

    /// The share of its light it gives now: at once, then dying out.
    fn glow(&self) -> f64 {
        let life = (self.age_ms / self.life_ms).clamp(0.0, 1.0);
        (1.0 - life).powi(2)
    }

    fn collect(&self, projection: ProjectionConfig, emissive: &mut Vec<SpriteDraw>) {
        let key = key_of(self.at, self.reach * GLOW_TALL * 4.0, projection);
        let centre = self.at.on_screen(projection);
        let share = self.glow();
        let reach = self.reach * projection.tile_width * (1.25 - 0.25 * share);
        let mut push = |quads: Vec<GlowQuad>, tone: Color| {
            push_glow(key, quads, tone, emissive);
        };
        push(
            SHAPES.spot(centre, (reach, reach * GLOW_TALL), 1.0),
            colour(self.tones.1, 0.75 * share as f32),
        );
        push(
            SHAPES.spot(centre, (reach * 0.45, reach * 0.4), 1.0),
            colour(self.tones.0, share as f32),
        );
        if let Some(flare) = &self.flare {
            flare.collect(self.at, projection, emissive);
        }
    }
}

impl Ring {
    /// The share of its radius it has run and the share of its light it keeps.
    fn spread(&self) -> (f64, f64) {
        let life = (self.age_ms / self.life_ms).clamp(0.0, 1.0);
        (1.0 - (1.0 - life).powi(3), 1.0 - life)
    }

    fn collect(&self, projection: ProjectionConfig, emissive: &mut Vec<SpriteDraw>) {
        let (run, share) = self.spread();
        let outer = self.radius * run;
        let place = |radius: f64, step: usize| {
            let angle = std::f64::consts::TAU * step as f64 / RING_POINTS as f64;
            AirPoint {
                x: self.at.x + radius * angle.cos(),
                y: self.at.y + radius * angle.sin(),
                height: self.at.height + 0.04,
            }
        };
        let point = |radius: f64, step: usize| place(radius, step).on_screen(projection);
        let crest = outer * (1.0 - RING_BAND * 0.3);
        let inner = outer * (1.0 - RING_BAND);
        let tone = colour(self.tone, self.alpha * share as f32);
        for step in 0..RING_POINTS {
            let mut quads = Vec::with_capacity(2);
            for (from, to, alphas) in [
                (inner, crest, [0.0, 1.0, 1.0, 0.0]),
                (crest, outer, [1.0, 0.0, 0.0, 1.0]),
            ] {
                quads.push(GlowQuad {
                    corners: [
                        point(from, step),
                        point(to, step),
                        point(to, step + 1),
                        point(from, step + 1),
                    ],
                    alphas,
                });
            }
            let wide = outer * std::f64::consts::TAU / RING_POINTS as f64 + outer * RING_BAND;
            let key = key_of(place(outer, step), wide, projection);
            push_glow(key, quads, tone, emissive);
        }
    }
}

impl Bolt {
    /// Queues its halo and its core, brightest at birth.
    fn collect(&self, projection: ProjectionConfig, emissive: &mut Vec<SpriteDraw>) {
        let life = (self.age_ms / self.life_ms).clamp(0.0, 1.0);
        let share = (1.0 - life).powf(0.7);
        let spots: Vec<(f64, f64)> = self
            .points
            .iter()
            .map(|point| point.on_screen(projection))
            .collect();
        let Some(front) = self.points.last() else {
            return;
        };
        let key = key_of(*front, BOLT_WIDE.0 * 2.0, projection);
        for (wide, tone, alpha) in [
            (BOLT_WIDE.0, self.tones.1, 0.7),
            (BOLT_WIDE.1 * 2.0, self.tones.1, 1.0),
            (BOLT_WIDE.1, self.tones.0, 1.0),
        ] {
            let half = wide * projection.tile_width * (0.6 + 0.4 * share);
            let quads = spots
                .windows(2)
                .flat_map(|pair| strip(pair[0], pair[1], half))
                .collect();
            let tone = colour(tone, alpha * share as f32);
            push_glow(key, quads, tone, emissive);
        }
    }
}

/// A line of light from `a` to `b`, brightest along its middle and gone `half` pixels to each side.
fn strip(a: (f64, f64), b: (f64, f64), half: f64) -> [GlowQuad; 2] {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let long = dx.hypot(dy).max(1e-6);
    let (nx, ny) = (-dy / long * half, dx / long * half);
    [1.0, -1.0].map(|side| GlowQuad {
        corners: [
            a,
            b,
            (b.0 + nx * side, b.1 + ny * side),
            (a.0 + nx * side, a.1 + ny * side),
        ],
        alphas: [1.0, 1.0, 0.0, 0.0],
    })
}

/// Queues a spark `size` tiles wide with its head and its tail at `line`, the tail thinning out to nothing.
fn push_streak(
    key: DrawKey,
    (head, tail): ((f64, f64), (f64, f64)),
    size: f64,
    (core, body): Glow,
    projection: ProjectionConfig,
    emissive: &mut Vec<SpriteDraw>,
) {
    let half = (size * projection.tile_width / 2.0).max(0.7);
    let (dx, dy) = (head.0 - tail.0, head.1 - tail.1);
    let long = dx.hypot(dy);
    let (ux, uy) = if long > 1e-6 {
        (dx / long, dy / long)
    } else {
        (1.0, 0.0)
    };
    let mut layer = |half: f64, reach: f64, tone: Color| {
        let end = (head.0 - dx * reach, head.1 - dy * reach);
        let nose = (head.0 + ux * half, head.1 + uy * half);
        let quads = [1.0, -1.0].map(|side| GlowQuad {
            corners: [
                nose,
                (head.0 - uy * half * side, head.1 + ux * half * side),
                end,
                head,
            ],
            alphas: [1.0, 1.0, 0.0, 1.0],
        });
        push_glow(key, quads.to_vec(), tone, emissive);
    };
    layer(half, 1.0, colour(body, 1.0));
    layer(half * 0.55, 0.6, colour(core, 1.0));
    let reach = half * SPARK.halo;
    let halo = SHAPES.spot(head, (reach, reach), 1.0);
    push_glow(key, halo, colour(body, SPARK.halo_tone.a), emissive);
}

/// The floor a mote let go at `height` lands on: the block under it, or far below when it is in the air.
fn floor_under(height: f64) -> f64 {
    let floor = (height + 0.01).floor();
    if height - floor < ALOFT {
        floor
    } else {
        f64::NEG_INFINITY
    }
}

/// Where something at `at` sorts in the scene: over the ground its `reach` columns towards the viewer hide.
pub(crate) fn key_of(at: AirPoint, reach: f64, projection: ProjectionConfig) -> DrawKey {
    let near = reach / 2.0;
    scene_key(
        at.x - near,
        at.y - near,
        at.height,
        ENTITY_LAYER,
        projection.tile_height,
    )
}

/// Queues a point of light `size` tiles wide with its halo, in any tone.
pub(crate) fn push_ember(
    (key, at): (DrawKey, AirPoint),
    size: f64,
    (core, body): Glow,
    projection: ProjectionConfig,
    emissive: &mut Vec<SpriteDraw>,
) {
    let centre = at.on_screen(projection);
    let radius = (size * projection.tile_width / 2.0).max(0.8);
    let reach = radius * SPARK.halo;
    let halo = SHAPES.spot(centre, (reach, reach), 1.0);
    let mut push = |quads: Vec<GlowQuad>, tone: Color| {
        push_glow(key, quads, tone, emissive);
    };
    push(halo, colour(body, SPARK.halo_tone.a));
    push(SHAPES.dot(centre, (radius, radius)), colour(body, 1.0));
    push(
        SHAPES.dot(centre, (radius * 0.55, radius * 0.55)),
        colour(core, 1.0),
    );
}

#[cfg(test)]
#[path = "fx.test.rs"]
mod tests;
