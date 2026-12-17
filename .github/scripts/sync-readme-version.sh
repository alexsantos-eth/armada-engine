#!/usr/bin/env bash
# Keeps the version rows of the root README.md in sync with Cargo:
#   "Juego (iso-core)"                -> lib/Cargo.toml
#   "Dominio sin gráficos (`iso`)"    -> lib/crates/iso/Cargo.toml
#
# Usage:
#   bash .github/scripts/sync-readme-version.sh          # edit README.md if out of date
#   bash .github/scripts/sync-readme-version.sh --check  # exit 1 if out of date, no edits
#
# .github/workflows/update-readme.yml runs the script on every push and commits
# + pushes the result back, so the README is always current.
set -euo pipefail

cd "$(dirname "$0")/../.."

readme="README.md"
stale=0

# sync_row <row label> <Cargo.toml>
sync_row() {
  local label="$1" manifest="$2" version row current after tmp
  version="$(awk -F'"' '/^version = /{print $2; exit}' "$manifest")"
  if [[ -z "$version" ]]; then
    echo "error: no version line found in $manifest" >&2
    exit 1
  fi
  row="$(grep -nF "$label" "$readme" | cut -d: -f1 | head -n 1 || true)"
  if [[ -z "$row" ]]; then
    echo "error: row '$label' not found in $readme" >&2
    exit 1
  fi
  current="$(sed -n "${row}p" "$readme" | grep -oE '[0-9]+[.][0-9]+[.][0-9]+' | head -n 1 || true)"
  if [[ -z "$current" ]]; then
    echo "error: row '$label' in $readme has no version number" >&2
    exit 1
  fi
  if [[ "$current" == "$version" ]]; then
    echo "README.md is up to date ($label ${version})"
    return
  fi
  if [[ "$CHECK" == "1" ]]; then
    echo "README.md is stale: '$label' shows ${current}, $manifest has ${version}" >&2
    stale=1
    return
  fi
  tmp="${readme}.tmp"
  sed "${row}s/[0-9][0-9]*[.][0-9][0-9]*[.][0-9][0-9]*/${version}/" "$readme" >"$tmp"
  cat "$tmp" >"$readme"
  rm -f "$tmp"
  after="$(sed -n "${row}p" "$readme" | grep -oE '[0-9]+[.][0-9]+[.][0-9]+' | head -n 1 || true)"
  if [[ "$after" != "$version" ]]; then
    echo "error: could not write version ${version} into $readme (line ${row})" >&2
    exit 1
  fi
  echo "README.md updated: $label ${current} -> ${version}"
}

CHECK=0
[[ "${1:-}" == "--check" ]] && CHECK=1

sync_row "Juego (iso-core)" lib/Cargo.toml
sync_row 'Dominio sin gráficos (`iso`)' lib/crates/iso/Cargo.toml
exit "$stale"
