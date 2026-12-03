#!/usr/bin/env python3
"""Select 1x GUI assets on Windows after rustomp-gen regenerates the tables.

The editor is designed against 2x assets for macOS Retina, but Windows hosts
commonly render at 1x logical scale. Keeping the same 2x textures there makes
the tiles/background display at their native 2x size while the widget boxes
stay 1x (the "enlarged region patches" bug). This script changes only the
generated asset tables; it does not touch DSP/editor logic.
"""

from pathlib import Path
import re
import sys

ROOT = Path(sys.argv[1] if len(sys.argv) > 1 else Path(__file__).resolve().parent.parent)

TABLES = [
    (
        ROOT / "plugin/src/gui_shared/frames.rs",
        "../../../gui/app/assets/ui",
        "../../../gui/app/assets/ui_1x",
        "../../../gui/app/assets/spot",
        "../../../gui/app/assets/spot_1x",
    ),
    (
        ROOT / "gui/app/src/frames.rs",
        "../assets/ui",
        "../assets/ui_1x",
        "../assets/spot",
        "../assets/spot_1x",
    ),
]

MARKER = "// Project patch: Windows uses 1x GUI assets"


def patch(path: Path, ui_prefix: str, ui_1x: str, spot_prefix: str, spot_1x: str) -> None:
    text = path.read_text()
    if MARKER in text:
        return

    macros = f'''{MARKER} so logical widget boxes and
// texture pixels match at typical Windows display scaling. Other platforms
// keep the 2x assets for Retina.
#[cfg(target_os = "windows")]
macro_rules! ui_asset {{
    ($path:literal) => {{
        include_bytes!(concat!("{ui_1x}/", $path))
    }};
}}
#[cfg(not(target_os = "windows"))]
macro_rules! ui_asset {{
    ($path:literal) => {{
        include_bytes!(concat!("{ui_prefix}/", $path))
    }};
}}
#[cfg(target_os = "windows")]
macro_rules! spot_asset {{
    ($path:literal) => {{
        include_bytes!(concat!("{spot_1x}/", $path))
    }};
}}
#[cfg(not(target_os = "windows"))]
macro_rules! spot_asset {{
    ($path:literal) => {{
        include_bytes!(concat!("{spot_prefix}/", $path))
    }};
}}

'''
    anchor = "pub static BACKGROUND"
    if anchor not in text:
        raise SystemExit(f"{path}: no BACKGROUND table")
    text = text.replace(anchor, macros + anchor, 1)

    old_bg = f'pub static BACKGROUND: &[u8] = include_bytes!("{ui_prefix}/background_2x.webp");'
    new_bg = (
        f'#[cfg(target_os = "windows")]\n'
        f'pub static BACKGROUND: &[u8] = include_bytes!("{ui_1x}/background.webp");\n'
        f'#[cfg(not(target_os = "windows"))]\n'
        f'pub static BACKGROUND: &[u8] = include_bytes!("{ui_prefix}/background_2x.webp");'
    )
    if old_bg not in text:
        raise SystemExit(f"{path}: background path not found")
    text = text.replace(old_bg, new_bg, 1)

    text = re.sub(
        r'include_bytes!\("' + re.escape(ui_prefix) + r'/((?:k1|k3)/[^"]+|k2_[^"]+|toggle_[^"]+)"\)',
        lambda m: f'ui_asset!("{m.group(1)}")',
        text,
    )
    text = re.sub(
        r'include_bytes!\("' + re.escape(spot_prefix) + r'/([^"]+)"\)',
        lambda m: f'spot_asset!("{m.group(1)}")',
        text,
    )
    path.write_text(text)
    print(f"patched {path}")


for args in TABLES:
    patch(*args)
