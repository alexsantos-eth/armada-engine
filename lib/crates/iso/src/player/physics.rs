use crate::player::motion::{PlayerMotionEvent, PlayerMotionType, transition_player_motion};
use crate::player::swim::{
    PLAYER_SWIM_ACCEL, PLAYER_SWIM_BRAKE, PLAYER_SWIM_EXIT_CLIMB, PlayerSwim, float_bob,
    float_settle, is_under, next_float, splashes, swim_step,
};
use crate::projection::GridPoint;
use crate::time::TICKS_PER_SECOND;
use iso_engine_core::actors::{
    BodyConfig, Gait, Lift, Moves, Pace, Walker, WalkerConfig, facing_of,
};
pub use iso_engine_core::actors::{
    Climb as PlayerClimb, FACINGS as PLAYER_FACINGS, Feedback as PlayerFeedback,
    Ground as PlayerGround, JumpPhase as PlayerJumpPhase, Obstacle as PlayerObstacle,
    RenderPosition as PlayerRenderPosition, ScreenDirections, WalkerPosition as PlayerPosition,
    column_of as get_player_column,
};
use std::ops::{Deref, DerefMut};

/// How the player walks, jumps and bumps: the engine's values, for a body that climbs ledges and swims.
pub const PLAYER: WalkerConfig = WalkerConfig {
    body: BodyConfig {
        climbs_ledges: true,
        wades: true,
        ..BodyConfig::DEFAULT
    },
    ..WalkerConfig::DEFAULT
};
/// Walking speed of the player, in columns per second of simulation.
pub const PLAYER_SPEED: f64 = PLAYER.walk_speed;
/// Maximum horizontal columns a walking player moves in one tick.
pub const PLAYER_STEP: f64 = PLAYER.walk_step();
/// Running speed of the player, in columns per second of simulation.
pub const PLAYER_RUN_SPEED: f64 = PLAYER.run_speed;
/// Half the side of the square the player's feet take on the ground.
pub const PLAYER_RADIUS: f64 = PLAYER.body.radius;
/// Most blocks the player climbs up or down from one column to the next.
pub const PLAYER_MAX_CLIMB: f64 = PLAYER.body.max_climb;
/// Blocks per tick the feet rise at take-off.
pub const PLAYER_JUMP_SPEED: f64 = PLAYER.jump.take_off_speed();
/// Blocks per tick its feet's upward speed drops each tick in the air.
pub const PLAYER_GRAVITY: f64 = PLAYER.jump.gravity();
/// Ticks a climb of one block lasts.
pub const PLAYER_CLIMB_TICKS: i32 = PLAYER.ledge.ticks;
/// Real milliseconds a climb of one block lasts.
pub const PLAYER_CLIMB_MS: f64 = (PLAYER_CLIMB_TICKS as f64 * 1000.0) / TICKS_PER_SECOND as f64;
/// Blocks per tick a flying player's feet rise at most.
pub const PLAYER_FLY_SPEED: f64 = 0.15;
/// Blocks per tick its jetpack speeds a flying player's feet up by each tick.
pub const PLAYER_FLY_THRUST: f64 = 0.04;
/// Highest a flying player's feet go above the last land it stood on.
pub const PLAYER_FLY_MAX_HEIGHT: f64 = 10.0;
/// Columns around the centre a new player's spawn is searched in.
pub const PLAYER_SPAWN_RADIUS: i32 = 32;

/// Slack, in blocks per tick, when a vertical speed is compared with the apex of a jump.
const APEX_SLACK: f64 = 1e-9;

/// Player state: a [`Walker`] of the engine, whose fields it has as its own, and the game's special moves.
#[derive(Clone, Debug)]
pub struct PlayerState {
    /// Its body, as the engine moves it.
    pub walker: Walker,
    /// Whether it wears a jetpack.
    pub jetpack: bool,
    /// Whether the gather key is held on something in reach: the player stands and strikes.
    pub gathering: bool,
    /// The swim in progress, or `None` on land and in the air.
    pub swim: Option<PlayerSwim>,
    /// What it is doing, for its poses and sounds.
    pub motion: PlayerMotionType,
    /// Times the player has gone into the water fast enough to raise a splash.
    pub splashes: i32,
    /// Blocks per tick it was sinking as it went in, which is how big that splash is.
    pub splash_impact: f64,
}

impl Deref for PlayerState {
    type Target = Walker;

    fn deref(&self) -> &Walker {
        &self.walker
    }
}

impl DerefMut for PlayerState {
    fn deref_mut(&mut self) -> &mut Walker {
        &mut self.walker
    }
}

/// The special moves of a player during a step: swimming, flying and gathering.
struct PlayerMoves<'a> {
    jetpack: bool,
    gathering: bool,
    flying: bool,
    swim: &'a mut Option<PlayerSwim>,
    motion: &'a mut PlayerMotionType,
    splashes: &'a mut i32,
    splash_impact: &'a mut f64,
}

impl PlayerMoves<'_> {
    /// Whether the jetpack pushes `walker` up in this tick.
    fn is_flying(&self, walker: &Walker) -> bool {
        self.jetpack
            && walker.jump_held
            && walker.vertical_speed.is_some_and(|speed| {
                *self.motion == PlayerMotionType::Flying || speed <= PLAYER_GRAVITY + APEX_SLACK
            })
    }

    /// What `walker` did in the tick that just ended.
    fn event_of(&self, walker: &Walker) -> PlayerMotionEvent {
        let moved = walker.x != walker.previous.x || walker.y != walker.previous.y;
        let climbing = *self.motion == PlayerMotionType::Climbing;
        if walker.climb.is_some_and(|climb| !climb.stairs) {
            return if climbing {
                PlayerMotionEvent::ClimbTick
            } else {
                PlayerMotionEvent::Climb
            };
        }
        if climbing {
            return if moved {
                PlayerMotionEvent::ClimbDoneWalking
            } else {
                PlayerMotionEvent::ClimbDoneIdle
            };
        }
        if let Some(swim) = &*self.swim {
            return if is_under(swim.depth) {
                PlayerMotionEvent::Sink
            } else {
                PlayerMotionEvent::Swim
            };
        }
        if let Some(speed) = walker.vertical_speed {
            return match (self.flying, speed > 0.0) {
                (true, _) => PlayerMotionEvent::Fly,
                (false, true) => PlayerMotionEvent::Jump,
                (false, false) => PlayerMotionEvent::Fall,
            };
        }
        if walker.is_knocked_back() {
            return PlayerMotionEvent::Bump;
        }
        let pace = match PLAYER.pace(walker) {
            _ if !moved => Pace::Still,
            Pace::Still if walker.climb.is_some() => Pace::Walking,
            pace => pace,
        };
        let landing = matches!(
            *self.motion,
            PlayerMotionType::Jumping | PlayerMotionType::Falling | PlayerMotionType::Flying
        );
        match (pace, landing) {
            (Pace::Still, true) => PlayerMotionEvent::LandIdle,
            (Pace::Walking, true) => PlayerMotionEvent::LandWalking,
            (Pace::Running, true) => PlayerMotionEvent::LandRunning,
            (Pace::Skidding, true) => PlayerMotionEvent::LandSkidding,
            (Pace::Still, false) if self.gathering => PlayerMotionEvent::Gather,
            (Pace::Still, false) => PlayerMotionEvent::Stop,
            (Pace::Walking, false) => PlayerMotionEvent::Walk,
            (Pace::Running, false) => PlayerMotionEvent::Run,
            (Pace::Skidding, false) => PlayerMotionEvent::Skid,
        }
    }
}

impl Moves for PlayerMoves<'_> {
    fn carries(&self) -> bool {
        self.swim.is_some()
    }

    fn gait(&self, walker: &Walker) -> Option<Gait> {
        self.swim.as_ref().map(|swim| Gait {
            step: swim_step(walker.running, swim.depth),
            accel: PLAYER_SWIM_ACCEL,
            brake: PLAYER_SWIM_BRAKE,
        })
    }

    fn reach(&self) -> Option<f64> {
        Some(PLAYER_SWIM_EXIT_CLIMB)
    }

    fn jumps_in_air(&self) -> bool {
        !self.jetpack
    }

    fn lift(&mut self, walker: &Walker) -> Option<Lift> {
        self.flying = self.is_flying(walker);
        self.flying.then_some(Lift {
            thrust: PLAYER_FLY_THRUST,
            speed: PLAYER_FLY_SPEED,
            max_height: PLAYER_FLY_MAX_HEIGHT,
        })
    }

    fn floats(&self) -> bool {
        true
    }

    fn float(&mut self, walker: &mut Walker, level: f64) {
        let mut swim = match *self.swim {
            Some(swim) => PlayerSwim { level, ..swim },
            None => {
                let sink = walker.vertical_speed.map_or(0.0, |speed| -speed);
                if splashes(sink) {
                    *self.splashes += 1;
                    *self.splash_impact = sink;
                }
                PlayerSwim::entering(level, (level - walker.feet()).max(0.0), sink)
            }
        };
        (swim.sink, swim.depth) = next_float(swim.sink, swim.depth);
        swim.ticks = swim.ticks.saturating_add(1);
        let moving = walker.velocity.x != 0.0 || walker.velocity.y != 0.0;
        let bob = float_bob(swim.ticks, float_settle(swim.depth), moving);
        walker.elevation = level;
        walker.height = -(swim.depth + bob);
        walker.vertical_speed = None;
        *self.swim = Some(swim);
    }

    fn let_go(&mut self) {
        *self.swim = None;
    }

    fn ticked(&mut self, walker: &Walker) {
        *self.motion = transition_player_motion(*self.motion, self.event_of(walker));
        self.flying = false;
    }
}

/// Whether the player can stand on the centre of column `(x, y)` coming from `from_elevation`.
pub fn can_stand_on<G: PlayerGround>(ground: &G, x: i32, y: i32, from_elevation: f64) -> bool {
    PLAYER.body.can_stand_on(ground, x, y, from_elevation)
}

/// Where a new player appears: the nearest column to `centre` it can stand on.
pub fn find_player_spawn<G: PlayerGround>(ground: &G, centre: GridPoint) -> PlayerPosition {
    PLAYER.body.find_spawn(ground, centre, PLAYER_SPAWN_RADIUS)
}

/// A player standing still at `at`.
pub fn create_player<G: PlayerGround>(ground: &G, at: GridPoint) -> PlayerState {
    PlayerState {
        walker: PLAYER.spawn(ground, at),
        jetpack: false,
        gathering: false,
        swim: None,
        motion: PlayerMotionType::Idle,
        splashes: 0,
        splash_impact: 0.0,
    }
}

/// Advances the player `ticks` ticks over `ground`.
pub fn step_player<G: PlayerGround>(player: &mut PlayerState, ground: &G, ticks: u32) {
    let mut moves = PlayerMoves {
        jetpack: player.jetpack,
        gathering: player.gathering,
        flying: false,
        swim: &mut player.swim,
        motion: &mut player.motion,
        splashes: &mut player.splashes,
        splash_impact: &mut player.splash_impact,
    };
    PLAYER.step(&mut player.walker, ground, &mut moves, ticks);
}

/// The way on the ground `directions` ask for.
pub fn get_walk_direction(directions: &ScreenDirections) -> GridPoint {
    directions.on_ground()
}

/// Which of [`PLAYER_FACINGS`] fits a player walking towards `walk`.
pub fn get_player_facing(walk: GridPoint) -> Option<usize> {
    facing_of(walk, PLAYER_FACINGS.len())
}

/// Puts the jetpack on or takes it off.
pub fn set_player_jetpack(player: &mut PlayerState, jetpack: bool) {
    player.jetpack = jetpack;
}

/// Sets whether the player is gathering.
pub fn set_player_gathering(player: &mut PlayerState, gathering: bool) {
    player.gathering = gathering;
    if gathering {
        player.walk = GridPoint { x: 0.0, y: 0.0 };
        player.running = false;
    }
}

/// Sets whether the player wants to run.
pub fn set_player_run(player: &mut PlayerState, running: bool) {
    player.running = running;
}

/// Whether the player is sliding on after letting go or turning back.
pub fn is_player_skidding(player: &PlayerState) -> bool {
    player.motion == PlayerMotionType::Skidding
}

/// Asks the player to jump.
pub fn jump_player(player: &mut PlayerState) {
    PLAYER.jump(player);
}

/// Sets whether the jump key is held.
pub fn set_player_jump_held(player: &mut PlayerState, held: bool) {
    player.jump_held = held;
}

/// Forgets the jump that was asked for.
pub fn cancel_player_jump(player: &mut PlayerState) {
    player.cancel_jump();
}

/// The part of a jump the player is in, for its poses.
pub fn get_player_jump_phase(player: &PlayerState) -> PlayerJumpPhase {
    if player.swim.is_some() {
        return PlayerJumpPhase::Ground;
    }
    let flying = player.motion == PlayerMotionType::Flying;
    if flying && player.climb.is_none() && player.vertical_speed.is_some() {
        return PlayerJumpPhase::Apex;
    }
    player.jump_phase(&PLAYER.jump)
}

/// How far into a climb over a ledge the player is, for the climbing poses.
pub fn get_player_climb_progress(player: &PlayerState, alpha: f64) -> Option<f64> {
    player.ledge_progress(alpha)
}

/// Where to draw the player `alpha` of the way from the previous tick to this one.
pub fn get_player_render_position(player: &PlayerState, alpha: f64) -> PlayerRenderPosition {
    player.render_position(alpha)
}

/// Share of its rise a climb's feet have risen at `progress` (0–1).
pub fn get_climb_rise(progress: f64) -> f64 {
    PLAYER.ledge.rise(progress)
}

/// Share of the way over the edge a climb has gone at `progress` (0–1).
pub fn get_climb_advance(progress: f64) -> f64 {
    PLAYER.ledge.advance(progress)
}

/// Share of its rise a flight of stairs has taken at `progress` (0–1): one tread at a time.
pub fn get_stairs_rise(progress: f64) -> f64 {
    PLAYER.stairs.rise(progress)
}

/// Blocks the body is over the tread under its feet at `progress` (0–1) of a flight.
pub fn get_stairs_hop(progress: f64) -> f64 {
    PLAYER.stairs.hop_at(progress)
}

#[cfg(test)]
#[path = "physics.test.rs"]
mod tests;
