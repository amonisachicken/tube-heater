# Tube Heater v0.1.1

Released: 2026-12-03 · tag `v0.1.1`

This release rebuilds all three platform packages. The primary fix is the
Windows VST3/CLAP editor scaling issue reported in FL Studio 26.

## What changed

The GUI design assets are 2x for Retina macOS, while the widget boxes are 1x.
On Windows at 1x display scaling the 2x background/tile textures were rendered
at their native size, producing enlarged and misaligned rectangular patches
behind the controls.

Windows now uses a dedicated 1x GUI asset set:

- background 1024×640;
- K1/K2/K3/toggle tiles at 1x;
- spotlight images at 1024×640.

The tube frame videos were already 1x. macOS/Linux keep the 2x Retina assets.

macOS and Linux packages are rebuilt from the same 0.1.1 source so all platforms
remain aligned; their audio/GUI behavior is otherwise unchanged.

## Download

| Platform | File | Formats |
|---|---|---|
| macOS 11+ universal (x86_64 + arm64) | `TubeHeater-0.1.1-macOS-universal.tar.xz` | AUv2, VST3, CLAP |
| Windows 10/11 x64 | `TubeHeater-0.1.1-Windows-x64.7z` | VST3, CLAP |
| Linux x86_64 | `TubeHeater-0.1.1-Linux-x86_64.tar.xz` | VST3, CLAP |

SHA256:

```text
00378d3d409dcd06521d6081b96ee91c34f81e52faf9cf757dd6aff9f9310886  TubeHeater-0.1.1-Linux-x86_64.tar.xz
2a03a738b20f05aea3b37de0ee0cc1e4e06b03b77dba12c1bb8eb6e641d1a545  TubeHeater-0.1.1-macOS-universal.tar.xz
4ad7497378ac0936114b924122c129482e4f8ca9d64c30e04b592d4615add145  TubeHeater-0.1.1-Windows-x64.7z
```

## Install

- macOS: run `install.command` (right-click → Open if Gatekeeper asks), or copy
  the bundles manually. If an AU host does not see the new AU, restart the host
  or run `sudo killall -9 AudioComponentRegistrar`.
- Windows: run `install.bat` as administrator; it copies to
  `C:\Program Files\Common Files\{VST3,CLAP}`.
- Linux: run `./install.sh`; it installs to `~/.clap` and `~/.vst3`.
- Restart the DAW and rescan plugins.

## Validation

- Windows 10 22H2, 100% display scaling: standalone editor renders with the
  intended 1x layout (no enlarged/offset patches).
- Windows VST3/CLAP bundles rebuilt from the same source; FL Studio 26 is the
  reported host.
- macOS universal AU/VST3/CLAP rebuilt and AU smoke-tested by the packer.
- Linux VST3/CLAP rebuilt.
- Package SHA256 checks verified.

## Source

- Fix commit: `ce8f9a9` (`fix(gui): use 1x image assets on Windows`)
- Release prep: `a8ca6bd`
- Repo: https://github.com/amonisachicken/tube-heater/tree/standalone
