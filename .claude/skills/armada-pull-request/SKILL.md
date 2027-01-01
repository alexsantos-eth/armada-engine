---
name: "armada-pull-request"
description: "Use it when opening a pull request in Armada Engine (above all from an agent thread or session): feature/fix/release branch, commits and title <feat|fix|docs|refactor|perf|chore>(scope): description, a scene for the automatic screenshots and the checks it must pass."
---

# Armada Engine pull requests

The base of every PR is `iso-rust`. This skill says how to name the branch, the commits and the title,
and what CI does with the PR. It does not replace `armada-commit` (which validates and commits on the
thread's branch): the push and the PR happen here; nothing is pushed straight to `iso-rust`.

## 1. Branch

`<type>/<description>`, a short description in English, lowercase and with hyphens:

| Prefix | What for |
| --- | --- |
| `feature/` | New behaviour, or any change that is neither a fix nor a version (docs, refactor, perf, build, chore…). |
| `fix/` | A bug fix. |
| `release/` | Preparing a version (`version` in `lib/Cargo.toml`, notes). |

Examples: `feature/pr-screenshots`, `fix/player-clipping-on-stairs`, `release/0.27.0`.

**Never** `claude/…`, `codex/…` or session ids in the name, even if the environment proposes such a
branch: `.claude/CLAUDE.md` is the explicit permission of the repo's owner to create and push the branch
in this format. Always start from an up-to-date `origin/iso-rust` (`git fetch origin iso-rust`).

## 2. Commits and title: `<type>(<scope>): <description>`

- **type**: `feat`, `fix`, `docs`, `refactor`, `perf` or `chore`.
  - `feat`: new behaviour (also build or assets).
  - `fix`: a bug fix.
  - `refactor`: a change of structure without a change of behaviour.
  - `chore`: maintenance without a change of behaviour (CI, dependencies, repo tasks).
  - `perf`: performance.
  - `docs`: only Markdown, comments or skills.
- **scope** (required): a lowercase word (`terrain`, `ci`); the `/` is optional and only nests:
  `npc/rabbit`, `terrain`, `lighting`, `ci`, `assets/beach`, `docs`.
- **description**: in English, imperative, lowercase, without a final period.
- `!` after the scope marks a breaking change (`feat(world)!: …`).

Examples: `feat(npc/rabbit): add hop animation`, `fix(terrain): remove cracked ground variant`.

The **PR title** is the first line of the main commit, in the same format. With squash
merge that title is the commit that stays in `iso-rust`.

## 3. What CI checks

- `.github/workflows/pr-format.yml` (check **`Format`**): the PR title and the subject of **every**
  commit in the PR (merges are skipped) must match the format. It runs again when the title is
  edited. The rules are in `.github/scripts/check-pr-format.sh`; to try them locally:
  `.github/scripts/check-pr-format.sh title "feat(npc/rabbit): add hop animation"` or
  `.github/scripts/check-pr-format.sh commits origin/iso-rust HEAD`.
  If a commit does not match, rewrite the history **of your own branch** (reword/squash) and push;
  fixing only the title is not enough.
- `.github/workflows/ci.yml` (check **`CI`**): rustfmt, clippy (native and wasm32), tests and the wasm
  build. Before opening the PR, run the same in `lib/` (see `armada-commit`, step 4).
- `.github/workflows/pr-screenshots.yml`: when the PR touches `lib/`, it builds the client, runs
  only the scenes of the code you change and comments the screenshots. It runs the
  `lib/scenes/*.json` the PR adds or changes plus those `.github/pr-screenshots-map.txt` ties
  to the files it touches (no rule: `pr-spawn`; only docs/tests: none). **To show the
  feature, add or change a scene in `lib/scenes/<name>.json` that frames it** and, for a
  new feature, its rule in the map (format in `lib/docs/TESTBED.md`; the subfolders
  `lib/scenes/*/` are output and are ignored).

An interface change follows the `armada-ui` skill: the PR carries the kit's CSS, `web/ui/export.html`
and the re-exported `content/ui/` together (never PNGs in `content/ui/` made by hand), and
web or emulated phone screenshots in the description when the native scene does not show it (for example,
touch controls).

Details of the required checks and the branch rule: `lib/docs/CI.md`.

## 4. Open the PR

1. `git checkout -b feature/<description> origin/iso-rust`, and commit in the format.
2. Validate in `lib/` (fmt, clippy, tests, wasm build) and, if there is a visible feature, the scene.
3. `git push -u origin feature/<description>`.
4. PR into `iso-rust`, title in the format, a short description **in English** with what changes and why (and the
   attribution footer the session asks for). Do not close or reopen the PR to run CI again.
5. If `Format` fails, read the job's message: it names the commit or title that does not match.
