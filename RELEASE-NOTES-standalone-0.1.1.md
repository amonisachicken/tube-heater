# Tube Heater Standalone 0.1.1

Released: 2026-12-03 · tag `standalone-v0.1.1`

Second standalone distribution. This release includes the Windows GUI fix and
rebuilds all platforms from the same 0.1.1 source.

## Fix

Windows now uses dedicated 1x GUI assets (background, K1/K2/K3/toggle tiles,
spotlight). This fixes the enlarged/misaligned right-panel regions reported in
FL Studio 26 with the VST3/CLAP builds. The standalone editor uses the same GUI
code and has the same fix on Windows.

macOS/Linux keep the 2x Retina assets.

## Download

| Platform | File | Formats |
|---|---|---|
| Linux x86_64 | `tube-heater-0.1.1-Linux-x86_64.tar.xz` | standalone (ALSA/PipeWire) |
| macOS 11+ universal | `tube-heater-0.1.1-macOS.tar.xz` | standalone (.app) |
| Windows 10/11 x64 | `tube-heater-0.1.1-Windows-x86_64-asio.7z` | standalone (WASAPI + ASIO) |

SHA256:

```text
86c7b82ba33c36c38e4f044e7246b9ef519ea484f1a6044cff92552c7d6ccf3d  tube-heater-0.1.1-Linux-x86_64.tar.xz
81dc998850bd9850c6606a2b0cb4fe87db47194a113badbe4a061e9f9a7a53e6  tube-heater-0.1.1-macOS.tar.xz
340f2cc4434bf41de8033274720242c7448def63b1011b378df667f81740d31d  tube-heater-0.1.1-Windows-x86_64-asio.7z
```

## Platform notes

### Linux

- ALSA / PipeWire; JACK is not supported.
- X11 or XWayland required.
- Install with `install.sh`; `.desktop` and hicolor icon included.

### macOS

- Universal x86_64 + arm64 `.app`.
- Ad-hoc signed, not notarized. First launch: right-click → Open.
- Microphone permission required for audio input.

### Windows

- ASIO-enabled build; default backend is Auto → WASAPI shared mode.
- To use ASIO: install the interface vendor's 64-bit ASIO driver, select
  **ASIO** in the backend dropdown, choose the device, press Apply.
- No console window. Data under
  `%USERPROFILE%\.rustomp-standalone\com.honeypieeffects.tube_heater.standalone\`.
- Unsigned; SmartScreen may warn. VC++ 2015-2022 x64 runtime required if not
  installed (README in the archive).

## Validation

- Windows 10 22H2, 100% display scaling: editor renders correctly with 1x
  resources.
- Windows standalone ASIO build completed; dummy headless smoke test passed.
- macOS universal app built with the 12AU7 icon; ad-hoc signed.
- Linux standalone built with the 12AU7 icon.
- Package SHA256 checks verified.

## Source

- Fix commit: `ce8f9a9` (`fix(gui): use 1x image assets on Windows`)
- Repo: https://github.com/amonisachicken/tube-heater/tree/standalone
