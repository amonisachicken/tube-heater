# Tube Heater v0.1.1 — Windows GUI hotfix

Released: 2026-12-03 · tag `v0.1.1`

This is a **Windows-only hotfix** for the editor scaling issue reported in
FL Studio 26 with the VST3/CLAP builds.

## What changed

The GUI design assets are 2x for Retina macOS, while the widget boxes are 1x.
On Windows at 1x display scaling the 2x background/tile textures were rendered
at their native size, producing enlarged and misaligned rectangular patches
behind the controls.

Windows now uses a dedicated 1x GUI asset set:

- background 1024×640;
- K1/K2/K3/toggle tiles at 1x;
- spotlight images at 1024×640.

The tube frame videos were already 1x. macOS/Linux keep the original 2x
assets and are unchanged.

## Download

| Platform | File | Formats |
|---|---|---|
| Windows 10/11 x64 | `TubeHeater-0.1.1-Windows-x64.7z` | VST3, CLAP |

SHA256:

```text
7a92d418f1e771203d8ff6859cb8f4080677cb63f244ab28bcdf4a12ef680a71
```

macOS and Linux users should continue using the v0.1.0 packages; their audio
and GUI code is unchanged by this hotfix.

## Install

Run `install.bat` as administrator. It copies:

- VST3 bundles to `C:\Program Files\Common Files\VST3`
- CLAP bundles to `C:\Program Files\Common Files\CLAP`

Restart FL Studio 26 and rescan plugins. The package contains Mono and Stereo
VST3/CLAP variants.

## Validation

- Windows 10 22H2, 100% display scaling: standalone editor rendered with the
  intended 1x layout (no enlarged/offset panel patches).
- Windows VST3/CLAP bundles rebuilt from the same source with the 1x asset
  selection; package SHA256 verified.
- Linux build and framework tests remain green.

## Source

- Fix commit: `ce8f9a9` (`fix(gui): use 1x image assets on Windows`)
- Repo: https://github.com/amonisachicken/tube-heater/tree/standalone
