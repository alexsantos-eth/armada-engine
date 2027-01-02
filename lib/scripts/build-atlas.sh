#!/usr/bin/env bash
# Builds the asset atlas from the asset tree:
#   assets/         one folder per sprite, assets/<category>/<name>/, holding its sprite.png, its
#                   normal.png and its data.json (and, for an entity, the parts.json of
#                   the pieces it is built from): the terrain, the entities and the fixed sprites
#                   (clouds, shadows). The player's sheets (generated from the 3D model,
#                   artifacts/vox/player/) have their grid beside them as <folder>/<sheet>.json.
#
# Steps:
#   1. Pack everything with the engine's packer (scripts/pack-assets.py, over engine/tools/iso_assets): the
#      pages content/images/atlas.png, atlas-1.png... with their normals, one texture per sheet beside them,
#      content/json/assets.manifest.json, and the half-size copy for phones in content/images/lite/ and
#      content/json/assets.lite.json.
#   2. Copy the baked cloud shadow pattern into content/images/cloud-shadow.png. It is not
#      packed as anything the artwork asks for; the packer trims every sprite's transparent
#      border, and a trimmed pattern no longer tiles (see iso_engine::scene::CloudShadows).
#   3. Copy the display font (assets/fonts/) into content/fonts/, where the game loads it from.
#
# Requires: the submodule engine/ and a Python with Pillow and NumPy (engine/tools/requirements.txt).
# Point PYTHON=/path/to/python at one if yours is not on the list. Run from anywhere: lib/scripts/build-atlas.sh

set -euo pipefail

script_dir="$(cd "$(dirname "$0")" && pwd)"
cd "$script_dir/.."

pythons=()
if [ -n "${PYTHON:-}" ]; then
  pythons+=("$PYTHON")
fi
pythons+=(".venv/bin/python" python3 /usr/bin/python3)
for minor in 15 14 13 12 11 10 9; do
  pythons+=("python3.$minor")
done

python=""
for candidate in "${pythons[@]}"; do
  command -v "$candidate" >/dev/null 2>&1 || continue
  if "$candidate" -c "import PIL, numpy" >/dev/null 2>&1; then
    python="$candidate"
    break
  fi
done

if [ -z "$python" ]; then
  echo "No Python with Pillow and NumPy found. Set PYTHON=/path/to/python to a Python that has them." >&2
  exit 1
fi

if [ ! -d ../engine/tools/iso_assets ]; then
  echo "The engine is not here: run git submodule update --init engine" >&2
  exit 1
fi

echo "Packing the atlas ($("$python" -V 2>&1), $(command -v "$python"))..."
"$python" scripts/pack-assets.py

echo "Copying the cloud shadow pattern..."
mkdir -p content/images
cp "assets/cloud/cloud-shadow/sprite.png" content/images/cloud-shadow.png

echo "Copying the display font..."
mkdir -p content/fonts
cp assets/fonts/Fredoka-Bold.ttf content/fonts/Fredoka-Bold.ttf

echo "Done. Atlas pages: content/images/atlas*.png, sheets: content/player_*.png, clouds: content/images/cloud-shadow.png, manifest: content/json/assets.manifest.json"
