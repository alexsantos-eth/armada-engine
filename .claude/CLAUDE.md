# graphify

- **graphify** (`.claude/skills/graphify/SKILL.md`) - any input to knowledge graph. Trigger: `/graphify`
  When the user types `/graphify`, use the installed graphify skill or instructions before doing anything else.

# Language

Everything written in this repo is in English: docs, every `mod.md`, READMEs, comments, skills, commits, PR titles
and descriptions, issues, and whatever the GitHub Actions print or comment. The only text in two languages is the one
the player reads (see i18n below).

# Branches and pull requests

PR branches follow the same scheme as commit messages: `<type>/<description>`.

- `feature/` — new behaviour, or any change that is neither a fix nor a version
  (commits `feat`, `perf`, `refactor`, `docs`, `build`, `chore`…).
- `fix/` — a bug fix (commits `fix`).
- `release/` — preparing a version (raising `version` in `lib/Cargo.toml`, notes).

The description is in English, lowercase, with hyphens, short and concrete, like the summary of a
commit: `feature/pr-screenshots`, `fix/player-clipping-on-stairs`, `release/0.27.0`. No
`claude/…`, `codex/…` or session ids in the name.

- The base of every PR is `iso-rust`.
- **This applies to agents too:** even if the environment proposes a branch such as
  `claude/project-thread-xxxxx`, create and push the branch in this format. This section is the explicit
  permission of the repo's owner to do so.
- The PR title is the first line of the main commit (`feat(scope): summary`).
- Every PR into `iso-rust` that touches `lib/` gets screenshots of the game in a comment
  (`.github/workflows/pr-screenshots.yml`). To show the PR's feature, add or change a
  scene in `lib/scenes/<name>.json` that frames it: the workflow only runs the scenes
  of the code you change: those the PR adds or modifies, plus those that
  `.github/pr-screenshots-map.txt` ties to the files it touches (format in `lib/docs/TESTBED.md`).

# Comments

`lib/` has a single kind of comment: a one-line `///` (110 characters at most) above each constant,
function, method, type, field or variant, declarative (what it is, not how it works). No `//`, no
trailing comments and no `//!`: the detail goes in the folder's `mod.md`. It is checked by
`.github/scripts/check-code-docs.py` (check `Code Docs`; `*.test.rs` files are exempt).

Every module folder has its `mod.md`, and any code change in it comes with an
update of that `mod.md` in the same PR (the same check requires it).

# Interface

Every UI change (HUD, touch controls, menus, dialogs, icons) follows the `armada-ui` skill:
design or extend the HTML/CSS kit in `lib/web/ui/`, export it to sprites with
`lib/scripts/export-ui.cjs` (→ `lib/content/ui/`), and Macroquad draws it natively and on the web
(`lib/src/ui/`). Never HTML over the canvas, nor shapes or colours made up in Rust.

No icon is flat: they are all objects modelled in `artifacts/vox/clay/vox_icons.py` and rendered from the front
(no SVG glyphs, CSS gradients or letters standing in for icons).

# Commits and PR titles

Required format, for the PR title and for the subject of **every** commit:

```
<feat|fix|docs|refactor|perf|chore>(<scope>): <description>
```

- `feat` (also build, assets), `fix`, `docs`, `refactor`, `perf` or `chore`; the scope is required,
  lowercase, and may nest with `/`; the description is in English, imperative, lowercase and without a
  final period. Examples: `feat(npc/rabbit): add hop animation`,
  `fix(terrain): remove cracked ground variant`.
- It is checked by `.github/workflows/pr-format.yml` (check `Format`), with the rules in
  `.github/scripts/check-pr-format.sh`. Details and the full flow in the `armada-pull-request` skill.

# Where everything lives

- `lib/assets/` is the **source of every asset**: sprites, normals, `parts.json`, `data.json`,
  animation sheets, item icons, prefabs and fonts. Edit it here (or with the generators in
  `artifacts/`).
- `lib/data/` holds the **game catalogs**, written by hand (`entities`, `biomes`, `items`, `economy`,
  `settlements`, `wfc`).
- `lib/content/` **only has packed, regenerable output** (atlas, manifest, `entity-parts.json`,
  volume shadows, `ui/`, `sounds/`, `fonts/`). Never edit it by hand: generate it again
  (`build-atlas.sh`, `export-ui.cjs`, `sound-export`, `vox_parts_pack.py`, `vox_shadow.py`).
- There is no `.vox`: models are code (the generators in `artifacts/vox`) rendered as clay meshes in Blender.

# Texts (i18n)

Every text the player sees (HUD, menus, notices, item names, loading screen) goes in the
catalogs `lib/data/locales/en.json` and `es.json` and is read with `iso::i18n::tr`/`tr_with`; never a
loose string in Rust. Every key exists in both languages with the same `%{placeholders}` (a test
checks it). Details in `lib/crates/iso/src/i18n/mod.md` and in the `armada-engine-dev` and `armada-ui` skills.

# Versions

Every delivery raises `version` in `lib/Cargo.toml` (the game). If it also touches the `iso` crate
(`lib/crates/iso/`), raise the version in `lib/crates/iso/Cargo.toml` in the same change too, and
leave `lib/Cargo.lock` up to date (`cargo check`). Details in the `armada-engine-dev` skill.
