# Save

Este dominio de cliente adapta archivos nativos y almacenamiento web a los snapshots persistentes de `iso::world`. Es el límite donde el estado serializable del juego se convierte en operaciones de lectura y escritura de plataforma.

Debe validar versiones, propagar errores de I/O de forma comprensible y evitar que detalles de rutas o navegador entren al crate de dominio. Las migraciones de formato se coordinan con los tipos persistentes de `iso::world`.

No define qué partes del mundo se guardan; sólo transporta los snapshots que el dominio produce y consume.


## Catálogo de API pública

Este catálogo documenta las funciones, métodos y constantes exportados por este dominio. Incluye la firma y un enlace a la implementación; los helpers privados se mantienen junto a su código porque no forman parte del contrato estable.

### `persistence.rs`

#### Funciones y métodos

- [`snapshot_of`](persistence.rs) — La partida que se escribe para un archivo de chunks en un mundo de `seed`: sus chunks, la semilla en `systems.world` (para que un mundo nacido de `?fresh` se reabra igual) y, si se dan (`SavedSystems`), lo que lleva el jugador en `systems.inventory` (`iso::inventory::with_carried`), la cartera en `systems.economy` (`iso::economy::with_wallet`) , los montones del suelo en `systems.drops` (`iso::drops::with_drops`) y las hordas, las mejoras y las defensas en `systems.combat` (`iso::combat::with_combat`) y por dónde va la guía en `systems.guide` (`iso::guide::with_guide`).
  - Firma: `pub fn snapshot_of( archive: &ChunkArchive, seed: u64, parts: Option<SavedSystems<'_>>, ) -> WorldSave {`
- [`boot_seed`](persistence.rs) — La semilla con la que arranca el mundo: la de la escena, si no la recién tirada por `?fresh`/`--fresh`, si no la que guardó la partida, si no la por defecto.
  - Firma: `pub fn boot_seed( scene: Option<u64>, fresh: Option<u64>, saved: Option<u64>, default: u64, ) -> u64 {`
- [`take_fresh_seed`](persistence.rs) — Una semilla nueva cuando esta ejecución arranca un mundo fresco: en web lee y borra la nota `saves/iso_fresh_seed` que deja `adapter.js`; en nativo, con `--fresh`, borra el archivo de partida y la tira del reloj (la mezcla `iso::world::fresh_seed`).
  - Firma: `pub fn take_fresh_seed() -> Option<u64> {`
- [`clock_seed`](persistence.rs) — Una semilla nueva sacada del reloj; la usa una ejecución con `FLUSH` para arrancar un mundo distinto cada vez en vez del por defecto.
  - Firma: `pub fn clock_seed() -> u64 {`
- [`flush_requested`](persistence.rs) — Si la ejecución está en modo "fresh", que hay que pedir: el cliente no carga ni escribe partida y arranca un mundo nuevo, sin importar la ruta (ver `game::state`). Nativo lo enciende con `FLUSH=1`; la web, con `?flush` (nota `saves/iso_flush` de `adapter.js`).
  - Firma: `pub fn flush_requested() -> bool {`
- [`save_archive`](persistence.rs) — Escribe la partida de un mundo de `seed`, con lo que lleva el jugador y los montones del suelo, en disco o, en WASM, en `localStorage`.
  - Firma: `pub fn save_archive(archive: &ChunkArchive, seed: u64, parts: SavedSystems<'_>) {`
- [`load_note`](persistence.rs), [`store_note`](persistence.rs) — Lee y escribe un ajuste del jugador que no es de ningún mundo (el mapeo de teclas, `iso_controls.json`), junto a la partida en nativo y en `localStorage` (`saves/<archivo>`) en la web. `--fresh` y `?fresh` no lo borran.
  - Firma: `pub(crate) fn load_note(file: &str) -> Option<String> {`
  - Firma: `pub(crate) fn store_note(file: &str, text: &str) {`
- [`load_save`](persistence.rs) — Intenta cargar un archivo de guardado del disco. Devuelve `None` ante cualquier error o al ejecutarse en WASM. En nativo la ruta la resuelve `crate::app::save_path()`: dentro de un `.app`, `~/Library/Application Support/<GAME_TITLE>/saves/iso_save.json`; fuera, `saves/iso_save.json` junto al CWD.
  - Firma: `pub async fn load_save() -> Option<WorldSave> {`

- [`restore_archive`](persistence.rs) — Restaura un `ChunkArchive` desde un guardado ya parseado, o devuelve un archivo vacío.
  - Firma: `pub fn restore_archive(save: Option<WorldSave>) -> ChunkArchive {`


- [`sync_manager_to_archive`](persistence.rs) — Sincroniza los chunks descubiertos de un `ChunkManager` a un `ChunkArchive`.
  - Firma: `pub fn sync_manager_to_archive(manager: &ChunkManager, archive: &mut ChunkArchive) {`

- [`load_archive_into_manager`](persistence.rs) — Carga en un `ChunkManager` los chunks guardados de un archivo, omitiendo la generación de terreno.
  - Firma: `pub fn load_archive_into_manager( manager: &mut ChunkManager, archive: &ChunkArchive, ) -> Vec<String> {`

- [`restore_discovered_from_archive`](persistence.rs) — Reemplaza los chunks recién generados por su copia archivada, donde el archivo la tenga.
  - Firma: `pub fn restore_discovered_from_archive( manager: &mut ChunkManager, archive: &ChunkArchive, discovered: &[iso::grid::ChunkCoord], ) -> Vec<String> {`


## Detalles de implementación

Esta sección cubre las funciones y constantes internas de producción. Describe cómo se descompone el dominio, pero no constituye un contrato de compatibilidad para consumidores externos.

### `persistence.rs`

#### Funciones internas

- [`iso_storage_get`](persistence.rs) — Import FFI del navegador: lee `localStorage[key]` en un búfer y devuelve su longitud.
  - Firma: `fn iso_storage_get( key_ptr: *const u8, key_len: usize, output_ptr: *mut u8, output_capacity: usize, ) -> isize;`

- [`iso_storage_set`](persistence.rs) — Import FFI del navegador: escribe `value` en `localStorage[key]`; devuelve 0 si tuvo éxito.
  - Firma: `fn iso_storage_set( key_ptr: *const u8, key_len: usize, value_ptr: *const u8, value_len: usize, ) -> i32;`

- [`local_storage_get`](persistence.rs) — Lee `localStorage[key]`; `None` si falta o la build no es WASM.
  - Firma: `fn local_storage_get(key: &str) -> Option<String> {`

- [`local_storage_set`](persistence.rs) — Escribe `value` en `localStorage[key]`; `false` si falló o la build no es WASM.
  - Firma: `fn local_storage_set(key: &str, value: &str) -> bool {`

#### Constantes internas

- [`STORAGE_KEY`](persistence.rs) — Clave del almacenamiento local en WASM (solo build WASM); conserva el mismo nombre relativo que el archivo de desarrollo. En nativo no se usa: la ruta la resuelve `crate::app::save_path()` (ver `src/app/bundle.rs`). En WASM, `web/adapter.js` borra esta misma clave al cargar la página cuando la URL lleva `?fresh` y deja una semilla aleatoria en `saves/iso_fresh_seed` (en `/maker` no se toca); ver `lib/README.md`.

- [`FLUSH_VAR`](persistence.rs) — Variable de entorno de nativo: con `1`, `true`, `on` o `yes` enciende el modo "fresh"; sin ella o con otro valor, la partida se guarda.
  - Declaración: `const FLUSH_VAR: &str = "FLUSH";`
  - Declaración: `const STORAGE_KEY: &str = "saves/iso_save.json";`

- [`OUTPUT_CAPACITY`](persistence.rs) — Tope del búfer de lectura del FFI (32 MiB).
  - Declaración: `const OUTPUT_CAPACITY: usize = 32 * 1024 * 1024;`

## Guardado online (Supabase)

`web/cloud-save.js` sincroniza `localStorage["saves/iso_save.json"]` con la tabla `saves` de Supabase (`supabase/schema.sql`, una fila por usuario con RLS) sin tocar el código Rust. Actúa salvo con `?flush` y con `url` y `anonKey` rellenos en `web/cloud-config.js`. Entra con login anónimo y guarda la sesión en `saves/iso_cloud_session`. Al cargar descarga la partida remota si es más reciente que la local (`saves/iso_save_at`), con un tope de 4 s. Cada escritura local sube la partida a los 5 s, o al ocultar la pestaña. Gana la más reciente. Hay que activar el inicio de sesión anónimo en el panel de Supabase.

Con `?login` en la URL, `cloud-save.js` lleva al jugador a Google (Supabase Auth): si la sesión es anónima la vincula a su cuenta de Google (`identities/authorize`) y conserva la partida; si esa cuenta ya existe, o no hay sesión, entra con ella y baja su partida. Supabase devuelve los tokens en el `#hash` de la URL y el script los guarda y limpia. Hace falta activar el proveedor Google y *Allow manual linking* en Supabase, y añadir la URL del sitio en Authentication → URL Configuration.

### `cloud.rs`

- [`CloudStatus`](cloud.rs), [`cloud_status`](cloud.rs) — Cómo está el guardado online: apagado (nativo o sin ajustes), anónimo o con cuenta. En la web lo pregunta al FFI `iso_cloud_status` de `adapter.js`.
- [`cloud_login`](cloud.rs), [`cloud_logout`](cloud.rs) — Mandan a Google (`iso_cloud_login`) o cierran la sesión y reinician como invitado (`iso_cloud_logout`).
- [`preview_cloud`](cloud.rs) — Hace que los menús muestren un estado (`anonymous` o `linked`) en las escenas guionizadas (`paused`).
- [`cloud_email`](cloud.rs) — El correo de la cuenta, de la nota `saves/iso_cloud_email` que deja `cloud-save.js`.
