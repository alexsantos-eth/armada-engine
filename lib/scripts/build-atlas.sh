#!/usr/bin/env bash
# Builds the asset atlas from the asset tree:
#   assets/         one folder per sprite, assets/<category>/<name>/, holding its sprite.png, its
#                   normal.png and its data.json (and, for an entity, the parts.json of
#                   the pieces it is built from): the terrain, the entities and the fixed sprites
#                   (clouds, shadows). The player's sheets (generated from the 3D model,
#                   artifacts/vox/player/) have their grid beside them as <folder>/<sheet>.json.
#
# Steps:
#   1. Scale every PNG under the root to the shared resolution with PIL (and cut the player's
#      sheets cell by cell).
#   2. Compile and run the pack_atlas tool to pack them into the pages content/images/atlas.png,
#      atlas-1.png... (each within the GPU texture limit), one texture per sheet beside them, and generate
#      content/json/assets.manifest.json.
#   2b. Spread each sprite's edge colour into the empty texels around it (scripts/bleed-atlas.py), so
#      linear filtering leaves no dark fringe along the silhouettes.
#   3. Pack the normal maps that sit beside the sprites (normal.png in each asset's folder) into
#      the atlas pages, under the colour of each page at half the size (scripts/pack-normals.py).
#   3b. Pack the same artwork again at half size, for phones, into content/images/lite/ and
#      content/json/assets.lite.json (scripts/lite-atlas.py).
#   4. Copy the baked cloud shadow pattern into content/images/cloud-shadow.png. It is not
#      packed as anything the artwork asks for; the packer trims every sprite's transparent
#      border, and a trimmed pattern no longer tiles (see iso_engine::scene::CloudShadows).
#   5. Copy the display font (assets/fonts/) into content/fonts/, where the game loads it from.
#
# Requires: a Python with Pillow and NumPy. Point PYTHON=/path/to/python at one if yours is not on
# the list. Run from anywhere: lib/scripts/build-atlas.sh

set -euo pipefail

script_dir="$(cd "$(dirname "$0")" && pwd)"
cd "$script_dir/.."

compatible_sdk=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
if [[ "$(uname -s)" == Darwin && -z "${SDKROOT:-}" && -d "$compatible_sdk" ]]; then
  export SDKROOT="$compatible_sdk"
fi

asset_roots=(assets)
# The roots pack_atlas looks the sprites up in: the tree's own parent, so the paths it builds
# (/assets/…) resolve on disk.
pack_roots=(.)
tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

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

echo "Rasterizing PNGs with Pillow ($("$python" -V 2>&1), $(command -v "$python"))..."
for root in "${asset_roots[@]}"; do
  "$python" scripts/rasterize.py "$root" "$tmp_dir"
done
echo "Done rasterizing."

echo "Compiling pack_atlas..."
cargo build --bin pack_atlas --quiet

echo "Packing atlas..."
rm -f content/images/atlas-[0-9]*.png content/images/atlas-normals.png
./target/debug/pack_atlas "$tmp_dir" content/images/atlas.png content/json/assets.manifest.json "${pack_roots[@]}"

echo "Bleeding the sprite edges..."
"$python" scripts/bleed-atlas.py content/images/atlas.png

echo "Packing the normal maps..."
"$python" scripts/pack-normals.py "$tmp_dir" content/json/assets.manifest.json content/images/atlas.png

echo "Packing the half-size artwork for phones..."
"$python" scripts/lite-atlas.py content/json/assets.manifest.json content/images/atlas.png content/images/lite content/json/assets.lite.json

echo "Copying the cloud shadow pattern..."
mkdir -p content/images
cp "assets/cloud/cloud-shadow/sprite.png" content/images/cloud-shadow.png

echo "Copying the display font..."
mkdir -p content/fonts
cp assets/fonts/Fredoka-Bold.ttf content/fonts/Fredoka-Bold.ttf

echo "Done. Atlas pages: content/images/atlas*.png, sheets: content/player_*.png, clouds: content/images/cloud-shadow.png, manifest: content/json/assets.manifest.json"
