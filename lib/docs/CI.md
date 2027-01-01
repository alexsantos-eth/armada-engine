# Required CI

`.github/workflows/ci.yml` runs, on every PR into `iso-rust` (and on every push to `iso-rust`), the
same checks as the `armada-commit` skill:

| Job | Command (from `lib/`) |
| --- | --- |
| `rustfmt` | `cargo fmt --all -- --check` |
| `clippy (native)` | `cargo clippy --workspace --all-targets --locked -- -D warnings` |
| `clippy (wasm32)` | `cargo clippy --workspace --target wasm32-unknown-unknown --locked -- -D warnings` |
| `tests` | `xvfb-run -a cargo test --workspace --locked -- <filters>` (Mesa llvmpipe provides OpenGL for the `rendering::gpu_check` checks; `ARMADA_GPU_REQUIRED=1` makes them mandatory). A PR runs only the tests of the modules it changes; see "Which tests run" |
| `wasm build` | `cargo build --release --locked --target wasm32-unknown-unknown --bin iso-core` |
| `CI` | Fails when any of the above fails, is cancelled or is skipped. |

It does not start the game or take screenshots (that is `pr-screenshots.yml`), so it takes a few minutes.
The toolchain comes from `lib/rust-toolchain.toml` and the cache from `Swatinem/rust-cache`.

Tests do not run on WebAssembly: `wasm32-unknown-unknown` has no runner without
`wasm-bindgen`, and Macroquad does not use it. Instead, clippy and the release build check that the
code that only compiles for the web (`#[cfg(target_arch = "wasm32")]`) still compiles and links
just as in the deployment.

The engine (`engine/`) is a submodule: the checkouts that compile carry `submodules: true`. Its tests, its
coverage and its docs are validated by the CI of its own repo; here they do not count for `COVERAGE_MIN`.

## Which tests run

`tests` and `Coverage` do not run everything on every PR:

- **Optimised dependencies:** `[profile.dev.package."*"]` in `lib/Cargo.toml` compiles external libraries with `opt-level = 2` in tests too. The `gpu_check` scenes spend nearly all their time reading PNGs: without this each one takes about six times longer and the `tests` check reaches its 30-minute limit.
- **PR into `iso-rust`:** only the tests of the modules whose `.rs` (or `.test.rs`) it changes. The script `.github/scripts/select-tests.sh` turns `lib/src/a/b.rs` into the filter `a::b::` (a `mod.rs` stands for its folder). If it touches client code (`lib/src/`), it also adds `rendering::gpu_check`, the only test that plays whole scenes.
- **`full-test` label:** with it the PR runs every test (adding or removing the label runs CI again).
- **Every push to `iso-rust` (each merge):** every test and the coverage floor.
- **Everything also runs** when the PR moves the engine (`engine`, the submodule) or touches `main.rs`, `lib.rs`, `build.rs`, `lib/data/`, `lib/assets/`, `lib/content/`, the `iso` integration tests or these workflows. Docs, scenes, scripts and version bumps (`Cargo.toml`/`Cargo.lock`) do not trigger tests.
- **Coverage on a PR without the label:** measures only those tests: the table of changed files still appears, but there is no workspace figure and no floor. The floor (`COVERAGE_MIN`) is only enforced with `full-test` and on `iso-rust`.

To try the selection locally: `printf '%s\n' lib/src/game/frame.rs | .github/scripts/select-tests.sh -`.

## Commit and title format (`Format`)

`.github/workflows/pr-format.yml` runs on every PR into `iso-rust` (also when the title is edited)
and fails when the PR title or the subject of a commit is not
`<feat|fix|docs|refactor|perf|chore>(<scope>): <description>`; merge commits are
skipped. The rules live in `.github/scripts/check-pr-format.sh` (it can run locally) and the
branch and PR flow in the `armada-pull-request` skill. It is a check apart from `CI`: for it
to block the merge, add `Format` to the required checks of the branch rule too.

## Making it required

A workflow cannot mark itself as required: that is a branch rule, set by
someone with admin permissions on the repo. Requiring **one** check is enough, `CI`, which sums up
the others; that way jobs can be added or removed without touching the rule.

The check must have run at least once for GitHub to offer it in the list (the PR
that adds this workflow already runs it).

### From the web

1. *Settings → Rules → Rulesets → New ruleset → New branch ruleset*.
2. Name: `iso-rust`; *Enforcement status*: **Active**.
3. *Target branches → Add target → Include by pattern*: `iso-rust`.
4. Turn on **Require status checks to pass** → *Add checks* → search for `CI` and pick the one from
   *GitHub Actions*. Optional: **Require branches to be up to date before merging**.
5. Turn on **Require a pull request before merging** if it is not on yet.
6. *Create*.

(*Settings → Branches → Add classic branch protection rule* does the same: pattern
`iso-rust`, *Require status checks to pass before merging*, check `CI`.)

### With `gh`

```bash
gh api -X POST repos/alexsantos-eth/armada-engine/rulesets --input - <<'EOF'
{
  "name": "iso-rust",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["refs/heads/iso-rust"], "exclude": [] } },
  "rules": [
    { "type": "pull_request", "parameters": {
        "required_approving_review_count": 0, "dismiss_stale_reviews_on_push": false,
        "require_code_owner_review": false, "require_last_push_approval": false,
        "required_review_thread_resolution": false } },
    { "type": "required_status_checks", "parameters": {
        "strict_required_status_checks_policy": false,
        "required_status_checks": [ { "context": "CI", "integration_id": 15368 },
                                    { "context": "Format", "integration_id": 15368 } ] } }
  ]
}
EOF
```

`15368` is the GitHub Actions app; it ties the check to that source, so nobody can
satisfy it with a status set by hand.

## When it fails

- **rustfmt:** run `cargo fmt --all` in `lib/` and commit the result.
- **clippy:** fix the warning; it is not silenced with `#[allow]` unless there is a reason written
  next to it.
- **wasm:** it is nearly always native code (`std::fs`, threads, `std::time::Instant`) used outside
  a `#[cfg(not(target_arch = "wasm32"))]`.

## Tests (`Tests layout`, `Code Docs` and `Coverage`)

`.github/workflows/tests-quality.yml` runs on every PR into `iso-rust` and adds three checks (add them
to the branch rule too):

- `Tests layout` (`.github/scripts/check-tests-layout.sh`, it can run locally): every `<name>.rs`
  in `lib/` has its `<name>.test.rs` next to it; no `.rs` carries inline tests (`#[test]`,
  `mod tests { … }`; only the hook `#[cfg(test)] #[path = "<name>.test.rs"] mod tests;` is allowed);
  `mod.rs` only re-exports. Exempt from the first rule: `mod.rs` (barrel), `lib.rs`, `main.rs`,
  `build.rs` and the integration tests in `tests/`. The current debt is in
  `.github/tests-layout-allowlist.txt` and can only shrink (a stale entry fails).
- `Code Docs` (`python3 -I .github/scripts/check-code-docs.py [--base origin/iso-rust]`, it can run
  locally): in the code of `lib/` (without `*.test.rs`) a comment is a **single-line** `///` (110
  characters at most) right above its constant, function, method, type, field or variant; `//`,
  trailing comments and `//!` are not allowed. Every module folder (with a `mod.rs`) has its `mod.md`, and
  with `--base` (on PRs) a code change, not just comments, in a `.rs` of the folder requires
  touching its `mod.md` too: that is where what the module does and its API catalog live.
- `Coverage` (comments a table on the PR with the coverage of the changed files, edited on every push): `cargo llvm-cov` over the workspace (without `*.test.rs` or `tests/`); the percentage of
  lines must be above the workflow's `COVERAGE_MIN`. The goal is 90; today the floor is 92 and it goes up as tests land.
