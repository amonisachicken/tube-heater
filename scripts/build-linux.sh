#!/usr/bin/env bash
# Build Linux VST3 + CLAP bundles for both variants into dist/linux/.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if ! command -v cargo >/dev/null; then
  echo "需要 Rust/cargo" >&2
  exit 1
fi
if ! command -v cargo-nih-plug >/dev/null 2>&1 && [ ! -x "$HOME/.cargo/bin/cargo-nih-plug" ]; then
  echo "需要 cargo-nih-plug：cargo install --git https://github.com/robbert-vdh/nih-plug.git --rev de42101 cargo-nih-plug --locked" >&2
  exit 1
fi

OUT="$ROOT/dist/linux"
rm -rf "$OUT"
mkdir -p "$OUT"

for variant in mono stereo; do
  if [ "$variant" = mono ]; then
    name="Tube Heater Mono"
  else
    name="Tube Heater Stereo"
  fi
  cat > "$ROOT/bundler.toml" <<TOML
["tube-heater"]
name = "$name"
TOML
  cargo nih-plug bundle tube-heater --release --features "$variant"
  cp -a "$ROOT/target/bundled/$name.clap" "$OUT/"
  cp -a "$ROOT/target/bundled/$name.vst3" "$OUT/"
done
rm -f "$ROOT/bundler.toml"
echo "Linux bundles: $OUT"
