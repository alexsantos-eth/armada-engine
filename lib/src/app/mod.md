# App

This client domain holds the start-up glue: the window (`bootstrap.rs`), the composition that hands control to the loop, and the layout of the macOS bundle (`bundle.rs`). It holds no game behaviour or rules of the portable domain — the world lives in `game`, the drawing in its views, and the simulation in `iso`.

It exists to gather what only changes with the platform or the window: the window's title and size come from a single constant (`game::config::GAME_TITLE`), and the paths an `.app` relocates (assets in `Contents/Resources`, the save in the per-user support directory) are resolved here so that the rest of the client does not know it runs inside a bundle. Outside the bundle — development with `cargo run`, WASM builds — the behaviour is exactly the usual one.

The language (`language.rs`) is the one the run asks for: `--lang=` in native, and on the web the note `iso_lang` that `web/adapter.js` leaves among the saves (`save::load_note`).

Before creating the game, `run_scene` reads the player's key mapping (`controls::load`), except in a scripted scene, which comes as the `SceneFile` of the `--scene` flag.

The domain knows nothing of Macroquad beyond `Conf`; it owns no state, does not save, does not draw and does not decide ticks.

## Public API

This catalog documents the domain's functions and re-exports, with their signature and a link to the implementation; private helpers stay next to the code because they are not part of the stable contract.

### `mod.rs`

#### Re-exports

- [`run`](bootstrap.rs) — The client's whole start-up: on the `Space` route the space minigame runs first (`loops::run_space`) and, on landing, it creates the game with the planet's seed and the `Plain` route; then it hands control to the frame loop.
  - Declaration: `pub(crate) use bootstrap::{run, window_conf};`
- [`window_conf`](bootstrap.rs) — The window the game opens in: titled after the game, 960×600 unless a scene asks for another size.
  - Declaration: `pub(crate) use bootstrap::{run, window_conf};`
- [`asset_path`](bundle.rs) — Where a CWD-relative asset path is fetched from: as-is when it exists next to the working directory.
  - Declaration: `pub(crate) use bundle::{asset_path, save_path};`
- [`save_path`](bundle.rs) — Where the save file lives: the per-user support directory when running inside a bundle.
  - Declaration: `pub(crate) use bundle::{asset_path, save_path};`

### `bootstrap.rs`

#### Functions and methods

- [`window_conf`](bootstrap.rs) — The game's window: title [`GAME_TITLE`](../game/config.rs) and 960×600 by default. The icon is left to the bundle (`None`) so that an `.app` on macOS paints its `game.icns` and not Miniquad's default logo. The only source of the title: changing the game's name is editing that constant.
  - Signature: `pub(crate) fn window_conf() -> Conf {`
- [`run`](bootstrap.rs) — Asks for the route (`gui::current`), starts the game with it (artwork, world, save; or the editor's flat chunk) and runs the frame loop until the player quits.
  - Signature: `pub(crate) async fn run() {`

### `bundle.rs`

Only compiled in non-WASM builds.

#### Functions and methods

- [`asset_path`](bundle.rs) — Where an asset is asked for on disk: as it is when it exists next to the CWD (development); the bundle's `Contents/Resources/<path>` when running inside an `.app`; as it is otherwise (the same failure mode as development).
  - Signature: `pub(crate) fn asset_path(path: &str) -> String {`
- [`save_path`](bundle.rs) — Where the save lives: inside an `.app`, `~/Library/Application Support/<GAME_TITLE>/saves/iso_save.json`; outside, `saves/iso_save.json` next to the CWD.
  - Signature: `pub(crate) fn save_path() -> PathBuf {`

## Implementation details

The internal functions and constants. They show how the domain is broken down and are not a compatibility contract.

### `bootstrap.rs`

There are no internal helpers; the behaviour is checked in [`bootstrap.test.rs`](bootstrap.test.rs) (window title from `GAME_TITLE`, default size 960×600).

### `bundle.rs`

#### Internal functions

- [`resources_of`](bundle.rs) — The `Contents/Resources` of `exe`, when `exe` looks like the binary of a macOS bundle (the `Contents`/`MacOS` pair) and that directory exists; it serves the tests with an injected `is_dir` closure.
  - Signature: `fn resources_of(exe: &Path, is_dir: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {`
- [`bundle_resources`](bundle.rs) — This process's bundle resources directory, or `None` when not running from a `.app`.
  - Signature: `fn bundle_resources() -> Option<PathBuf> {`
- [`decide_asset`](bundle.rs) — Picks where an asset is fetched from: the working directory when it exists there.
  - Signature: `fn decide_asset(path: &str, cwd_hit: bool, bundle_hit: Option<PathBuf>) -> String {`
- [`decide_save`](bundle.rs) — Picks where the save lives: the per-user support directory inside a bundle when a home directory is known.
  - Signature: `fn decide_save(home: Option<PathBuf>, inside_bundle: bool, title: &str) -> PathBuf {`
- [`home_dir`](bundle.rs) — The user's home directory from `HOME`, or `None` when it is unset or empty.
  - Signature: `fn home_dir() -> Option<PathBuf> {`

#### Internal constants

- [`SAVE_FILE`](bundle.rs) — The relative name of the save file inside the chosen directory.
  - Declaration: `const SAVE_FILE: &str = "saves/iso_save.json";`

What touches the file system (prior existence, `current_exe`, `HOME`) lives in the wrappers `asset_path`/`save_path`/`bundle_resources`; the decision is pure and covered by [`bundle.test.rs`](bundle.test.rs) (9 tests: the CWD winning, an asset served from the bundle, the fallback to the relative path, saving in Application Support, fallbacks without a bundle and without a home, and the bundle's layout well or badly formed).
