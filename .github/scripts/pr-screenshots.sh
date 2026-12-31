#!/usr/bin/env bash
# Runs the scripted scenes chosen for a pull request and gathers their shots.
#
#   pr-screenshots.sh <binary> <out-dir> <scene-list>
#
# <scene-list> is a file with one scene path per line, relative to lib/ (what
# select-pr-scenes.sh prints): only the scenes tied to the code the PR changes.
#
# Each scene is copied into its own folder under <out-dir>, so its `out` lands there too.
# The run never fails on a scene: a scene that crashes or times out is listed in
# <out-dir>/summary.md and the rest still run. The script exits non-zero only when no scene
# produced a single PNG.
set -uo pipefail

binary="$(realpath "$1")"
out="$(mkdir -p "$2" && realpath "$2")"
list="$(realpath "$3")"
repo="$(git rev-parse --show-toplevel)"
scene_timeout="${SCENE_TIMEOUT:-300}"

cd "$repo/lib" || exit 1

scenes=()
while IFS= read -r scene; do
  [[ -f "$scene" ]] && scenes+=("$scene")
done <"$list"

summary="$out/summary.md"
: >"$summary"
total=0

for scene in "${scenes[@]}"; do
  name="$(basename "$scene" .json)"
  dir="$out/$name"
  mkdir -p "$dir"
  cp "$scene" "$dir/scene.json"

  echo "::group::scene $name"
  started=$SECONDS
  # The game reads its content from the CWD (lib/), so it runs from here.
  timeout "$scene_timeout" xvfb-run -a -s "-screen 0 1600x1000x24" \
    "$binary" --scene "$dir/scene.json" >"$dir/run.log" 2>&1
  status=$?
  elapsed=$((SECONDS - started))
  grep -v -e 'Audio thread died' -e '^ALSA lib' -e 'PCM device' "$dir/run.log" | tail -n 40
  echo "::endgroup::"

  shots=$(find "$dir" -name '*.png' | wc -l)
  total=$((total + shots))
  notes=""
  report="$(find "$dir" -name report.json | head -n 1)"
  if [[ -n "$report" ]]; then
    notes="$(python3 -c 'import json,sys; print("; ".join(json.load(open(sys.argv[1])).get("notes", [])))' "$report" 2>/dev/null)"
  fi
  if ((status == 124)); then
    verdict="⏱️ tiempo agotado tras ${scene_timeout}s"
  elif ((status != 0)); then
    verdict="❌ terminó con código $status"
  else
    verdict="✅ ok"
  fi
  printf '| `%s` | %s | %d | %ds | %s |\n' "$name" "$verdict" "$shots" "$elapsed" "${notes:-}" >>"$summary"
done

if ((total == 0)); then
  echo "😕 ninguna escena produjo capturas" >&2
  exit 1
fi
