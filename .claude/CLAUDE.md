# graphify

- **graphify** (`.claude/skills/graphify/SKILL.md`) - any input to knowledge graph. Trigger: `/graphify`
  When the user types `/graphify`, use the installed graphify skill or instructions before doing anything else.

# Ramas y pull requests

Las ramas de un PR siguen el mismo esquema que los mensajes de commit: `<tipo>/<descripcion>`.

- `feature/` — comportamiento nuevo o cualquier cambio que no sea una corrección ni una versión
  (commits `feat`, `perf`, `refactor`, `docs`, `build`, `chore`…).
- `fix/` — corrección de un error (commits `fix`).
- `release/` — preparación de una versión (subida de `version` en `lib/Cargo.toml`, notas).

La descripción va en inglés, en minúsculas y con guiones, corta y concreta, como el resumen de un
commit: `feature/pr-screenshots`, `fix/player-clipping-on-stairs`, `release/0.27.0`. Nada de
`claude/…`, `codex/…` ni identificadores de sesión en el nombre.

- La base de todo PR es `iso-rust`.
- **Esto vale también para los agentes:** aunque el entorno proponga una rama como
  `claude/project-thread-xxxxx`, crea y empuja la rama con este formato. Esta sección es el permiso
  explícito del dueño del repo para hacerlo.
- El título del PR es la primera línea del commit principal (`feat(scope): summary`).
- Cada PR contra `iso-rust` que toca `lib/` recibe capturas del juego en un comentario
  (`.github/workflows/pr-screenshots.yml`). Para que salga la feature del PR, añade o cambia una
  escena en `lib/scenes/<nombre>.json` que la encuadre: el workflow corre solo las escenas
  del código que cambias: las que el PR añade o modifica más las que
  `.github/pr-screenshots-map.txt` asocia a los archivos tocados (formato en `lib/docs/TESTBED.md`).

# Comentarios

En `lib/` solo hay un comentario: un `///` de una línea (máx. 110 caracteres) sobre cada constante,
función, método, tipo, campo o variante, declarativo (qué es, no cómo se hace). Nada de `//`, de
comentarios al final de línea ni de `//!`: el detalle va en el `mod.md` de la carpeta. Lo valida
`.github/scripts/check-code-docs.py` (check `Code Docs`; los `*.test.rs` están exentos).

Toda carpeta de módulo tiene su `mod.md`, y cualquier cambio de código en ella se acompaña de la
actualización de ese `mod.md` en el mismo PR (el mismo check lo exige).

# Interfaz

Todo cambio de UI (HUD, controles táctiles, menús, diálogos, iconos) sigue la skill `armada-ui`:
se diseña o extiende el kit HTML/CSS de `lib/web/ui/`, se exporta a sprites con
`lib/scripts/export-ui.cjs` (→ `lib/content/ui/`) y Macroquad lo dibuja en nativo y en web
(`lib/src/ui/`). Nunca HTML sobre el canvas ni formas o colores inventados en Rust.

Ningún icono es plano: todos son objetos modelados en `artifacts/vox/clay/vox_icons.py` y renderizados de frente
(nada de glifos SVG, degradados CSS ni letras haciendo de icono).

# Commits y títulos de PR

Formato obligatorio, tanto para el título del PR como para el asunto de **cada** commit:

```
<feat|fix|docs|refactor|perf|chore>(<scope>): <descripción>
```

- `feat` (también build, assets), `fix`, `docs`, `refactor`, `perf` o `chore`; el scope es obligatorio,
  en minúsculas y puede anidar con `/`; la descripción va en inglés, imperativo, minúsculas y sin
  punto final. Ejemplos: `feat(npc/rabbit): add hop animation`,
  `fix(terrain): remove cracked ground variant`.
- Lo valida `.github/workflows/pr-format.yml` (check `Format`), con las reglas de
  `.github/scripts/check-pr-format.sh`. Detalle y flujo completo en la skill `armada-pull-request`.

# Dónde vive cada cosa

- `lib/assets/` es la **fuente de todo asset**: sprites, normales, `parts.json`, `data.json`,
  hojas de animación, iconos de ítems, prefabs y tipografía. Se edita aquí (o con los generadores de
  `artifacts/`).
- `lib/data/` son los **catálogos del juego**, escritos a mano (`entities`, `biomes`, `items`, `economy`,
  `settlements`, `wfc`).
- `lib/content/` **solo tiene empaquetados y salidas** regenerables (atlas, manifiesto, `entity-parts.json`,
  sombras de volumen, `ui/`, `sounds/`, `fonts/`). Nunca se edita a mano: se vuelve a generar
  (`build-atlas.sh`, `export-ui.cjs`, `sound-export`, `vox_parts_pack.py`, `vox_shadow.py`).
- No hay ningún `.vox`: los modelos son código (generadores de `artifacts/vox`) renderizado como mallas clay en Blender.

# Textos (i18n)

Todo texto que ve el jugador (HUD, menús, avisos, nombres de ítems, pantalla de carga) va a los
catálogos `lib/data/locales/en.json` y `es.json` y se lee con `iso::i18n::tr`/`tr_with`; nunca una
cadena suelta en Rust. Cada clave existe en ambos idiomas con los mismos `%{huecos}` (lo valida un
test). Detalle en `lib/crates/iso/src/i18n/mod.md` y en las skills `armada-engine-dev` y `armada-ui`.

# Versiones

Toda entrega sube `version` en `lib/Cargo.toml` (juego). Si además toca el crate `iso`
(`lib/crates/iso/`), sube también la versión de `lib/crates/iso/Cargo.toml` en el mismo cambio, y
deja `lib/Cargo.lock` al día (`cargo check`). Detalle en la skill `armada-engine-dev`.
