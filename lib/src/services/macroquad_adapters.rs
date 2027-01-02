use iso::player::physics::get_walk_direction;
use iso::services::{
    AmbientLoop, AudioService, Footing, InputService, NormalizedInput, SoundEvent, SoundLoop,
    UiEvent, UiService,
};
use iso_engine::audio::{AudioConfig, Mixer, SoundFiles};
use iso_engine::input::read_touches;
use iso_engine::touch::{TouchControls, add_walks};
use macroquad::prelude::*;

use crate::controls::{self, Action};

/// Input service backed by the mapped controls and, on touch devices, the virtual controls.
pub struct MacroquadInput<'a> {
    pub touch: &'a mut TouchControls,
    /// Whether the HUD's action button was held last frame.
    pub action_held: bool,
}

impl InputService for MacroquadInput<'_> {
    fn poll(&mut self) -> NormalizedInput {
        let frame = self.touch.update(
            screen_width(),
            screen_height(),
            &read_touches(),
            get_time() * 1000.0,
        );
        let keyboard = get_walk_direction(&controls::directions());
        NormalizedInput {
            walk: add_walks(keyboard, frame.walk),
            jump_pressed: controls::pressed(Action::Jump) || frame.tapped,
            jump_held: controls::down(Action::Jump) || frame.tap_held,
            run: controls::down(Action::Run) || frame.run,
            jetpack_pressed: controls::pressed(Action::Jetpack),
            gather_held: controls::down(Action::Gather) || self.action_held || frame.resting,
        }
    }
}

/// Sounds the client bundles, as one statically-generated WAV per semantic name.
const SOUND_FILES: [(SoundEvent, &str); 48] = [
    (SoundEvent::Jump, "jump.wav"),
    (SoundEvent::AirJump, "air-jump.wav"),
    (SoundEvent::Land, "land.wav"),
    (SoundEvent::Skid, "skid.wav"),
    (SoundEvent::Climb, "climb.wav"),
    (SoundEvent::HarvestHit, "harvest-hit.wav"),
    (SoundEvent::HarvestFell, "harvest-fell.wav"),
    (SoundEvent::ItemDrop, "item-drop.wav"),
    (SoundEvent::ItemCollect, "item-collect.wav"),
    (SoundEvent::InventoryOpen, "inventory-open.wav"),
    (SoundEvent::InventoryClose, "inventory-close.wav"),
    (SoundEvent::RabbitHop, "rabbit-hop.wav"),
    (SoundEvent::CrabStep, "crab-step.wav"),
    (SoundEvent::BirdCall(0), "bird-call-1.wav"),
    (SoundEvent::BirdCall(1), "bird-call-2.wav"),
    (SoundEvent::BirdCall(2), "bird-call-3.wav"),
    (SoundEvent::CricketCall, "crickets.wav"),
    (SoundEvent::Bump, "bump.wav"),
    (SoundEvent::InventoryFull, "inventory-full.wav"),
    (SoundEvent::JetpackOn, "jetpack-on.wav"),
    (SoundEvent::JetpackOff, "jetpack-off.wav"),
    (SoundEvent::Save, "save.wav"),
    (SoundEvent::ShopBuy, "shop-buy.wav"),
    (SoundEvent::ShopSell, "shop-sell.wav"),
    (SoundEvent::Throw, "throw.wav"),
    (SoundEvent::DartShot, "dart-shot.wav"),
    (SoundEvent::BoulderShot, "boulder-shot.wav"),
    (SoundEvent::BoulderBurst, "boulder-burst.wav"),
    (SoundEvent::WispLeap, "wisp-leap.wav"),
    (SoundEvent::WispStrike, "wisp-strike.wav"),
    (SoundEvent::RaiderBurst, "raider-burst.wav"),
    (SoundEvent::TowerReady, "tower-ready.wav"),
    (SoundEvent::Nova, "nova.wav"),
    (SoundEvent::FlameBreath, "flame-breath.wav"),
    (SoundEvent::Bolt, "bolt.wav"),
    (SoundEvent::Boon, "boon.wav"),
    (SoundEvent::RaiderHit, "raider-hit.wav"),
    (SoundEvent::RaiderFall, "raider-fall.wav"),
    (SoundEvent::SparkCollect, "spark-collect.wav"),
    (SoundEvent::PlayerHurt, "player-hurt.wav"),
    (SoundEvent::PlayerFall, "player-fall.wav"),
    (SoundEvent::LevelUp, "level-up.wav"),
    (SoundEvent::Upgrade, "upgrade.wav"),
    (SoundEvent::RaidHorn, "raid-horn.wav"),
    (SoundEvent::RaidCleared, "raid-cleared.wav"),
    (SoundEvent::TowerBuild, "tower-build.wav"),
    (SoundEvent::GateSwing, "gate-swing.wav"),
    (SoundEvent::TowerFall, "tower-fall.wav"),
];

/// The highest raised copy: the top of the combo ladder plus the top of a legendary chord.
pub(crate) const MAX_PITCH: i32 = 32;

/// Looping sounds the client bundles; see [`SOUND_FILES`].
const LOOP_FILES: [(SoundLoop, &str); 13] = [
    (SoundLoop::Walk(Footing::Grass), "walk-grass.wav"),
    (SoundLoop::Walk(Footing::Sand), "walk-sand.wav"),
    (SoundLoop::Walk(Footing::Dirt), "walk-dirt.wav"),
    (SoundLoop::Walk(Footing::Stone), "walk-stone.wav"),
    (SoundLoop::Walk(Footing::Snow), "walk-snow.wav"),
    (SoundLoop::Walk(Footing::Ice), "walk-ice.wav"),
    (SoundLoop::Run(Footing::Grass), "run-grass.wav"),
    (SoundLoop::Run(Footing::Sand), "run-sand.wav"),
    (SoundLoop::Run(Footing::Dirt), "run-dirt.wav"),
    (SoundLoop::Run(Footing::Stone), "run-stone.wav"),
    (SoundLoop::Run(Footing::Snow), "run-snow.wav"),
    (SoundLoop::Run(Footing::Ice), "run-ice.wav"),
    (SoundLoop::Jetpack, "jetpack.wav"),
];

/// The beds of the world the client bundles, all looping at once at their own volumes; see [`SOUND_FILES`].
const AMBIENT_FILES: [(AmbientLoop, &str); 4] = [
    (AmbientLoop::Wind, "wind.wav"),
    (AmbientLoop::Geyser, "geyser.wav"),
    (AmbientLoop::Waves, "waves.wav"),
    (AmbientLoop::Flies, "flies.wav"),
];

/// Where a bundled sound is fetched from, as the world content does.
#[cfg(target_arch = "wasm32")]
fn sound_path(path: &str) -> String {
    format!("./{path}")
}

/// Where a bundled sound is fetched from, as the world content does.
#[cfg(not(target_arch = "wasm32"))]
fn sound_path(path: &str) -> String {
    crate::app::asset_path(path)
}

/// The sounds of the game and their files; the pickup chime also comes raised.
const FILES: SoundFiles<SoundEvent, SoundLoop, AmbientLoop> = SoundFiles {
    shots: &SOUND_FILES,
    raised: &[(SoundEvent::ItemCollect, MAX_PITCH)],
    loops: &LOOP_FILES,
    beds: &AMBIENT_FILES,
    path: |file| sound_path(&format!("content/sounds/{file}")),
};

/// Audio service backed by the engine's mixer; without sounds by default.
#[derive(Default)]
pub struct MacroquadAudio {
    pub mixer: Mixer<SoundEvent, SoundLoop, AmbientLoop>,
}

impl MacroquadAudio {
    /// Loads the one-shots and the loops together; the beds, the biggest files, arrive later.
    pub async fn load() -> Self {
        Self {
            mixer: Mixer::load(FILES, AudioConfig::DEFAULT).await,
        }
    }
}

impl AudioService for MacroquadAudio {
    fn play(&mut self, event: SoundEvent) {
        self.mixer.play(event);
    }

    fn play_with_volume(&mut self, event: SoundEvent, volume: f64) {
        self.mixer.play_at(event, volume);
    }

    fn play_pitched(&mut self, event: SoundEvent, semitones: i32) {
        self.mixer.play_raised(event, semitones, 1.0);
    }

    fn play_loop(&mut self, sound: Option<SoundLoop>) {
        self.mixer.play_loop(sound);
    }

    fn set_ambient(&mut self, sound: AmbientLoop, volume: f64) {
        self.mixer.set_bed(sound, volume);
    }

    fn set_volume(&mut self, volume: f64) {
        self.mixer.set_volume(volume);
    }
}

/// UI service that collects messages for the current frame.
#[derive(Default)]
pub struct MacroquadUi {
    pub messages: Vec<String>,
    pub hud: Option<(f64, f64, i32, String, usize)>,
}

impl UiService for MacroquadUi {
    fn push(&mut self, event: UiEvent) {
        match event {
            UiEvent::Message { text } => self.messages.push(text),
            UiEvent::HudUpdate {
                x,
                y,
                elevation,
                motion,
                chunks,
            } => {
                self.hud = Some((x, y, elevation, motion, chunks));
            }
            UiEvent::ChunkDiscovered { .. } => {}
        }
    }
}

#[cfg(test)]
#[path = "macroquad_adapters.test.rs"]
mod tests;
