#!/usr/bin/env bash
# Picks which tests a pull request runs: only those of the Rust modules whose files it changes.
#
#   select-tests.sh <base-ref>      files changed since <base-ref> (git diff base...HEAD)
#   select-tests.sh -               the list of changed files on stdin (for trying it out)
#
# Prints `mode=<full|filtered|none>` and, for `filtered`, `filters=<f1> <f2> ...`: libtest filters to
# pass after `--` (`cargo test --workspace -- $filters`). The caller decides when selection applies
# at all: a push to iso-rust and a PR labelled `full-test` always run everything.
#   full      a change that can break any test: the entry points (main.rs, lib.rs), the engine submodule,
#             game data, assets,
#             the content bundle, the iso integration tests, or the CI workflows themselves;
#   filtered  Rust sources only: `lib/src/a/b.rs` or its `b.test.rs` -> filter `a::b::`; a `mod.rs`
#             stands for its folder. Client sources also pull in the real-OpenGL suite
#             (`rendering::gpu_check`), the only test that plays whole scenes;
#   none      nothing a test can see changed (docs, scenes, scripts, version bumps).
# Cargo.toml / Cargo.lock do not trigger a full run: every delivery bumps a version in them.
set -uo pipefail

base="${1:-}"
[[ -n "$base" ]] || { echo "usage: select-tests.sh <base-ref>|-" >&2; exit 64; }

if [[ "$base" == "-" ]]; then
  files="$(cat)"
else
  repo="$(git rev-parse --show-toplevel)" && cd "$repo" || exit 1
  files="$(git diff --name-only --diff-filter=ACMRD "$base"...HEAD)"
fi

declare -A filters=()
full=0
client=0
while IFS= read -r file; do
  [[ -n "$file" ]] || continue
  case "$file" in
    lib/src/main.rs | lib/crates/iso/src/lib.rs | lib/build.rs | lib/crates/iso/tests/* | \
      engine | .gitmodules | lib/data/* | lib/assets/* | lib/content/* | \
      .github/workflows/ci.yml | .github/workflows/tests-quality.yml | .github/scripts/select-tests.sh)
      full=1 ;;
    lib/src/*.rs | lib/crates/iso/src/*.rs)
      path="${file#lib/crates/iso/src/}"
      if [[ "$path" == "$file" ]]; then
        path="${file#lib/src/}"
        client=1
      fi
      path="${path%.test.rs}"
      path="${path%.rs}"
      path="${path%/mod}"
      [[ "$path" == "mod" ]] && continue
      filters["${path//\//::}::"]=1
      ;;
  esac
done <<<"$files"

if ((full)); then
  echo "mode=full"
elif ((${#filters[@]})); then
  ((client)) && filters["rendering::gpu_check"]=1
  echo "mode=filtered"
  echo "filters=$(printf '%s\n' "${!filters[@]}" | sort | tr '\n' ' ' | sed 's/ $//')"
else
  echo "mode=none"
fi
