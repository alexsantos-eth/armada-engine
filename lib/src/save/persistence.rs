use iso::world::ChunkManager;
use iso::world::{ChunkArchive, WorldSave, parse_world_save};
use iso_engine::device::Storage;

/// The file of the save.
const SAVE_FILE: &str = "iso_save.json";
/// Where `web/adapter.js` leaves the seed it drew for `?fresh`, read once and cleared at boot.
#[cfg(target_arch = "wasm32")]
const FRESH_SEED_KEY: &str = "iso_fresh_seed";
/// The argument that starts a native run on a fresh world: no save, a new seed.
#[cfg(any(not(target_arch = "wasm32"), test))]
const FRESH_FLAG: &str = "--fresh";
/// The environment variable that turns fresh mode on for a native run (`FLUSH=1`).
#[cfg(any(not(target_arch = "wasm32"), test))]
const FLUSH_VAR: &str = "FLUSH";
/// Where `web/adapter.js` leaves `1` when the page asked for a fresh world (`?flush`), `0` otherwise.
#[cfg(target_arch = "wasm32")]
const FLUSH_KEY: &str = "iso_flush";

/// Where the game keeps its save and the player's settings.
fn storage() -> Storage {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let path = crate::app::save_path();
        Storage::new(path.parent().unwrap_or(&path))
    }
    #[cfg(target_arch = "wasm32")]
    {
        Storage::new("saves")
    }
}

/// What the player keeps in `file`, next to the save, or a note the page left there (`web/adapter.js`).
pub(crate) fn load_note(file: &str) -> Option<String> {
    storage().read(file)
}

/// Keeps `text` in `file`, next to the save.
pub(crate) fn store_note(file: &str, text: &str) {
    if let Err(err) = storage().write(file, text) {
        eprintln!("warning: {err}");
    }
}

/// The save, if there is one that can be read.
pub async fn load_save() -> Option<WorldSave> {
    let json: serde_json::Value = storage().read_json(SAVE_FILE)?;
    parse_world_save(&json).ok()
}

/// Restores a `ChunkArchive` from a parsed save, or returns an empty archive.
pub fn restore_archive(save: Option<WorldSave>) -> ChunkArchive {
    match save {
        Some(s) => ChunkArchive::restore(&s),
        None => ChunkArchive::new(),
    }
}

/// The systems a save carries besides the world's seed: what is carried, the heaps, the fight and the guide.
#[derive(Clone, Copy)]
pub struct SavedSystems<'a> {
    pub carried: &'a iso::inventory::Carried,
    pub wallet: &'a iso::economy::Wallet,
    pub drops: &'a iso::drops::Drops,
    pub combat: (&'a iso::combat::Combat, &'a iso::combat::CombatCatalog),
    pub guide: &'a iso::guide::Guide,
}

/// The save written for `archive` in a world of `seed`: its chunks and the seed.
pub fn snapshot_of(
    archive: &ChunkArchive,
    seed: u64,
    parts: Option<SavedSystems<'_>>,
) -> WorldSave {
    let systems = iso::world::seed_systems(seed);
    let systems = match parts {
        Some(parts) => {
            let systems = iso::inventory::INVENTORY_FORMAT.write(systems, parts.carried);
            let systems = iso::economy::with_wallet(systems, parts.wallet);
            let systems = iso::drops::with_drops(systems, parts.drops);
            let systems = iso::guide::with_guide(systems, parts.guide);
            iso::combat::with_combat(systems, parts.combat.0, parts.combat.1)
        }
        None => systems,
    };
    archive.snapshot(serde_json::json!({}), systems)
}

/// The seed a world boots with: a scene's own, else one freshly drawn for `?fresh`.
pub fn boot_seed(scene: Option<u64>, fresh: Option<u64>, saved: Option<u64>, default: u64) -> u64 {
    scene.or(fresh).or(saved).unwrap_or(default)
}

/// Whether a flush setting turns fresh mode on: only an explicit `1`, `true`, `on` or `yes` does.
fn flush_setting(value: Option<&str>) -> bool {
    matches!(
        value
            .map(|value| value.trim().to_ascii_lowercase())
            .as_deref(),
        Some("1" | "true" | "on" | "yes")
    )
}

/// Whether the run is in fresh mode, which is opt-in: the game boots a new world and writes nothing.
pub fn flush_requested() -> bool {
    #[cfg(not(target_arch = "wasm32"))]
    {
        flush_setting(std::env::var(FLUSH_VAR).ok().as_deref())
    }
    #[cfg(target_arch = "wasm32")]
    {
        flush_setting(load_note(FLUSH_KEY).as_deref())
    }
}

/// Reads the seed note `web/adapter.js` leaves for `?fresh`: a decimal `u64`, or nothing.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "read by the wasm build")
)]
pub(crate) fn parse_fresh_seed(note: &str) -> Option<u64> {
    note.trim().parse().ok()
}

/// Whether native arguments ask for a fresh world.
#[cfg(any(not(target_arch = "wasm32"), test))]
pub(crate) fn asks_for_fresh<'a>(mut arguments: impl Iterator<Item = &'a String>) -> bool {
    arguments.any(|argument| argument == FRESH_FLAG)
}

/// The seed a world of `nanos` since the epoch, started by process `process`.
pub(crate) fn seed_from_clock(nanos: u64, process: u32) -> u64 {
    iso::world::fresh_seed(nanos ^ u64::from(process))
}

/// A new seed drawn from the clock: each run of a `FLUSH` or `--fresh` game gets its own world.
#[cfg(not(target_arch = "wasm32"))]
pub fn clock_seed() -> u64 {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos() as u64);
    seed_from_clock(nanos, std::process::id())
}

/// A new seed drawn from the clock (the browser has no process id; the page's seed is the clock).
#[cfg(target_arch = "wasm32")]
pub fn clock_seed() -> u64 {
    seed_from_clock((macroquad::miniquad::date::now() * 1e9) as u64, 0)
}

/// A freshly drawn seed when this run starts a fresh world, wiping the save it would otherwise reopen.
pub fn take_fresh_seed() -> Option<u64> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let arguments: Vec<String> = std::env::args().collect();
        if !asks_for_fresh(arguments.iter()) {
            return None;
        }
        let _ = storage().remove(SAVE_FILE);
        Some(clock_seed())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let note = load_note(FRESH_SEED_KEY)?;
        store_note(FRESH_SEED_KEY, "");
        parse_fresh_seed(&note).map(iso::world::fresh_seed)
    }
}

/// Persists the archive of a world of `seed` to disk, or to browser storage on WASM.
pub fn save_archive(archive: &ChunkArchive, seed: u64, parts: SavedSystems<'_>) {
    let save = snapshot_of(archive, seed, Some(parts));
    if let Err(err) = storage().write_json(SAVE_FILE, &save) {
        eprintln!("warning: {err}");
    }
}

/// Syncs discovered chunks from a `ChunkManager` into a `ChunkArchive`, replacing any previously stored copy.
pub fn sync_manager_to_archive(manager: &mut ChunkManager, archive: &mut ChunkArchive) {
    for saved in manager.save_all() {
        archive.put(saved);
    }
}

/// Loads saved chunks from an archive into a `ChunkManager`, bypassing terrain generation.
pub fn load_archive_into_manager(
    manager: &mut ChunkManager,
    archive: &ChunkArchive,
) -> Vec<String> {
    let save = archive.snapshot(serde_json::json!({}), serde_json::json!({}));
    manager.load_from_save(&save)
}

/// Replaces freshly generated chunks with their archived copy, where the archive has one.
pub fn restore_discovered_from_archive(
    manager: &mut ChunkManager,
    archive: &ChunkArchive,
    discovered: &[iso::grid::ChunkCoord],
) -> Vec<String> {
    let chunks: Vec<_> = discovered
        .iter()
        .filter_map(|coord| archive.get(coord.cx, coord.cy))
        .collect();
    if chunks.is_empty() {
        return Vec::new();
    }
    manager.load_from_save(&WorldSave {
        format: iso::world::SAVE_FORMAT.to_owned(),
        schema_version: iso::world::SAVE_SCHEMA_VERSION,
        chunks,
        player: serde_json::json!({}),
        systems: serde_json::json!({}),
    })
}

#[cfg(test)]
#[path = "persistence.test.rs"]
mod tests;
