#!/usr/bin/env bash
# Builds the browser version of the Rust client and assembles the static site
# that gets published (the build of .github/workflows/deploy-cloudflare.yml, and the one to serve locally).
#
# It needs rustup, cargo and a plain python3, and no Node. The asset atlas is NOT rebuilt here, because that needs
# Pillow and NumPy (see build-atlas.sh); content/ is committed instead, and the site just copies it.
#
# Steps:
#   1. Install the toolchain rust-toolchain.toml pins, with its wasm32 target.
#      A fresh runner has rustup but no pinned toolchain, so this is what makes the
#      build work there; locally it is a no-op.
#   2. Compile the client to WebAssembly (release, locked).
#   3. Put the site together with the engine's iso_web, as site.json says: the page (also at maker/index.html, the world
#      editor, and at space/index.html, the space minigame), its scripts, content/, the .wasm and the PWA files.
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
PYTHONDONTWRITEBYTECODE=1 PYTHONPATH=../engine/tools python3 -m iso_web build site.json --out "$out_dir"
