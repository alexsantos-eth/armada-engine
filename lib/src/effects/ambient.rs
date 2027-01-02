use iso::lighting::BakePhase;
use iso::projection::ProjectionConfig;
use iso::scene_order::DrawKey;
use iso::terrain::TerrainMaterial;
use iso_engine::particles::{
    AirPoint, Births, Flight, Mote, Scatter, Swarm, cube_draw, push_glow, tone,
};

use crate::assets::sprites::{SpriteDraw, scene_key};
use crate::effects::flame::SHAPES;
use crate::game::config::{ENTITY_LAYER, WIND};

/// Columns from the camera the particles spawn in.
const SPAWN_RADIUS: f64 = 15.0;
/// How far past the spawn disc a particle may stray before it is dropped.
const DESPAWN_RADIUS: f64 = SPAWN_RADIUS + 5.0;
/// Every particle alive at once, across all kinds.
pub const MAX_PARTICLES: usize = 200;
/// Motes of pollen per second under a bright sky.
const POLLEN_RATE: f64 = 12.0;
/// Fireflies per second on a dark night; a few more modest ones at dusk.
const FIREFLY_RATE: f64 = 14.0;
/// Fireflies per second at dusk, when they are just waking up.
const SUNSET_FIREFLY_RATE: f64 = 4.0;
/// Blocks above the ground pollen and fireflies hover in.
const MIN_AIR: f64 = 0.5;
/// Blocks above the ground pollen and fireflies hover in.
const MAX_AIR: f64 = 2.4;
/// Blocks per second pollen sink.
const POLLEN_FALL: f64 = 0.045;
/// How much the wind pushes a particle, per point of the column's wind strength.
const WIND_PUSH: f64 = 0.055;
/// How far a firefly wanders from its spot, in columns per second.
const FIREFLY_WANDER: f64 = 0.30;
/// How a mote of pollen slues side to side as it drifts.
const POLLEN_FLIGHT: Flight = Flight {
    waver: (0.06, 0.06),
    waver_ms: 700.0,
    ..Flight::DEFAULT
};
/// The same for a snowflake, which slues twice as hard one way.
const SNOW_FLIGHT: Flight = Flight {
    waver: (0.12, 0.06),
    waver_ms: 700.0,
    ..Flight::DEFAULT
};
/// Milliseconds a particle takes to appear and to go.
const EDGE_MS: f64 = 700.0;
/// How wide a snowflake is, in tiles, and its tones, lit top first.
const SNOW_SIZE: f64 = 0.026;
const SNOW_TONES: [u32; 3] = [0xffffff, 0xe6eef7, 0xcdd9e6];
/// Snowflakes per second over a snowy biome, in any weather of the day.
const SNOW_RATE: f64 = 22.0;
/// Blocks per second a snowflake falls.
const SNOW_FALL: f64 = 0.55;
/// Lowest a snowflake starts above the ground, in blocks.
const SNOW_MIN_AIR: f64 = 0.6;
/// Highest a snowflake starts above the ground, in blocks.
const SNOW_MAX_AIR: f64 = 3.2;
/// Longest a snowflake lives, in milliseconds.
const SNOW_LIFE_MS: f64 = 6000.0;
/// How much more the wind pushes a flake than a mote of pollen.
const SNOW_WIND: f64 = 1.5;
/// Alpha of a snowflake at mid-life.
const SNOW_ALPHA: f64 = 0.92;
/// Radii of a mote's sunlit haze, of its speck and of the arms of its glint, as shares of a tile's width.
const POLLEN_HAZE: f64 = 0.06;
const POLLEN_SPECK: f64 = 0.011;
const POLLEN_GLINT: f64 = 0.045;
const POLLEN_HAZE_TONE: u32 = 0xfff0b0;
const POLLEN_SPECK_TONE: u32 = 0xfffbe8;
/// Alpha of a pollen mote at mid-life.
const POLLEN_ALPHA: f64 = 0.85;

/// How bright a firefly is at dusk next to one in the dark.
const FIREFLY_DUSK: f32 = 0.4;
/// Radii of a firefly's halo and of its bright pinpoint, as shares of a tile's width.
const FIREFLY_HALO: f64 = 0.11;
const FIREFLY_CORE: f64 = 0.022;
/// The tones of the halo and of the pinpoint, `0xRRGGBB`.
const FIREFLY_HALO_TONE: u32 = 0xc9ff5c;
const FIREFLY_CORE_TONE: u32 = 0xfdffd0;

/// The kinds of ambient particle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AmbientKind {
    /// A mote of pollen or dust, kicked up into the sunlight; bright days only.
    Pollen,
    /// A firefly, blinking its way through a dark night over the grass.
    Firefly,
    /// A snowflake falling over a snowy biome, by day and by night.
    Snow,
}

/// What the world looks like where the particles may appear, borrowed for one frame.
pub struct SpawnEnv<'a> {
    /// Column east of the camera's look-at point, fractional.
    pub center_x: f64,
    /// Column south of the camera's look-at point, fractional.
    pub center_y: f64,
    /// The phase the world is in right now.
    pub phase: BakePhase,
    /// Real milliseconds since the world did, for gusts.
    pub time_ms: f64,
    /// The ground of the column in blocks, if the chunk was generated.
    pub height_at: &'a dyn Fn(i32, i32) -> Option<f64>,
    /// The surface of the column, if the chunk was generated.
    pub surface_at: &'a dyn Fn(i32, i32) -> Option<TerrainMaterial>,
    /// The wind strength over the column; `1.0` when nothing says otherwise.
    pub wind_at: &'a dyn Fn(i32, i32) -> f64,
    /// Whether snow falls over the column: its biome is a snowy one.
    pub snowy_at: &'a dyn Fn(i32, i32) -> bool,
}

/// The swarm and its spawn scatter. View state: real time, never ticks, never saved.
#[derive(Clone, Debug)]
pub struct AmbientParticles {
    particles: Swarm<AmbientKind>,
    scatter: Scatter,
    pollen: Births,
    fireflies: Births,
    snow: Births,
}

impl Default for AmbientParticles {
    fn default() -> Self {
        Self::new(0x9E37_79B9_7F4A_7C15)
    }
}

impl AmbientParticles {
    pub fn new(seed: u64) -> Self {
        Self {
            particles: Swarm::new(MAX_PARTICLES),
            scatter: Scatter::new(seed),
            pollen: Births::default(),
            fireflies: Births::default(),
            snow: Births::default(),
        }
    }

    /// How many particles are in the air, for the tests and the heads-up display.
    pub fn live(&self) -> usize {
        self.particles.len()
    }

    /// Ages every particle by `elapsed_ms` of real time, spawns whatever the phase and the ground allow.
    pub fn update(&mut self, elapsed_ms: f64, env: &SpawnEnv) {
        let center = (env.center_x, env.center_y);
        self.particles.advance(elapsed_ms, drift);
        self.particles
            .retain(|p| far(p.at.x, p.at.y, center.0, center.1) < DESPAWN_RADIUS);
        self.spawn(elapsed_ms.max(0.0) / 1000.0, env);
    }

    /// Queues every particle as a chunky voxel in the scene's depth order; the fireflies.
    pub fn collect(
        &self,
        projection: ProjectionConfig,
        (draws, emissive): (&mut Vec<SpriteDraw>, &mut Vec<SpriteDraw>),
        night: f32,
    ) {
        for particle in &self.particles {
            match particle.kind {
                AmbientKind::Firefly => collect_firefly(particle, projection, emissive, night),
                AmbientKind::Pollen => collect_pollen(particle, projection, draws),
                AmbientKind::Snow => draws.push(snowflake(particle, projection)),
            }
        }
    }

    /// Rolls the spawn accumulators forward and spends whatever reached a whole spawn.
    fn spawn(&mut self, dt: f64, env: &SpawnEnv) {
        if dt <= 0.0 {
            return;
        }
        let bright = matches!(
            env.phase,
            BakePhase::Dawn
                | BakePhase::Morning
                | BakePhase::Day
                | BakePhase::Afternoon
                | BakePhase::Sunset
        );
        self.pollen.owe(if bright { POLLEN_RATE * dt } else { 0.0 });
        self.fireflies.owe(match env.phase {
            BakePhase::Night => FIREFLY_RATE * dt,
            BakePhase::Sunset | BakePhase::Dusk => SUNSET_FIREFLY_RATE * dt,
            _ => 0.0,
        });
        self.snow.owe(SNOW_RATE * dt);
        if self.snow.take() {
            self.spawn_one(AmbientKind::Snow, env);
        }
        if self.pollen.take() {
            self.spawn_one(AmbientKind::Pollen, env);
        }
        if self.fireflies.take() {
            self.spawn_one(AmbientKind::Firefly, env);
        }
    }

    /// Attempts one spawn of `kind` somewhere in the disc around the centre.
    fn spawn_one(&mut self, kind: AmbientKind, env: &SpawnEnv) {
        if self.particles.is_full() {
            return;
        }
        let (x, y) = self
            .scatter
            .in_disc((env.center_x, env.center_y), SPAWN_RADIUS);
        let column = (col(x), col(y));
        let Some(ground) = (env.height_at)(column.0, column.1) else {
            return;
        };
        let Some(surface) = (env.surface_at)(column.0, column.1) else {
            return;
        };
        let lives_here = match kind {
            AmbientKind::Pollen => !matches!(surface, TerrainMaterial::Water),
            AmbientKind::Snow => (env.snowy_at)(column.0, column.1),
            AmbientKind::Firefly => {
                matches!(surface, TerrainMaterial::Grass | TerrainMaterial::Ground)
            }
        };
        if !lives_here {
            return;
        }
        let strength = (env.wind_at)(column.0, column.1);
        let push = WIND.push_at(env.time_ms, strength * WIND_PUSH);
        let chance = &mut self.scatter;
        let hover = MAX_AIR - MIN_AIR;
        let (above, phase, speed, life_ms) = match kind {
            AmbientKind::Pollen => {
                let above = MIN_AIR + chance.unit() * hover;
                let speed = [push.0, push.1, -POLLEN_FALL];
                (above, chance.unit(), speed, chance.range(6000.0, 9000.0))
            }
            AmbientKind::Snow => {
                let above = chance.range(SNOW_MIN_AIR, SNOW_MAX_AIR);
                let speed = [push.0 * SNOW_WIND, push.1 * SNOW_WIND, -SNOW_FALL];
                let life_ms = ((above - 0.1) / SNOW_FALL * 1000.0).min(SNOW_LIFE_MS);
                (above, chance.unit(), speed, life_ms)
            }
            AmbientKind::Firefly => {
                let above = MIN_AIR + chance.unit() * hover;
                (above, chance.unit(), [0.0; 3], chance.range(5000.0, 8000.0))
            }
        };
        self.particles.throw(Mote {
            kind,
            at: AirPoint {
                x,
                y,
                height: ground + above,
            },
            speed,
            age_ms: 0.0,
            life_ms,
            phase,
        });
    }
}

/// Moves one particle for `seconds`: sinking and wavering, or wandering for a firefly.
fn drift(particle: &mut Mote<AmbientKind>, seconds: f64) {
    match particle.kind {
        AmbientKind::Pollen => particle.fly(&POLLEN_FLIGHT, seconds),
        AmbientKind::Snow => particle.fly(&SNOW_FLIGHT, seconds),
        AmbientKind::Firefly => {
            let wander_x = (particle.age_ms / 700.0 + particle.phase * std::f64::consts::TAU).sin();
            let wander_y = (particle.age_ms / 880.0 + particle.phase * 4.1).cos();
            particle.at.x += FIREFLY_WANDER * wander_x * seconds;
            particle.at.y += FIREFLY_WANDER * wander_y * seconds;
        }
    }
}

/// The vertical flutter a particle scribes around its integrated height, in blocks.
fn bob(particle: &Mote<AmbientKind>) -> f64 {
    let wave = std::f64::consts::TAU;
    match particle.kind {
        AmbientKind::Pollen => 0.06 * (particle.age_ms / 640.0 + particle.phase * wave).sin(),
        AmbientKind::Firefly => 0.16 * (particle.age_ms / 780.0 + particle.phase * wave).sin(),
        AmbientKind::Snow => 0.03 * (particle.age_ms / 500.0 + particle.phase * wave).sin(),
    }
}

/// The blink of a firefly across its life, in `[0.1, 1]`.
pub(crate) fn firefly_pulse(age_ms: f64, phase: f64) -> f64 {
    0.55 + 0.45 * (age_ms / 260.0 + phase * std::f64::consts::TAU).sin()
}

/// The straight-line distance two points span, in columns.
fn far(x0: f64, y0: f64, x1: f64, y1: f64) -> f64 {
    (x1 - x0).hypot(y1 - y0)
}

/// The column a fractional coordinate falls in.
fn col(f: f64) -> i32 {
    f.floor() as i32
}

/// Where a particle is drawn, with its flutter, and where it sorts in the scene.
fn place(particle: &Mote<AmbientKind>, projection: ProjectionConfig) -> (AirPoint, DrawKey) {
    let middle = particle.at.moved(0.5, 0.5, 0.0);
    let key = scene_key(
        middle.x,
        middle.y,
        middle.height,
        ENTITY_LAYER,
        projection.tile_height,
    );
    (middle.moved(0.0, 0.0, bob(particle)), key)
}

/// A snowflake as a little cloud.
fn snowflake(particle: &Mote<AmbientKind>, projection: ProjectionConfig) -> SpriteDraw {
    let (at, key) = place(particle, projection);
    let alpha = (particle.fade(EDGE_MS) * SNOW_ALPHA) as f32;
    let tones = SNOW_TONES.map(|face| tone(face, alpha));
    cube_draw(key, (at, SNOW_SIZE), tones, projection).cloud()
}

/// One firefly as a pale-green halo round a bright pinpoint, blinking; it is a little dimmer at dusk.
fn collect_firefly(
    particle: &Mote<AmbientKind>,
    projection: ProjectionConfig,
    emissive: &mut Vec<SpriteDraw>,
    night: f32,
) {
    let (at, key) = place(particle, projection);
    let at = at.on_screen(projection);
    let level = (particle.fade(EDGE_MS) * firefly_pulse(particle.age_ms, particle.phase)) as f32
        * (FIREFLY_DUSK + (1.0 - FIREFLY_DUSK) * night.clamp(0.0, 1.0));
    let halo = projection.tile_width * FIREFLY_HALO;
    let core = projection.tile_width * FIREFLY_CORE;
    let halo = SHAPES.spot(at, (halo, halo), level * 0.55);
    push_glow(key, halo, tone(FIREFLY_HALO_TONE, 1.0), emissive);
    let core = SHAPES.spot(at, (core, core), level.min(1.0));
    push_glow(key, core, tone(FIREFLY_CORE_TONE, 1.0), emissive);
}

/// One mote of pollen catching the sun: a warm haze round a bright speck that twinkles, flaring now.
fn collect_pollen(
    particle: &Mote<AmbientKind>,
    projection: ProjectionConfig,
    draws: &mut Vec<SpriteDraw>,
) {
    let (at, key) = place(particle, projection);
    let at = at.on_screen(projection);
    let level = (particle.fade(EDGE_MS) * POLLEN_ALPHA) as f32;
    let twinkle = 0.5 + 0.5 * (particle.age_ms / 210.0 + particle.phase * 37.0).sin();
    let haze = projection.tile_width * POLLEN_HAZE;
    let speck = projection.tile_width * POLLEN_SPECK;
    draws.push(SpriteDraw::glow(
        key,
        SHAPES.spot(at, (haze, haze), level * 0.35),
        tone(POLLEN_HAZE_TONE, 1.0),
    ));
    draws.push(SpriteDraw::glow(
        key,
        SHAPES.dot(at, (speck, speck)),
        tone(POLLEN_SPECK_TONE, level * (0.6 + 0.4 * twinkle as f32)),
    ));
    let flare = ((twinkle - 0.75) / 0.25).max(0.0);
    if flare > 0.0 {
        let reach = projection.tile_width * POLLEN_GLINT * flare;
        draws.push(SpriteDraw::glow(
            key,
            SHAPES.star(at, reach, particle.phase * 3.0),
            tone(POLLEN_SPECK_TONE, level * flare as f32),
        ));
    }
}

#[cfg(test)]
#[path = "ambient.test.rs"]
mod tests;
