#!/usr/bin/env bash
# Builds the browser version of the Rust client and assembles the static site
# that gets published (Netlify's build command, and the one to serve locally).
#
# It needs no Node and no Python: only rustup and cargo, which Netlify's build
# image preinstalls. The asset atlas is NOT rebuilt here, because that needs
# python3 with cairosvg and the native pack_atlas binary (see build-atlas.sh);
# content/ is committed instead, and this script just copies it.
#
# Steps:
#   1. Install the toolchain rust-toolchain.toml pins, with its wasm32 target.
#      Netlify ships rustup and cargo but no toolchain at all, so this is what
#      makes the build work there; locally it is a no-op.
#   2. Compile the client to WebAssembly (release, locked).
#   3. Copy the loader page, its adapter, the UI kit (web/ui/), content/, the .wasm and the
#      PWA files (manifest.json, sw.js, icons/) into the output directory.
#   4. Emit the same loader page also at playground/index.html, maker/index.html and
#      space/index.html: `/playground` is the development surface with the GUI, `/maker`
#      is the world editor over one flat chunk, `/space` is the space minigame that lands
#      in the game, and `/` paints no GUI at all. The page's
#      <base href="/"> makes every relative URL resolve against the site root, so the
#      copies share the same .wasm and content/.
#
# Run from anywhere: lib/scripts/build-web.sh [output-dir]   (default: dist)

set -euo pipefail

script_dir="$(cd "$(dirname "$0")" && pwd)"
cd "$script_dir/.."

out_dir="${1:-dist}"
target=wasm32-unknown-unknown

compatible_sdk=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
if [[ "$(uname -s)" == Darwin && -z "${SDKROOT:-}" && -d "$compatible_sdk" ]]; then
  export SDKROOT="$compatible_sdk"
fi

echo "==> Toolchain"
rustup toolchain install --no-self-update
rustup target add "$target"
cargo --version
rustc --version

echo "==> Compiling the client to WebAssembly"
cargo build --release --locked --target "$target" --bin iso-core

echo "==> Assembling $out_dir"
rm -rf "$out_dir"
mkdir -p "$out_dir"
cp web/index.html "$out_dir/index.html"
for route in playground maker space; do
  mkdir -p "$out_dir/$route"
  cp web/index.html "$out_dir/$route/index.html"
done
cp web/mq_js_bundle.js "$out_dir/mq_js_bundle.js"
cp web/adapter.js "$out_dir/adapter.js"
cp web/audio-unlock.js "$out_dir/audio-unlock.js"
cp -R content "$out_dir/content"
cp "target/$target/release/iso-core.wasm" "$out_dir/iso-core.wasm"
cp web/manifest.json "$out_dir/manifest.json"
# The service worker keeps one cache per deploy; the build id is what tells two deploys apart.
build_id="${COMMIT_REF:-$(git rev-parse --short HEAD 2>/dev/null || true)}-$(date +%s)"
sed "s/__BUILD_ID__/$build_id/" web/sw.js > "$out_dir/sw.js"
mkdir -p "$out_dir/loading"
cp assets/ui/loading-video/loading.mp4 assets/ui/loading-video/poster.jpg "$out_dir/loading/"
cp -R web/icons "$out_dir/icons"
cp -R web/ui "$out_dir/ui"

echo "==> Done"
du -h -d 1 "$out_dir" | sort -h
