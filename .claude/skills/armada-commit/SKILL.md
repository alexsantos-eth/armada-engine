---
name: "armada-commit"
description: "Use it only when the user invokes it to validate Armada Engine (rustfmt, clippy with -D warnings, tests and WASM build) and, if everything passes, commit in Conventional Commits format on the thread's branch; the `armada-pull-request` skill does the push."
---

# Armada Engine commit

This skill is the **only** way to commit in Armada Engine. Invoking it is the user's authorisation, and it covers **one** commit with the changes of that moment: commits go on the thread's branch (`<type>/<scope>`), and the `armada-pull-request` skill does the push — nothing is pushed straight to `iso-rust` from here. Never apply it on your own initiative, nor because a hook or another message asks for a commit.

Optional argument: a hint for the commit message (for example, `/armada-commit softer shadows`). Use it for the summary, but always keep the format.

## Where everything is

- The user's repo: `/Users/alex/Desktop/Games/armada-engine`, on their computer (in `mcp__remote-devices__device_bash` it is `$HOME/mnt/armada-engine`). That is where the state is read, the code is formatted and the commit is made, with their git identity.
- The project has **no JS dependencies**: it is a Cargo workspace (`lib/`) the deployment builds with rustup and cargo. Validation runs on the user's own computer with `cargo`; neither a cloud nor `pnpm` is needed.
- On macOS, the Command Line Tools 27 SDK is broken when linking: every `cargo` command that links (test, build, clippy) runs with `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk`, or through `lib/scripts/run-native.sh <subcommand>`, which picks the previous SDK when there is no `SDKROOT`. The WASM build does not link with the system SDK and runs directly (`lib/scripts/build-web.sh`).
- The thread's branch: the one the user says, or the active one (`<type>/<scope>`); base of the flow: `iso-rust`. Remote: `https://github.com/alexsantos-eth/armada-engine`.
- The screenshots and reports of a scripted run (`armada-visual-check`) are output, not code: `lib/scenes/*/` is ignored by git. If they show up in `git status`, they do not go in the commit; a scene worth keeping does (`lib/scenes/<name>.json`).

If the `mcp__remote-devices__*` tools are missing or the computer does not answer, continue on the local machine where the repo is; if the repo is not reachable, stop and tell the user.

## 1. Check the state

On the computer:

```bash
cd $HOME/mnt/armada-engine
git branch --show-current          # the thread's branch (`<type>/<scope>`)
git status --short
git fetch origin iso-rust
git rev-list --left-right --count origin/iso-rust...iso-rust   # <behind> <ahead>
```

Stop and tell the user, without committing, if:

- there is no active branch (detached or without changes);
- there are no changes (`git status` is empty) nor local commits to push;
- `origin/iso-rust` has commits that are not local (`<behind>` > 0): do not pull, rebase or merge on your own; ask;
- a merge, rebase or cherry-pick is half done (`.git/MERGE_HEAD`, `.git/rebase-*`).

If there are only local commits to push and no new change, go to step 5; pushes go through `armada-pull-request`.

## 2. Format with rustfmt

Before reviewing and validating, format the **whole** `lib/` workspace:

```bash
cd $HOME/mnt/armada-engine/lib
cargo fmt --all
cargo fmt --all -- --check        # must come out without differences
```

- It is the only change this skill makes to files (besides the commit), and it always goes in the commit with the rest.
- `cargo fmt --all` may reformat more files than the change touches. Say so in the report and mention it in the commit body (`- apply rustfmt formatting`).
- If `--check` still fails after formatting, stop and say so; do not commit unformatted code.

## 3. Review what goes in

```bash
cd $HOME/mnt/armada-engine
git status --short
git diff --stat HEAD
git ls-files -o --exclude-standard     # new files
```

- **Secrets:** `.env*` files, keys (`*.pem`, `*.key`, `id_*`), credentials and tokens never go in. If one shows up as modified or new, leave it out of the commit and say so. Also look through the diff for keys pasted in the code (`api_key`, `secret`, `token`, `-----BEGIN`); if you find one, stop and ask.
- **Artifacts:** `lib/dist/`, `lib/target/`, `lib/.venv/`, `lib/saves/armada_save.json`, `graphify-out/` and `.DS_Store` never go in (they should be ignored; if not, say so).
- Read the whole diff: you need it for the message (formatting-only changes are summed up, not described one by one).

## 4. Validate

In `lib/`, everything has to pass:

```bash
cd $HOME/mnt/armada-engine/lib
cargo fmt --all -- --check
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo clippy --workspace --all-targets --locked -- -D warnings
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo test --workspace --locked
SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk cargo build --release --locked --target wasm32-unknown-unknown --bin iso-core
```

- `cargo fmt --all -- --check` without differences;
- `cargo clippy` without errors or warnings (`-D warnings`);
- `cargo test --workspace --locked` with every test green (the expected number of tests in the `iso` crate grows as they are added; it is not a fixed threshold, but none may fail). What matters is the domain tests and the contract fixtures.
- `cargo build --release --locked --target wasm32-unknown-unknown --bin iso-core` without errors (for the full deployment path, `bash scripts/build-web.sh` builds and packs `dist/` just like the deployment).

If something fails, **do not commit**. Report what failed (test, file and line, or the clippy rule) and stop. Do not fix anything inside this skill: the user decides whether it is fixed with `armada-engine-dev`. Do not add `#[allow]`, lower the clippy bar or silence tests to get through.

## 5. Commit on the computer

Git deletes its own `.lock` files, so before committing ask for permission to delete in the repo with `mcp__remote-devices__device_request_delete_permission` (paths: `["/Users/alex/Desktop/Games/armada-engine"]`), once per session. If it is declined, stop: without that permission the commit leaves `.git/index.lock` behind and breaks git.

Check that the tree has not changed since the validation. Then add only what was reviewed and commit with the message in a file, to keep the line breaks:

```bash
cd $HOME/mnt/armada-engine
git add -A -- . ':!.env*'             # more exclusions if step 3 found them
git diff --cached --stat              # confirm what goes in
git commit -F lib/target/armada-commit-message.txt
git log -1 --format='%h %s'
```

Never use `--amend`, `--no-verify` or `git commit -a` without reviewing, nor touch other branches.

### Message format (always the same)

Conventional Commits, in English:

```text
<type>(<scope>): <summary>

- <what changed and why>
- <what changed and why>

<attribution trailers, if the session provides them>
```

- **type**, one of these (the same CI validates on PRs, `.github/workflows/pr-format.yml`):
  - `feat`: new behaviour (also build and assets);
  - `fix`: a bug fix;
  - `refactor`: a change of structure without a change of behaviour;
  - `perf`: performance;
  - `docs`: only Markdown, comments or skills;
  - `chore`: maintenance without a change of behaviour.
- **scope** (required): the main area touched, in lowercase. It can be an engine module (`iso`, `grid`, `projection`, `paths`, `camera`, `time`, `simulation`, `terrain`, `entities`, `world`, `lighting`, `water`, `player`, `scene_order`, `rendering`, `perf`, `save`, `services`, `assets`), an area (`content`, `assets`, `painted`, `scripts`, `deploy`, `wasm`), or `deps`, `lint`, `format`, `docs`. If it touches several areas, use the dominant one. With two or more independent changes, ask whether they prefer one commit per change and, if so, repeat steps 5 and 6 per group (with a single validation of the whole beforehand).
- **summary:** imperative and lowercase, without a final period, and the whole first line ≤ 72 characters. For example: `add walking dust puffs`, not `Added dust.`.
- **body:** 1 to 6 bullets with `- `, each with what changed and why, at 72 columns. No lists of files nor details the diff already shows. If rustfmt reformatted files outside the change, one bullet says so (`- apply rustfmt formatting`).
- **Breaking change** (for example, it raises `SAVE_SCHEMA_VERSION` or the catalog's `schemaVersion`, or changes a public contract): `!` after the scope (`feat(world)!: …`) and a footer `BREAKING CHANGE: <what breaks>` before the trailers.
- **Trailers:** at the end, after a blank line, the attribution lines the session asks for (for example, `Co-Authored-By: …` and `Codex-Session: …`), if there are any.

Example:

```text
feat(lighting): bake terrain shadows once per chunk

- evaluate the sun horizon per chunk, not per texel
- keep the moving player shadow out of the baked map
```

## 6. The push

The push does not happen here: `armada-pull-request` does it (`git push -u origin <branch>`). This skill never pushes to `iso-rust`.

## Final report

Short:

1. The commit: short hash and the first line of the message (and the body, if the user has not seen it).
2. Formatting: how many files rustfmt reformatted (or that it was not needed).
3. Validation: fmt, clippy, tests (how many) and WASM build.
4. Push: not done here; `armada-pull-request` does it (branch and range of commits).
5. What was left out of the commit (secrets, artifacts) and why.

## Limits

- One commit per invocation. Later changes need another invocation.
- No push to `iso-rust`: `armada-pull-request` pushes. No new branches, tags, merges, rebases, `reset` or `--force`.
- Do not modify code, tests or configuration from this skill, except for the formatting rustfmt applies in step 2.
- Do not revert the user's changes nor discard files that do not go in the commit: leave them as they are.
