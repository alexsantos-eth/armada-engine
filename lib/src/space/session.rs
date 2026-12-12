//! The space session: the domain state, the picture and the controls, advanced one frame at a
//! time until the player lands.

use crate::ui::{ClaySkin, SpaceLayout, UiSpace, draw_clay_stick, draw_space_hud, space_layout};
use iso::space::{PlanetId, SpaceEvent, SpaceState, SystemId, world_seed_for};

use super::input::{SpaceInput, button_held};
use super::view::SpaceView;
use iso::space::ShipInput;
use iso::testbed::ReportSpace;

/// Why a session ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SpaceExit {
    /// The ship landed: the world to open is generated from `world_seed`.
    Land { world_seed: u64 },
}

/// The action the HUD offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Prompt {
    Land,
    Jump,
}

impl Prompt {
    /// The text key of the verb on the action button.
    pub(crate) const fn label_key(self) -> &'static str {
        match self {
            Self::Land => "space.land",
            Self::Jump => "space.jump",
        }
    }
}

/// What the HUD shows, before it is turned into the kit's frame.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SpaceHud {
    pub(crate) hull: u8,
    pub(crate) max_hull: u8,
    pub(crate) prompt: Option<Prompt>,
    pub(crate) system_name: String,
}

/// The name a system goes by until the galaxy names them: its number, from 1.
pub(crate) fn system_name(id: SystemId) -> String {
    iso::i18n::tr_with("space.system", &[("number", &(id.0 + 1).to_string())])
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
    skin: Option<ClaySkin>,
    /// Time since the flight began, for the HUD's idle motion.
    clock_ms: f64,
}

impl SpaceSession {
    /// Loads the meshes and starts the flight at the home system's spawn; the galaxy and the
    /// worlds landed on come from `game_seed`.
    pub(crate) async fn load(game_seed: u64) -> Result<Self, String> {
        let state = SpaceState::new(game_seed);
        let view = SpaceView::load(game_seed, &state.ship.pose).await?;
        let skin = ClaySkin::load(crate::game::client_path, std::iter::empty()).await;
        Ok(Self {
            state,
            view,
            input: SpaceInput::new(),
            game_seed,
            skin,
            clock_ms: 0.0,
        })
    }

    /// Makes the controls those of a phone (`true`) or a desktop (`false`): scripted runs.
    pub(crate) fn set_touch(&mut self, touch: bool) {
        self.input = SpaceInput::with_touch(touch);
    }

    /// Runs `stage` on the state and puts the camera straight behind the ship it leaves.
    pub(crate) fn stage(&mut self, stage: impl FnOnce(&mut SpaceState)) {
        stage(&mut self.state);
        self.view.snap(&self.state);
    }

    /// Advances the flight by one frame of `frame_ms` milliseconds; `Some` when it is over.
    pub(crate) fn update(&mut self, frame_ms: f64) -> Option<SpaceExit> {
        let layout = self.layout();
        let controls = self
            .input
            .poll(layout.as_ref().filter(|_| self.ui().verb.is_some()));
        self.update_with(frame_ms, controls.ship, controls.action)
    }

    /// Advances the flight by one frame of `frame_ms` milliseconds with the given steering and
    /// action, instead of reading them: scripted runs.
    pub(crate) fn update_with(
        &mut self,
        frame_ms: f64,
        ship: ShipInput,
        action: bool,
    ) -> Option<SpaceExit> {
        let dt = (frame_ms / 1000.0) as f32;
        self.clock_ms += frame_ms;
        let events = self.state.step(ship, action, dt);
        self.view.update(&self.state, &events, dt);
        exit_for(&events, self.game_seed)
    }

    /// Paints the frame.
    pub(crate) fn draw(&self) {
        self.view.draw(&self.state);
        let Some(skin) = &self.skin else {
            self.input.draw();
            return;
        };
        let ui = self.ui();
        let layout = space_layout(skin, &ui);
        let held = ui.verb.is_some() && button_held(&layout);
        draw_space_hud(skin, &ui, &layout, self.clock_ms, held);
        if self.input.touch_visible() {
            draw_clay_stick(skin, &self.input.stick_view(), None, self.clock_ms);
        }
    }

    /// What the HUD shows now.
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

    /// Where the flight stands, for a scripted run's report.
    pub(crate) fn report(&self) -> ReportSpace {
        let hud = self.hud_state();
        ReportSpace {
            system: self.state.system_id().0,
            ship: self.state.ship.pose.position.to_array(),
            hull: hud.hull,
            prompt: hud.prompt.map(|prompt| iso::i18n::tr(prompt.label_key())),
            time: self.state.time,
        }
    }

    /// The kit's frame of the HUD.
    fn ui(&self) -> UiSpace {
        let hud = self.hud_state();
        UiSpace {
            hull: hud.hull,
            max_hull: hud.max_hull,
            verb: hud.prompt.map(|prompt| iso::i18n::tr(prompt.label_key())),
            system_name: hud.system_name,
            touch: self.input.touch_visible(),
        }
    }

    /// Where the HUD puts its pieces on this screen, when the kit is loaded.
    fn layout(&self) -> Option<SpaceLayout> {
        self.skin
            .as_ref()
            .map(|skin| space_layout(skin, &self.ui()))
    }
}

#[cfg(test)]
#[path = "session.test.rs"]
mod tests;
