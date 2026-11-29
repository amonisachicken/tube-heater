# Tube Heater Standalone 0.1.0 — release notes

Released: 2026-11-28 · tag `standalone-v0.1.0`

First standalone distribution of Tube Heater, built on
[`rustomp-standalone`](https://github.com/amonisachicken/rustomp-standalone)
**v0.3.0**.

The standalone app contains the same 80-variant circuit-level tube saturation
engine and hand-built iced editor as the plug-in. It adds an audio settings
sidebar with device selection, sample rate, buffer size and independent L/R
hardware input/output routing.

## Downloads

| Platform | File | SHA256 |
|---|---|---|
| Linux x86_64 | `tube-heater-0.1.0-Linux-x86_64.tar.xz` | `d5d139c6429da4fe9a9768b293f1a5e9d919956c60838a7a3fba0d5dc3c952f8` |
| macOS 11+ universal | `tube-heater-0.1.0-macOS.tar.xz` | `b53023b2c9165c69e850d6fbfa7533a634fd2603e61fdffc589b513fb70e6afd` |
| Windows 10/11 x64 | `tube-heater-0.1.0-Windows-x86_64-asio.7z` | `08715e5366d257549df847402c74f843c15eb04cf9f05bf58088a4dbacf5f315` |

All packages use the 12AU7 application icon.

## Highlights

- 80 complete circuit variants selected by Gain / Level / HI-PASS /
  voltage / tube model.
- 12AX7 / 12AY7 / 12AU7 / 12AT7 Koren triode models, grid-current
  nonlinearity, adaptive 4×/2× polyphase oversampling.
- Framework-owned settings UI plus embedded plugin editor:
  - macOS: NSView child;
  - Linux: X11 child;
  - Windows: Win32 child.
- Independent stereo L/R hardware channel routing:
  - Input L/R each select a hardware input channel;
  - Output L/R each select a hardware output channel;
  - selecting the same output applies `0.5 * (L + R)`.
- Persistent `audio.toml` / `state.toml`; single-instance lock; device
  reconnect handling.
- macOS CoreAudio channel names when available; numbered labels otherwise.
- Windows ASIO opt-in build; WASAPI shared mode is the default backend.
- JACK is not supported on any platform.

## Platform notes

### Linux

- ALSA / PipeWire; X11 or XWayland.
- Install via `install.sh`; `.desktop` and hicolor icon included.

### macOS

- Universal x86_64 + arm64; macOS 11+.
- Ad-hoc signed, **not notarized**. First launch: right-click → Open.
- Microphone permission required for audio input.

### Windows

- ASIO-enabled build; default backend Auto → WASAPI shared mode.
- To use ASIO: install the interface vendor's 64-bit ASIO driver, select
  **ASIO** in the backend dropdown, choose the ASIO device, press Apply.
- No console window. Data under
  `%USERPROFILE%\.rustomp-standalone\com.honeypieeffects.tube_heater.standalone\`.
- Unsigned; SmartScreen may warn. VC++ 2015-2022 x64 runtime required if not
  already installed (see README in the archive).
- ASIO is a trademark of Steinberg Media Technologies GmbH. The ASIO SDK and
  drivers are not included.

## Known limitations

- macOS build is ad-hoc signed and not notarized.
- Windows build is unsigned.
- ASIO behavior depends on the vendor driver; one ASIO driver at a time.
- The Windows ASIO package was built and smoke-tested in a Windows VM without
  an attached ASIO interface. Real-interface ASIO testing was performed by the
  framework's Windows developer with a Focusrite Scarlett Solo 3rd Gen.
- Fixed stereo layout; separate physical devices for L and R are not supported
  (single input device and single output device with channel selection).
- Linux does not use JACK.
- The editor is fixed at 1024×640; host-driven resizing is not implemented.

## Verification

- `rustomp-standalone`: 41 tests pass (framework v0.3.0; Windows ASIO work has
  its own Windows test evidence).
- Linux/macOS/Windows builds passed dummy-headless smoke tests.
- Windows ASIO build links cpal 0.18 + vendored asio-sys 0.4.0 and the icon
  resource is embedded.
- Package SHA256 checks pass.

## macOS GateKeeper 放行

如果 macOS 提示“Apple 无法验证 Tube Heater.app”，请下载
`Tube-Heater-macOS-GateKeeper.pdf`，按其中的“设置 → 隐私与安全性 → 安全性 →
仍要打开”步骤操作。不要关闭整个 GateKeeper。

## License

GPL-3.0-or-later. Source: <https://github.com/amonisachicken/tube-heater>.
