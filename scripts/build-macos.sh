#!/usr/bin/env bash
# Build universal macOS VST3/CLAP + AUv2 with the rustomp-mac-plugin packer.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
: "${RUSTOM_MAC_PACKER:?set RUSTOM_MAC_PACKER to a rustomp-mac-plugin checkout}"
: "${RUSTOM_ROOT:?set RUSTOM_ROOT to a rustomp checkout (v0.1.5)}"
"$RUSTOM_MAC_PACKER/pack.sh" "$ROOT" --no-install
mkdir -p "$ROOT/dist/macos"
cp -a "$RUSTOM_MAC_PACKER"/build/au-*/*.component "$ROOT/dist/macos/" 2>/dev/null || true
cp -a "$ROOT"/target/bundled/*.vst3 "$ROOT"/target/bundled/*.clap "$ROOT/dist/macos/" 2>/dev/null || true
echo "macOS bundles: $ROOT/dist/macos and $RUSTOM_MAC_PACKER/build"
