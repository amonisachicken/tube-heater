#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
FRAMEWORK="${RUSTOM_ROOT:-$ROOT/../.deps/rustomp}"
if [ ! -f "$FRAMEWORK/Cargo.toml" ]; then
  echo "找不到 rustomp 框架：$FRAMEWORK（设 RUSTOM_ROOT=...）" >&2
  exit 1
fi

cargo run --quiet --manifest-path "$FRAMEWORK/Cargo.toml" -p rustomp-gen -- "$ROOT"

# Windows uses 1x GUI assets; reapply the selection patch after regeneration.
python3 "$ROOT/scripts/patch-windows-assets.py" "$ROOT"

python3 - "$ROOT/plugin/src/generated/plugin_impl.rs" <<'PY'
from pathlib import Path
import sys
p = Path(sys.argv[1])
s = p.read_text()
if "use crate::adaptive::AdaptiveEngine as Engine;" not in s:
    if "use rustomp_dsp::Engine;" not in s:
        raise SystemExit("generated plugin_impl.rs 中找不到 Engine 导入")
    s = s.replace(
        "use rustomp_dsp::Engine;",
        "// 项目补丁：自适应过采样（见 plugin/src/adaptive.rs）。重新生成后需重贴此行。\n"
        "use crate::adaptive::AdaptiveEngine as Engine;",
    )
    p.write_text(s)
    print("adaptive Engine import reapplied")
PY

cargo test -p tube-heater --lib generated_plugin_uses_adaptive_engine
