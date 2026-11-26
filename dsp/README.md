# TUBE HEATER — DSP workspace

This directory is the starting point for the DSP developer. The GUI is complete
and lives in `../gui/`; do not develop audio behavior there.

## Start here

1. Read [../docs/gui-dsp-contract.md](../docs/gui-dsp-contract.md).
2. Read [../docs/parameters.json](../docs/parameters.json).
3. Choose the plugin/audio framework and scaffold the DSP crate in this folder.
4. Expose the five GUI parameters with the proposed IDs and ranges.
5. Implement the tube saturation, HI-PASS, voltage and tube-model behavior.
6. Only after the DSP engine is stable, wire it to the GUI state in `gui/app/`.

## Important

- The GUI currently has **local state only**; no audio callback or parameter bridge exists.
- The GUI source is the authoritative reference for visual/interaction behavior.
- The GUI parameter names/ranges are deliberately documented so the DSP side can
  choose its own internal units and gain laws.
- `GUI_SCALE` 1.2 and all 3D render choices are visual; audio design should use the
  real physical/electrical model, not the UI scale.
- Keep DSP source and tests in this directory; do not modify `gui/` for audio work.

## Suggested first milestone

A headless DSP library that accepts the five parameters and processes stereo
audio at 48 kHz/96 kHz, with deterministic tests for:
- gain/level ramps,
- all 10 HI-PASS positions,
- 300V vs 120V behavior,
- the four tube models.
