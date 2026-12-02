//! The space session: the domain state, the picture and the controls, advanced one frame at a
//! time until the player lands.

use iso::space::{PlanetId, SpaceEvent, SpaceState, SystemId, world_seed_for};

use super::input::SpaceInput;
use super::view::SpaceView;

/// Why a session ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpaceExit {
    /// The ship landed: the world to open is generated from `world_seed`.
    Land { world_seed: u64 },
}

/// The action the HUD offers.
#[allow(dead_code, reason = "the clay HUD of the next phase reads it")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Prompt {
    Land,
    Jump,
}

/// What the HUD shows: the hook the clay HUD draws from.
#[allow(dead_code, reason = "the clay HUD of the next phase reads it")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SpaceHud {
    pub(crate) hull: u8,
    pub(crate) max_hull: u8,
    pub(crate) prompt: Option<Prompt>,
    pub(crate) system_name: String,
}

/// The name a system goes by until the galaxy names them: its number, from 1.
#[allow(dead_code, reason = "the clay HUD of the next phase reads it")]
pub(crate) fn system_name(id: SystemId) -> String {
    format!("Sistema {}", id.0 + 1)
}

/// The exit a step's `events` ask for: landing on a planet opens that planet's world.
pub(crate) fn exit_for(events: &[SpaceEvent], game_seed: u64) -> Option<SpaceExit> {
    events.iter().find_map(|event| match event {
        SpaceEvent::Land(planet) => Some(land_on(*planet, game_seed)),
        _ => None,
    })
}

fn land_on(planet: PlanetId, game_seed: u64) -> SpaceExit {
    SpaceExit::Land {
        world_seed: world_seed_for(planet, game_seed),
    }
}

/// A flight through the galaxy of the game's seed.
pub(crate) struct SpaceSession {
    state: SpaceState,
    view: SpaceView,
    input: SpaceInput,
    game_seed: u64,
}

impl SpaceSession {
    /// Loads the meshes and starts the flight at the home system's spawn; the galaxy and the
    /// worlds landed on come from `game_seed`.
    pub(crate) async fn load(game_seed: u64) -> Result<Self, String> {
        let state = SpaceState::new(game_seed);
        let view = SpaceView::load(game_seed, &state.ship.pose).await?;
        Ok(Self {
            state,
            view,
            input: SpaceInput::new(),
            game_seed,
        })
    }

    /// Advances the flight by one frame of `frame_ms` milliseconds; `Some` when it is over.
    pub(crate) fn update(&mut self, frame_ms: f64) -> Option<SpaceExit> {
        let dt = (frame_ms / 1000.0) as f32;
        let controls = self.input.poll();
        let events = self.state.step(controls.ship, controls.action, dt);
        self.view.update(&self.state, &events, dt);
        exit_for(&events, self.game_seed)
    }

    /// Paints the frame.
    pub(crate) fn draw(&self) {
        self.view.draw(&self.state);
        self.input.draw();
    }

    /// What the HUD shows now.
    #[allow(dead_code, reason = "the clay HUD of the next phase reads it")]
    pub(crate) fn hud_state(&self) -> SpaceHud {
        let prompt = if self.state.approached().is_some() {
            Some(Prompt::Land)
        } else if self.state.near_gate() {
            Some(Prompt::Jump)
        } else {
            None
        };
        SpaceHud {
            hull: self.state.ship.hull,
            max_hull: iso::space::MAX_HULL,
            prompt,
            system_name: system_name(self.state.system_id()),
        }
    }
}

#[cfg(test)]
#[path = "session.test.rs"]
mod tests;
