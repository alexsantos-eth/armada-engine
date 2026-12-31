#!/usr/bin/env bash
# Picks the scenes a pull request is screenshotted with: only those tied to the code it changes.
#
#   select-pr-scenes.sh <base-ref> [map-file]
#
# Prints one scene path per line (relative to lib/), or nothing when no scene applies:
#   1. every lib/scenes/*.json the PR adds or changes;
#   2. every scene mapped from a changed file by .github/pr-screenshots-map.txt;
#   3. the map's `default` scenes when a changed lib/ file (or the engine submodule) matches no rule.
# Files under an `ignore` rule (docs, tests, scripts...) trigger nothing. The syntax is
# documented in the map file itself.
set -uo pipefail

base="${1:-}"
repo="$(git rev-parse --show-toplevel)"
map="${2:-$repo/.github/pr-screenshots-map.txt}"
[[ -n "$base" ]] || exit 0

cd "$repo" || exit 1
declare -A picked=()
ignores=()
defaults=()
rule_paths=()
rule_scenes=()

while IFS= read -r line; do
  line="${line%%#*}"
  [[ "$line" == *"|"* ]] || continue
  key="$(echo "${line%%|*}" | xargs)"
  val="$(echo "${line#*|}" | xargs)"
  case "$key" in
    ignore) ignores+=("$val") ;;
    default) read -ra defaults <<<"$val" ;;
    *) rule_paths+=("$key"); rule_scenes+=("$val") ;;
  esac
done <"$map"

add_scene() {
  local f
  for f in "$repo"/lib/scenes/$1.json; do
    [[ -f "$f" ]] && picked["scenes/$(basename "$f")"]=1
  done
}

unmatched=0
while IFS= read -r file; do
  [[ -n "$file" ]] || continue
  if [[ "$file" == lib/scenes/*.json ]]; then
    [[ -f "$file" ]] && picked["${file#lib/}"]=1
    continue
  fi
  case "$file" in
    lib/* | engine | .github/workflows/pr-screenshots.yml | .github/scripts/*pr-screenshots.sh | \
      .github/scripts/select-pr-scenes.sh | .github/pr-screenshots-map.txt) ;;
    *) continue ;;
  esac
  skip=0
  for pat in "${ignores[@]}"; do
    # shellcheck disable=SC2053
    [[ "$file" == $pat ]] && { skip=1; break; }
  done
  ((skip)) && continue
  hit=0
  for i in "${!rule_paths[@]}"; do
    # shellcheck disable=SC2053
    if [[ "$file" == ${rule_paths[$i]} ]]; then
      hit=1
      for g in ${rule_scenes[$i]}; do add_scene "$g"; done
    fi
  done
  ((hit)) || unmatched=1
done < <(git diff --name-only --diff-filter=ACMRD "$base"...HEAD)

if ((unmatched)); then
  for g in "${defaults[@]}"; do add_scene "$g"; done
fi

((${#picked[@]})) && printf '%s\n' "${!picked[@]}" | sort
exit 0
