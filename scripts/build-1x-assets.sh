#!/usr/bin/env bash
# Regenerate the Windows 1x GUI assets from the 2x design assets.
# Requires ImageMagick (`magick`) and the original gui/app/assets/ui + spot dirs.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
ASSETS="$ROOT/gui/app/assets"
UI="$ASSETS/ui"
UI1="$ASSETS/ui_1x"
SPOT="$ASSETS/spot"
SPOT1="$ASSETS/spot_1x"

rm -rf "$UI1" "$SPOT1"
mkdir -p "$UI1/k1" "$UI1/k3" "$SPOT1"

magick "$UI/background_2x.webp" -resize 1024x640! -quality 95 "$UI1/background.webp"
for f in "$UI"/k1/*.webp; do
  magick "$f" -resize 50% -quality 95 "$UI1/k1/$(basename "$f")"
done
for f in "$UI"/k3/*.webp; do
  magick "$f" -resize 50% -quality 95 "$UI1/k3/$(basename "$f")"
done
for f in "$UI"/k2_*.webp "$UI"/toggle_*.webp; do
  magick "$f" -resize 50% -quality 95 "$UI1/$(basename "$f")"
done
for f in "$SPOT"/*.webp; do
  magick "$f" -resize 1024x640! -quality 95 "$SPOT1/$(basename "$f")"
done

echo "1x GUI assets:"
identify -format '  %f %wx%h\n' "$UI1/background.webp" "$UI1/k1/000.webp" "$UI1/k2_00.webp" "$UI1/toggle_0.webp" "$SPOT1/12AX7.webp"
