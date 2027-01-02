use iso::player::{PLAYER_RUN_SPEED, PLAYER_SPEED};
use iso_engine::touch::{StickConfig, TouchConfig, TouchControls};

/// The engine's stick, at the speeds of the player.
pub(crate) const TOUCH: TouchConfig = TouchConfig {
    stick: StickConfig {
        walk_speed: PLAYER_SPEED,
        run_speed: PLAYER_RUN_SPEED,
        ..StickConfig::DEFAULT
    },
    ..TouchConfig::DEFAULT
};

/// The touch controls, `visible` from the start on a device made for fingers.
pub(crate) fn touch_controls(visible: bool) -> TouchControls {
    TouchControls::with_config(visible, TOUCH)
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
