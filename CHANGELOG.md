# Changelog

## v0.1.1 — 2026-12-03

Windows-only GUI hotfix.

- Windows VST3/CLAP now use 1x GUI image assets; fixes enlarged/misaligned
  right-panel tiles and background regions reported in FL Studio 26.
- macOS/Linux use the original 2x Retina assets and are unchanged.
- Standalone Windows builds also contain the 1x asset selection.

## standalone-v0.1.0 — 2026-11-28

First standalone distribution, separate from the plug-in release.

- Linux x86_64, macOS universal and Windows x86_64 builds.
- Windows ASIO + WASAPI support via `rustomp-standalone` v0.3.0.
- Framework-owned audio settings with independent L/R hardware routing.
- 12AU7 application icon in macOS `.icns`, Linux hicolor and Windows `.exe`
  resource.
- macOS ad-hoc signed / not notarized; Windows unsigned.
- See `RELEASE-NOTES-standalone-0.1.0.md`.

## v0.1.0 — 2026-11-27

First public release.

- 80-variant circuit-level 12AX7/12AY7/12AU7/12AT7 tube saturation engine
- AUv2, VST3 and CLAP for macOS (universal), Windows x64 and Linux x86_64
- iced 0.14 + iced_baseview editor embedded as an X11 / NSView / Win32 child
- Adaptive oversampling: 4× below 88.2 kHz, 2× at 88.2 kHz and above
- 15-sample reported latency for both oversampling factors
- Preloaded image atlas / async spotlight handling, 60 Hz GUI timer
- Mono and stereo variants
