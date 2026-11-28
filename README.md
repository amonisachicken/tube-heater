# TUBE HEATER

**Circuit-level tube saturation — AU / VST3 / CLAP + standalone for macOS, Windows and Linux.**

Tube Heater models an 80-variant 12AX7 common-cathode stage (10 HI-PASS ×
2 plate voltages × 4 tube models) with Koren triode models, grid-current
nonlinearity and 2×/4× polyphase oversampling. The editor is a hand-built iced
GUI styled as a vintage test-bench instrument.

![Tube Heater 12AU7 UI](gui/app/assets/spot/12AU7.webp)
![Tube Heater main UI](gui/previews/preview.png)
![Tube Heater spot2d UI](gui/previews/spot2d_prototype.png)

## Downloads

The latest binaries are attached to the GitHub release:

| Platform | Package | Formats |
|---|---|---|
| macOS 11+ (universal `x86_64 + arm64`) | `TubeHeater-*-macOS-universal.tar.xz` | AUv2, VST3, CLAP |
| Windows 10/11 x64 | `TubeHeater-*-Windows-x64.7z` | VST3, CLAP |
| Linux x86_64 | `TubeHeater-*-Linux-x86_64.tar.xz` | VST3, CLAP |

macOS/Linux packages are `.tar.xz` (LZMA2); Windows uses `.7z`. Each archive
contains an install script and a README. Extract with:

```bash
tar -xJf TubeHeater-*.tar.xz    # macOS / Linux
7z x TubeHeater-*.7z            # Windows
```

Re-scan plugins after installing/restarting the DAW.

## Standalone app

A standalone version is built on
[`rustomp-standalone`](https://github.com/amonisachicken/rustomp-standalone) v0.3.0.
It uses the same DSP/editor and adds:

- framework-owned audio settings sidebar (device, sample rate, buffer, L/R routing);
- fixed stereo plugin layout, with independent L/R hardware input/output channel
  selection;
- macOS CoreAudio channel names, WASAPI, and Windows ASIO;
- persistent `audio.toml` / `state.toml` under the user profile.

The standalone release assets are intentionally separate from the plugin
release. The current build names are:

| Platform | Standalone package |
|---|---|
| Linux x86_64 | `tube-heater-0.1.0-Linux-x86_64.tar.gz` |
| macOS 11+ universal | `tube-heater-0.1.0-macOS.tar.gz` |
| Windows 10/11 x64 (ASIO + WASAPI) | `tube-heater-0.1.0-Windows-x86_64-asio.zip` |

See [RELEASE-NOTES-standalone-0.1.0.md](RELEASE-NOTES-standalone-0.1.0.md)
for hashes, installation and known limitations.

### Build standalone

```bash
# Linux / macOS (framework tag v0.3.0 is pinned in plugin/Cargo.toml)
cargo build --release -p tube-heater --features standalone \
    --bin tube-heater-standalone

# Windows ASIO (MSVC, ASIO SDK, CPAL_ASIO_DIR set)
cargo build --release -p tube-heater --features standalone,asio \
    --bin tube-heater-standalone
```

Packaging helpers:

- Linux: `rustomp-standalone/packaging/linux/make-tar.sh`
- macOS: `rustomp-standalone/packaging/macos/make-app.sh`
- Windows: `rustomp-standalone/packaging/windows/make-zip.sh` (use `--asio`)

## Features

- 80 complete circuit variants selected by the five front-panel parameters
- 12AX7 / 12AY7 / 12AU7 / 12AT7 Koren triode models
- 300 V / 120 V plate-supply variants and 10 HI-PASS settings
- Adaptive oversampling:
  - 44.1/48 kHz (below 88.2 kHz): **4×**
  - 88.2/96/176.4/192 kHz: **2×**
  - both report **15 samples** latency
- True-bypass-aware engine, NaN guard, parameter automation
- Embedded iced 0.14 editor using baseview (X11 / NSView / Win32 child)
- Mono and stereo plugin variants

See [`plugin/OVERSAMPLING.md`](plugin/OVERSAMPLING.md) for the measurements and
the adaptive policy.

## Build from source

### Prerequisites

- Rust stable (tested with 1.100; iced/baseview require a recent stable)
- Linux: X11 development libraries and a working `cargo`
- macOS: Xcode Command Line Tools
- Windows: Visual Studio 2022 Build Tools (MSVC) + Windows SDK
- `cargo-nih-plug` for VST3/CLAP bundles:

```bash
cargo install --git https://github.com/robbert-vdh/nih-plug.git \
  --rev de42101 cargo-nih-plug --locked
```

The project pins `rustomp` v0.1.5 as a git dependency and `nih-plug` at
`de42101`; a normal Cargo fetch is all that is required. No local `.deps`
checkout is needed.

### Compile / check

```bash
cargo check -p tube-heater --features mono
cargo check -p tube-heater --features stereo
```

### Build plugin bundles

`cargo nih-plug bundle` needs a `bundler.toml` with the desired variant name.
The repository's helper script builds Mono and Stereo for Linux:

```bash
./scripts/build-linux.sh
```

For macOS, the official release uses the `rustomp-mac-plugin` packer (VST3 /
CLAP / AUv2). Point the script at a packer checkout:

```bash
RUSTOM_MAC_PACKER=/path/to/rustomp-mac-plugin \
RUSTOM_ROOT=/path/to/rustomp \
./scripts/build-macos.sh
```

For Windows, use MSVC and run `cargo nih-plug bundle` with
`--target x86_64-pc-windows-msvc` (the release helper is
`scripts/build-windows.ps1`).

### Regenerating the plugin shell

The generated `plugin/src/generated/` is checked in. Only maintainers need the
generator. The project patches one generated import to use the adaptive
`AdaptiveEngine`; `scripts/regen.sh` regenerates and reapplies it, and a test
guards against an accidental fixed-2×/4× regression:

```bash
RUSTOM_ROOT=/path/to/rustomp ./scripts/regen.sh
```

## Repository layout

```text
circuit/        circuit crate: 80 variants, Stage/Heater/Engine integration
plugin/         nih-plug plugin: params, editor, adaptive oversampling
  src/gui14/    iced 0.14 editor (X11 / NSView / Win32 baseview)
  src/gui_shared/ asset tables shared with the standalone GUI
  assets/      icon used by the standalone packages
  OVERSAMPLING.md adaptive measurements/policy
gui/app/        original standalone iced GUI design source and assets
gui/previews/   reference renders
docs/           GUI↔DSP contract, parameter table, build notes
vendor/baseview  baseview 0.4.2 with the macOS 12 NSTimer fallback
vendor/asio-sys  patched asio-sys 0.4.0 for Windows ASIO builds
scripts/        build/release helpers
```

## Parameters

| ID | Range | Default |
|---|---|---|
| `gain` | 0..1 (percent) | 0.5 |
| `level` | 0..1 (percent) | 0.5 |
| `hi_pass` | 0..9 enum (FLAT, 50, 100, 250, 500, 750, 1k, 1k5, 2k, 3k) | 0 (FLAT) |
| `voltage_300` | bool | true (300 V) |
| `tube_model` | 0..3 enum (12AX7, 12AY7, 12AU7, 12AT7) | 0 |

## Notes / known limitations

- macOS AU discovery uses the system AudioComponentRegistrar cache; after a
  manual install, log out/reboot or run
  `sudo killall -9 AudioComponentRegistrar` if a host does not see the AU.
  VST3/CLAP are unaffected.
- The editor is fixed at 1024×640; host-driven resizing is not implemented.
- The standalone GUI under `gui/app` is the design source; the plugin uses the
  iced 0.14 port under `plugin/src/gui14`.
- The macOS package is built universal; Windows/Linux packages are x86_64.

## License

GPL-3.0-or-later. See [`LICENSE`](LICENSE).
