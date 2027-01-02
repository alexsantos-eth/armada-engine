use iso_engine_core::testbed as engine;

use crate::lighting::BakePhase;
use crate::services::NormalizedInput;
use crate::space::ShipInput;
use crate::testbed::scene::{
    ArmadaScenes, SceneAct, SceneClock, SceneEdit, SceneMinimap, ScenePack, SceneRaid, SceneTrade,
};

/// What one scripted frame does, sorted by who carries it out in the client.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScriptFrame {
    /// The input the player is given this frame.
    pub input: NormalizedInput,
    /// The phase the light is pinned to, when a step changed it.
    pub phase: Option<BakePhase>,
    /// The cell the player is put on, when a step moved it.
    pub teleport: Option<[i32; 2]>,
    /// The edits this frame makes to the world, in order.
    pub edits: Vec<SceneEdit>,
    /// What the player does at a merchant's shop this frame, in order.
    pub trade: Vec<SceneTrade>,
    /// What the player does with the mobile inventory panel this frame, in order.
    pub pack: Vec<ScenePack>,
    /// What the run does with the raids this frame, in order.
    pub raid: Vec<SceneRaid>,
    /// What the player does with the minimap this frame, in order.
    pub minimap: Vec<SceneMinimap>,
    /// What the player does with the day dial this frame, in order.
    pub clock: Vec<SceneClock>,
    /// The steering held this frame of a flight.
    pub ship: ShipInput,
    /// Whether the action button is pressed this frame of a flight.
    pub land: bool,
    /// The shots written after this frame is drawn.
    pub shots: Vec<String>,
    /// Whether the run is over: every step was taken, or the frame budget ran out.
    pub done: bool,
}

impl ScriptFrame {
    /// Puts one of the game's own steps where the client looks for it.
    fn take(&mut self, act: SceneAct) {
        match act {
            SceneAct::Jetpack => self.input.jetpack_pressed = true,
            SceneAct::Gather { .. } => self.input.gather_held = true,
            SceneAct::Trade(step) => self.trade.push(step),
            SceneAct::Pack(step) => self.pack.push(step),
            SceneAct::Raid(step) => self.raid.push(step),
            SceneAct::Minimap(step) => self.minimap.push(step),
            SceneAct::Clock(step) => self.clock.push(step),
            SceneAct::Fly(fly) => {
                self.ship = ShipInput {
                    yaw: fly.yaw,
                    pitch: fly.pitch,
                    boost: fly.boost,
                };
            }
            SceneAct::Land => self.land = true,
        }
    }
}

impl From<engine::ScriptFrame<ArmadaScenes>> for ScriptFrame {
    fn from(given: engine::ScriptFrame<ArmadaScenes>) -> Self {
        let mut frame = Self {
            input: NormalizedInput {
                walk: given.input.walk,
                run: given.input.run,
                jump_pressed: given.input.jump,
                jump_held: given.input.jump,
                ..NormalizedInput::default()
            },
            phase: given.phase.map(super::ScenePhase::bake),
            teleport: given.teleport,
            edits: given.edits,
            shots: given.shots,
            done: given.done,
            ..Self::default()
        };
        for act in given.actions {
            frame.take(act);
        }
        frame
    }
}

#[cfg(test)]
#[path = "script.test.rs"]
mod tests;
