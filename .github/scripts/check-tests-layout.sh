#!/usr/bin/env bash
# Test layout rules for the Rust sources under lib/ (run from anywhere):
#   1. every source file `<name>.rs` has its colocated `<name>.test.rs`;
#   2. no source file carries inline tests (`#[test]`, `mod tests { ... }`); the only allowed
#      hook is `#[cfg(test)] #[path = "<name>.test.rs"] mod tests;`;
#   3. `mod.rs` is a barrel: no fn/struct/enum/impl/trait/static/const items, so nothing to test.
# Exempt from rule 1: mod.rs, lib.rs, main.rs, build.rs (barrels / entry points / build script),
# `*.test.rs` themselves and the integration tests under `tests/` (they are tests already).
# Files listed in .github/tests-layout-allowlist.txt (one path per line, relative to the repo
# root, `#` comments) are skipped for rule 1 only, so the debt can only shrink.
set -u
cd "$(git rev-parse --show-toplevel)" || exit 2
allow=.github/tests-layout-allowlist.txt
fail=0
missing=0 inline=0 barrel=0
while IFS= read -r f; do
  base=${f##*/}
  case $base in *.test.rs) continue ;; esac
  case $f in */tests/*) continue ;; esac
  # rule 2
  if bad=$(grep -nE '^\s*#\[test\]|^\s*mod\s+tests\s*\{|^\s*#\[cfg\(test\)\]\s*mod\s+\w+\s*\{' "$f"); then
    while IFS= read -r l; do echo "::error file=$f,line=${l%%:*}::inline test code; move it to the colocated ${base%.rs}.test.rs"; done <<<"$bad"
    inline=$((inline+1)); fail=1
  fi
  case $base in
    mod.rs)
      if bad=$(grep -nE '^\s*(pub(\([a-z]+\))?\s+)?(async\s+)?(unsafe\s+)?(fn|struct|enum|impl|trait|static|const)\b' "$f"); then
        echo "::error file=$f,line=${bad%%:*}::mod.rs must only re-export (barrel); move the code to its own module"
        barrel=$((barrel+1)); fail=1
      fi
      continue ;;
    lib.rs|main.rs|build.rs) continue ;;
  esac
  if [ ! -f "${f%.rs}.test.rs" ]; then
    if [ -f "$allow" ] && grep -qxF "$f" <(sed 's/#.*//;s/[[:space:]]*$//' "$allow"); then continue; fi
    echo "::error file=$f::missing colocated ${base%.rs}.test.rs"
    missing=$((missing+1)); fail=1
  fi
done < <(git ls-files 'lib/*.rs')
# stale allowlist entries (file now has its test or was deleted)
if [ -f "$allow" ]; then
  while IFS= read -r f; do
    [ -z "$f" ] && continue
    if [ ! -f "$f" ] || [ -f "${f%.rs}.test.rs" ]; then
      echo "::error file=$allow::stale entry '$f' (file gone or already has its .test.rs); remove it"; fail=1
    fi
  done < <(sed 's/#.*//;s/[[:space:]]*$//' "$allow")
fi
echo "missing .test.rs: $missing | files with inline tests: $inline | non-barrel mod.rs: $barrel"
exit $fail
