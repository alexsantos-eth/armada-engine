use std::collections::HashMap;

use iso::player::physics::{ScreenDirections, get_walk_direction};
use iso::projection::GridPoint;
use iso::services::{
    AmbientLoop, AudioService, Footing, InputService, NormalizedInput, SoundEvent, SoundLoop,
    UiEvent, UiService,
};
use macroquad::audio::Sound;
use macroquad::experimental::coroutines::{Coroutine, start_coroutine};
use macroquad::prelude::*;

use crate::touch::{RawTouch, RawTouchPhase, TouchControls};

/// Input service backed by Macroquad's keyboard and, on touch devices, the virtual controls.
pub struct MacroquadInput<'a> {
    pub touch: &'a mut TouchControls,
    /// Whether the HUD's action button was held last frame.
    pub action_held: bool,
}

const fn touch_phase(phase: TouchPhase) -> RawTouchPhase {
    match phase {
        TouchPhase::Started => RawTouchPhase::Started,
        TouchPhase::Stationary => RawTouchPhase::Stationary,
        TouchPhase::Moved => RawTouchPhase::Moved,
        TouchPhase::Ended => RawTouchPhase::Ended,
        TouchPhase::Cancelled => RawTouchPhase::Cancelled,
    }
}

impl InputService for MacroquadInput<'_> {
    fn poll(&mut self) -> NormalizedInput {
        let directions = ScreenDirections {
            up: is_key_down(KeyCode::Up) || is_key_down(KeyCode::W),
            down: is_key_down(KeyCode::Down) || is_key_down(KeyCode::S),
            left: is_key_down(KeyCode::Left) || is_key_down(KeyCode::A),
            right: is_key_down(KeyCode::Right) || is_key_down(KeyCode::D),
        };
        let raw: Vec<RawTouch> = touches()
            .iter()
            .map(|touch| RawTouch {
                id: touch.id,
                phase: touch_phase(touch.phase),
                x: touch.position.x,
                y: touch.position.y,
            })
            .collect();
        let frame = self
            .touch
            .update(screen_width(), screen_height(), &raw, get_time() * 1000.0);
        let keyboard = get_walk_direction(&directions);
        let mut x = keyboard.x + frame.walk.x;
        let mut y = keyboard.y + frame.walk.y;
        let len = x.hypot(y);
        if len > 1.0 {
            x /= len;
            y /= len;
        }
        NormalizedInput {
            walk: GridPoint { x, y },
            jump_pressed: is_key_pressed(KeyCode::Space) || frame.jump_pressed,
            jump_held: is_key_down(KeyCode::Space) || frame.jump_held,
            run: is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift) || frame.run,
            jetpack_pressed: is_key_pressed(KeyCode::J),
            gather_held: is_key_down(KeyCode::E) || self.action_held || frame.gather_held,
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

/// The pickup chime and the semitones it is bundled raised by: one resampled copy.
const PITCHED_STEPS: std::ops::RangeInclusive<i32> = 1..=MAX_PITCH;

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

/// Below this a bed is stopped rather than played inaudibly.
const AMBIENT_SILENCE: f64 = 0.005;

/// Most one-shots kept in [`MacroquadAudio::events`]; past it the oldest half is dropped.
const EVENTS_KEPT: usize = 4096;

/// Loads `files` from `content/sounds/` together, warning about and skipping any that cannot be loaded.
async fn load_sounds<K: std::hash::Hash + Eq + Copy>(files: &[(K, &str)]) -> HashMap<K, Sound> {
    let loaded = crate::ui::join_in_groups(files.iter().map(|(key, file)| async move {
        let path = sound_path(&format!("content/sounds/{file}"));
        (*key, *file, macroquad::audio::load_sound(&path).await)
    }))
    .await;
    let mut sounds = HashMap::new();
    for (key, file, result) in loaded {
        match result {
            Ok(sound) => {
                sounds.insert(key, sound);
            }
            Err(error) => eprintln!("[audio] {file} not loaded: {error}"),
        }
    }
    sounds
}

/// Raised copies of the pickup chime, made from its file; none if it cannot be read.
async fn load_pitched() -> HashMap<i32, Sound> {
    let path = sound_path("content/sounds/item-collect.wav");
    let Ok(bytes) = macroquad::file::load_file(&path).await else {
        return HashMap::new();
    };
    let mut copies = HashMap::new();
    for semitones in PITCHED_STEPS {
        if let Some(wav) = super::pitch::pitched_wav(&bytes, semitones)
            && let Ok(sound) = macroquad::audio::load_sound_from_bytes(&wav).await
        {
            copies.insert(semitones, sound);
        }
    }
    copies
}

/// The beds that were already audible when their sound arrived, with the level each plays at: the ones.
fn beds_to_start(
    levels: &HashMap<AmbientLoop, f64>,
    arrived: impl Iterator<Item = AmbientLoop>,
) -> Vec<(AmbientLoop, f64)> {
    arrived
        .filter_map(|bed| levels.get(&bed).map(|level| (bed, *level)))
        .collect()
}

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

/// Audio service.
pub struct MacroquadAudio {
    pub volume: f64,
    pub events: Vec<SoundEvent>,
    sounds: HashMap<SoundEvent, Sound>,
    /// Raised copies of the pickup chime, by semitones.
    pitched: HashMap<i32, Sound>,
    loops: HashMap<SoundLoop, Sound>,
    current_loop: Option<SoundLoop>,
    ambient: HashMap<AmbientLoop, Sound>,
    /// The level each bed plays at; a bed missing or at zero is stopped.
    ambient_levels: HashMap<AmbientLoop, f64>,
    /// The beds still loading: they start after the first frame, since the game does not need them to begin.
    late_ambient: Option<Coroutine<HashMap<AmbientLoop, Sound>>>,
}

impl MacroquadAudio {
    /// Loads the one-shots and the loops together; the ambient beds, the biggest files, are fetched.
    pub async fn load() -> Self {
        let (sounds, loops) = futures::join!(load_sounds(&SOUND_FILES), load_sounds(&LOOP_FILES));
        let pitched = load_pitched().await;
        Self {
            sounds,
            pitched,
            loops,
            late_ambient: Some(start_coroutine(async { load_sounds(&AMBIENT_FILES).await })),
            ..Self::default()
        }
    }

    /// Takes the ambient beds in once they have loaded, starting any that was already meant to be audible.
    pub fn poll_ambient(&mut self) {
        let Some(beds) = self.late_ambient.as_ref().and_then(Coroutine::retrieve) else {
            return;
        };
        self.late_ambient = None;
        let arrived: Vec<AmbientLoop> = beds.keys().copied().collect();
        self.ambient.extend(beds);
        for (kind, level) in beds_to_start(&self.ambient_levels, arrived.into_iter()) {
            if let Some(bed) = self.ambient.get(&kind) {
                macroquad::audio::play_sound(
                    bed,
                    macroquad::audio::PlaySoundParams {
                        looped: true,
                        volume: self.effective_volume(level),
                    },
                );
            }
        }
    }

    /// The level bed `sound` plays at now; `0.0` when it is stopped.
    pub fn ambient_level(&self, sound: AmbientLoop) -> f64 {
        self.ambient_levels.get(&sound).copied().unwrap_or(0.0)
    }

    /// Records a one-shot, dropping the oldest half of the record once it is full.
    fn record(&mut self, event: SoundEvent) {
        if self.events.len() >= EVENTS_KEPT {
            self.events.drain(..EVENTS_KEPT / 2);
        }
        self.events.push(event);
    }

    /// The effective loudness of a one-shot played at `gain` (0.0..=1.0), scaled by the master volume.
    fn effective_volume(&self, gain: f64) -> f32 {
        (self.volume.clamp(0.0, 1.0) * gain.clamp(0.0, 1.0)) as f32
    }

    fn stop_current_loop(&mut self) {
        if let Some(current) = self.current_loop.take()
            && let Some(sound) = self.loops.get(&current)
        {
            macroquad::audio::stop_sound(sound);
        }
    }
}

impl Default for MacroquadAudio {
    fn default() -> Self {
        Self {
            volume: 1.0,
            events: Vec::new(),
            sounds: HashMap::new(),
            pitched: HashMap::new(),
            loops: HashMap::new(),
            current_loop: None,
            ambient: HashMap::new(),
            ambient_levels: HashMap::new(),
            late_ambient: None,
        }
    }
}

impl AudioService for MacroquadAudio {
    fn play(&mut self, event: SoundEvent) {
        self.record(event);
        if let Some(sound) = self.sounds.get(&event) {
            macroquad::audio::play_sound(
                sound,
                macroquad::audio::PlaySoundParams {
                    looped: false,
                    volume: self.effective_volume(1.0),
                },
            );
        }
    }

    fn play_with_volume(&mut self, event: SoundEvent, volume: f64) {
        self.record(event);
        if let Some(sound) = self.sounds.get(&event) {
            macroquad::audio::play_sound(
                sound,
                macroquad::audio::PlaySoundParams {
                    looped: false,
                    volume: self.effective_volume(volume),
                },
            );
        }
    }

    fn play_pitched(&mut self, event: SoundEvent, semitones: i32) {
        if event != SoundEvent::ItemCollect || !self.pitched.contains_key(&semitones) {
            self.play(event);
            return;
        }
        self.record(event);
        macroquad::audio::play_sound(
            &self.pitched[&semitones],
            macroquad::audio::PlaySoundParams {
                looped: false,
                volume: self.effective_volume(1.0),
            },
        );
    }

    fn play_loop(&mut self, sound: Option<SoundLoop>) {
        if self.current_loop == sound {
            return;
        }
        self.stop_current_loop();
        if let Some(next) = sound {
            if let Some(loop_sound) = self.loops.get(&next) {
                macroquad::audio::play_sound(
                    loop_sound,
                    macroquad::audio::PlaySoundParams {
                        looped: true,
                        volume: self.effective_volume(1.0),
                    },
                );
            }

            self.current_loop = Some(next);
        }
    }

    fn set_ambient(&mut self, sound: AmbientLoop, volume: f64) {
        let volume = volume.clamp(0.0, 1.0);
        let playing = self.ambient_level(sound) > 0.0;
        let audible = volume >= AMBIENT_SILENCE;
        let effective = self.effective_volume(volume);
        if let Some(bed) = self.ambient.get(&sound) {
            match (playing, audible) {
                (false, true) => macroquad::audio::play_sound(
                    bed,
                    macroquad::audio::PlaySoundParams {
                        looped: true,
                        volume: effective,
                    },
                ),
                (true, true) => macroquad::audio::set_sound_volume(bed, effective),
                (true, false) => macroquad::audio::stop_sound(bed),
                (false, false) => {}
            }
        }
        if audible {
            self.ambient_levels.insert(sound, volume);
        } else {
            self.ambient_levels.remove(&sound);
        }
    }

    fn set_volume(&mut self, volume: f64) {
        self.volume = volume.clamp(0.0, 1.0);
        if let Some(current) = self.current_loop
            && let Some(sound) = self.loops.get(&current)
        {
            macroquad::audio::set_sound_volume(sound, self.effective_volume(1.0));
        }
        for (kind, level) in &self.ambient_levels {
            if let Some(bed) = self.ambient.get(kind) {
                macroquad::audio::set_sound_volume(bed, self.effective_volume(*level));
            }
        }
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
