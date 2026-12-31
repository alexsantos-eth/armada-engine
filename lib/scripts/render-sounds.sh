#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
exec npx --yes @alexsantos-eth/armada-sound-export@2 --src music --out content/sounds "$@"
