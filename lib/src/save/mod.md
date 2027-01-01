# Save

This client domain adapts native files and web storage to the persistent snapshots of `iso::world`. It is the boundary where the game's serialisable state becomes platform read and write operations.

It must validate versions, report I/O errors in an understandable way and keep details of paths or the browser out of the domain crate. Format migrations are coordinated with the persistent types of `iso::world`.

It does not define which parts of the world are saved; it only carries the snapshots the domain produces and consumes.


## Public API

The functions, methods and constants this domain exports, with their signature and a link to the implementation. Private helpers are documented next to their code, because they are not part of the stable contract.

### `persistence.rs`

#### Functions and methods

- [`snapshot_of`](persistence.rs) — The save written for a chunk archive in a world of `seed`: its chunks, the seed in `systems.world` (so that a world born from `?fresh` reopens the same) and, when given (`SavedSystems`), what the player carries in `systems.inventory` (`iso::inventory::with_carried`), the wallet in `systems.economy` (`iso::economy::with_wallet`), the heaps on the ground in `systems.drops` (`iso::drops::with_drops`), the hordes, upgrades and defences in `systems.combat` (`iso::combat::with_combat`) and how far the guide has got in `systems.guide` (`iso::guide::with_guide`).
  - Signature: `pub fn snapshot_of( archive: &ChunkArchive, seed: u64, parts: Option<SavedSystems<'_>>, ) -> WorldSave {`
- [`boot_seed`](persistence.rs) — The seed the world starts with: the scene's, else the one just drawn by `?fresh`/`--fresh`, else the one the save kept, else the default one.
  - Signature: `pub fn boot_seed( scene: Option<u64>, fresh: Option<u64>, saved: Option<u64>, default: u64, ) -> u64 {`
- [`take_fresh_seed`](persistence.rs) — A new seed when this run starts a fresh world: on the web it reads and erases the note `saves/iso_fresh_seed` left by `adapter.js`; in native, with `--fresh`, it erases the save file and draws it from the clock (`iso::world::fresh_seed` mixes it).
  - Signature: `pub fn take_fresh_seed() -> Option<u64> {`
- [`clock_seed`](persistence.rs) — A new seed drawn from the clock: each run of a `FLUSH` or `--fresh` game gets its own world.
  - Signature: `pub fn clock_seed() -> u64 {`
- [`flush_requested`](persistence.rs) — Whether the run is in "fresh" mode, which has to be asked for: the client neither loads nor writes a save and starts a new world, whatever the route (see `game::state`). Native turns it on with `FLUSH=1`; the web, with `?flush` (note `saves/iso_flush` of `adapter.js`).
  - Signature: `pub fn flush_requested() -> bool {`
- [`save_archive`](persistence.rs) — Writes the save of a world of `seed`, with what the player carries and the heaps on the ground, to disk or, in WASM, to `localStorage`.
  - Signature: `pub fn save_archive(archive: &ChunkArchive, seed: u64, parts: SavedSystems<'_>) {`
- [`load_note`](persistence.rs), [`store_note`](persistence.rs) — Reads and writes a setting of the player's that belongs to no world (the key mapping, `iso_controls.json`), next to the save in native and in `localStorage` (`saves/<file>`) on the web. `--fresh` and `?fresh` do not erase it.
  - Signature: `pub(crate) fn load_note(file: &str) -> Option<String> {`
  - Signature: `pub(crate) fn store_note(file: &str, text: &str) {`
- [`load_save`](persistence.rs) — Tries to load a save file from disk. Returns `None` on any error or when running in WASM. In native the path is resolved by `crate::app::save_path()`: inside an `.app`, `~/Library/Application Support/<GAME_TITLE>/saves/iso_save.json`; outside, `saves/iso_save.json` next to the CWD.
  - Signature: `pub async fn load_save() -> Option<WorldSave> {`

- [`restore_archive`](persistence.rs) — Restores a `ChunkArchive` from a parsed save, or returns an empty archive.
  - Signature: `pub fn restore_archive(save: Option<WorldSave>) -> ChunkArchive {`


- [`sync_manager_to_archive`](persistence.rs) — Syncs discovered chunks from a `ChunkManager` into a `ChunkArchive`, replacing any previously stored copy.
  - Signature: `pub fn sync_manager_to_archive(manager: &ChunkManager, archive: &mut ChunkArchive) {`

- [`load_archive_into_manager`](persistence.rs) — Loads saved chunks from an archive into a `ChunkManager`, bypassing terrain generation.
  - Signature: `pub fn load_archive_into_manager( manager: &mut ChunkManager, archive: &ChunkArchive, ) -> Vec<String> {`

- [`restore_discovered_from_archive`](persistence.rs) — Replaces freshly generated chunks with their archived copy, where the archive has one.
  - Signature: `pub fn restore_discovered_from_archive( manager: &mut ChunkManager, archive: &ChunkArchive, discovered: &[iso::grid::ChunkCoord], ) -> Vec<String> {`


## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `persistence.rs`

#### Internal functions

- [`iso_storage_get`](persistence.rs) — The browser's FFI import: reads `localStorage[key]` into a buffer and returns its length.
  - Signature: `fn iso_storage_get( key_ptr: *const u8, key_len: usize, output_ptr: *mut u8, output_capacity: usize, ) -> isize;`

- [`iso_storage_set`](persistence.rs) — The browser's FFI import: writes `value` to `localStorage[key]`; returns 0 on success.
  - Signature: `fn iso_storage_set( key_ptr: *const u8, key_len: usize, value_ptr: *const u8, value_len: usize, ) -> i32;`

- [`local_storage_get`](persistence.rs) — Reads a JSON string from `window.localStorage` on WASM.
  - Signature: `fn local_storage_get(key: &str) -> Option<String> {`

- [`local_storage_set`](persistence.rs) — Writes a JSON string to `window.localStorage` on WASM.
  - Signature: `fn local_storage_set(key: &str, value: &str) -> bool {`

#### Internal constants

- [`STORAGE_KEY`](persistence.rs) — The local storage key in WASM (WASM build only); it keeps the same relative name as the development file. In native it is not used: the path is resolved by `crate::app::save_path()` (see `src/app/bundle.rs`). In WASM, `web/adapter.js` erases this same key on loading the page when the URL has `?fresh` and leaves a random seed in `saves/iso_fresh_seed` (in `/maker` it is not touched); see `lib/README.md`.

- [`FLUSH_VAR`](persistence.rs) — Native environment variable: with `1`, `true`, `on` or `yes` it turns "fresh" mode on; without it or with another value, the game is saved.
  - Declaration: `const FLUSH_VAR: &str = "FLUSH";`
  - Declaration: `const STORAGE_KEY: &str = "saves/iso_save.json";`

- [`OUTPUT_CAPACITY`](persistence.rs) — The limit of the FFI's read buffer (32 MiB).
  - Declaration: `const OUTPUT_CAPACITY: usize = 32 * 1024 * 1024;`

## Online saving (Supabase)

`web/cloud-save.js` keeps `localStorage["saves/iso_save.json"]` in sync with the `saves` table in Supabase (`supabase/schema.sql`, one row per user with RLS) without touching the Rust code. It runs except with `?flush`, and with `url` and `anonKey` filled in in `web/cloud-config.js`. It signs in anonymously and keeps the session in `saves/iso_cloud_session`. On load it downloads the remote save when it is newer than the local one (`saves/iso_save_at`), with a limit of 4 s. Each local write uploads the save after 5 s, or when the tab is hidden. The newest one wins. Anonymous sign-in has to be turned on in the Supabase panel.

With `?login` in the URL, `cloud-save.js` takes the player to Google (Supabase Auth): when the session is anonymous it links it to their Google account (`identities/authorize`) and keeps the save; when that account already exists, or there is no session, it signs in with it and downloads its save. Supabase returns the tokens in the URL's `#hash`, and the script keeps them and cleans it. The Google provider and *Allow manual linking* have to be turned on in Supabase, and the site's URL added in Authentication → URL Configuration.

### `cloud.rs`

- [`CloudStatus`](cloud.rs), [`cloud_status`](cloud.rs) — How online saving stands: off (native or without settings), anonymous or with an account. On the web it asks the `iso_cloud_status` FFI of `adapter.js`.
- [`cloud_login`](cloud.rs), [`cloud_logout`](cloud.rs) — Send the player to Google (`iso_cloud_login`), or close the session and restart as a guest (`iso_cloud_logout`).
- [`preview_cloud`](cloud.rs) — Makes the menus show `how` ("anonymous" or "linked") as a scripted scene photographs them.
- [`cloud_email`](cloud.rs) — The email of the Google account the save is linked to, while there is one.
- The format, its parser and the archive are the engine's (`iso::world`); this folder only reads and writes the text.
