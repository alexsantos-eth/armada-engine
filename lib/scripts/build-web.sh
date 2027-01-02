#!/usr/bin/env bash
# Builds the browser version of the Rust client and assembles the static site
# that gets published (the build of .github/workflows/deploy-cloudflare.yml, and the one to serve locally).
#
# It needs no Node and no Python: only rustup and cargo. The asset atlas is NOT rebuilt here, because that needs
# python3 with cairosvg and the native pack_atlas binary (see build-atlas.sh);
# content/ is committed instead, and this script just copies it.
#
# Steps:
#   1. Install the toolchain rust-toolchain.toml pins, with its wasm32 target.
#      A fresh runner has rustup but no pinned toolchain, so this is what makes the
#      build work there; locally it is a no-op.
#   2. Compile the client to WebAssembly (release, locked).
#   3. Copy the loader page, its adapter, the engine's iso-engine-audio.js, the UI kit (web/ui/), content/, the .wasm and the
#      PWA files (manifest.json, sw.js, icons/, splash/) into the output directory.
#   4. Emit the same loader page also at maker/index.html and space/index.html: `/maker`
#      is the world editor over one flat chunk (it can also start a world from a seed),
#      `/space` is the space minigame that lands in the game, and `/` is the plain game. The page's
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
for route in maker space; do
  mkdir -p "$out_dir/$route"
  cp web/index.html "$out_dir/$route/index.html"
done
cp web/mq_js_bundle.js "$out_dir/mq_js_bundle.js"
cp web/adapter.js "$out_dir/adapter.js"
cp ../engine/crates/iso-engine/web/iso-engine-audio.js "$out_dir/iso-engine-audio.js"
cp web/cloud-config.js "$out_dir/cloud-config.js"
cp web/cloud-save.js "$out_dir/cloud-save.js"
cp -R content "$out_dir/content"
cp "target/$target/release/iso-core.wasm" "$out_dir/iso-core.wasm"
cp web/manifest.json "$out_dir/manifest.json"
cp web/_headers "$out_dir/_headers"
cp web/sw.js "$out_dir/sw.js"
cp -R web/icons "$out_dir/icons"
cp -R web/splash "$out_dir/splash"
cp -R web/ui "$out_dir/ui"

echo "==> Hashing the files for the service worker"
sha=(sha256sum)
command -v sha256sum >/dev/null || sha=(shasum -a 256)
(
  cd "$out_dir"
  find . -type f ! -name sw.js ! -name _headers ! -name asset-hashes.json ! -path ./index.html \
    ! -path ./maker/index.html ! -path ./space/index.html ! -name manifest.json | LC_ALL=C sort |
    while IFS= read -r file; do
      printf '%s %s\n' "$("${sha[@]}" "$file" | cut -c1-16)" "${file#.}"
    done |
    awk 'BEGIN { printf "{" } { printf "%s\"%s\":\"%s\"", (NR > 1 ? "," : ""), $2, $1 } END { print "}" }'
) > "$out_dir/asset-hashes.json"

echo "==> Done"
du -h -d 1 "$out_dir" | sort -h
