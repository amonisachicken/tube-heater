# TUBE HEATER — iced application

Standalone iced frontend for the redd17-04 panel. All visual assets are embedded;
the binary has no runtime asset dependencies.

## Run

```bash
cargo run --release
cargo run --release -- --picker
```

## Controls

- **Left tube** — click to open the 4-valve picker; hover crossfades; click to
  select; Esc cancels.
- **GAIN** — press and drag vertically (240 px full travel). The 101 rendered K1
  states cover −96°…+144°; default **50** (index 50).
- **LEVEL** — press and drag vertically (120 px full travel); default **50%**
  (index 50).
- **HI-PASS** — click a printed band label or the central circular area. Labels
  jump directly; the centre advances one detent clockwise and wraps 3k → FLAT.
- **VOLTAGE** — click the toggle; default **300V**, click for **120V**. The hit
  area is symmetric around the switch axis: left 118, right 222 (centre 170).
- **Nameplate** — click “Tube Heater” through “STUDIO” to open the 2D circuit
  spotlight. It starts at the last pointer position inside the nameplate
  (fallback: nameplate centre), follows the mouse smoothly, and returns on a
  click or Esc.
- Drags continue outside the knob until release. Knobs have no wheel adjustment.

## Asset notes

- Panel background and warped tiles come from the redd17-04 3D material pass.
- Panel face fills the right 664×640 region; there is no gray outer frame.
- Warped 1× boxes: K1 (218.5, 208, 225.5, 223.5), K3 (118.5, 112, 82.5, 82),
  K2 (395.5, 51, 233.5, 204.5), toggle (118, 367.5, 203, 226).
- Compose order: **K2 → toggle → K3 → K1** (K1 last).
- K1 tiles are alpha-masked to the circular body; the lower-left sector is cut
  tighter to remove the beige margin near the voltage-toggle shadow.
- Tube frame loops and picker spots are pre-rendered 2D assets.

## Known 3D-build limits

- Camera 2°, 135 mm; the panel is a 2° perspective front view, not orthographic.
- Handles are heavier HND-A pulls; knobs are UI 1.2× sizes; P08 is modeled as a
  real bat toggle.
- The source assembly is blockout-grade; no PCB, rear hardware or cut-outs.
- K1/K3 tiles are body-only, and K2/toggle cross-shadows are baked at the base
  state. Arbitrary combinations are visual approximations.
- This standalone design app keeps local UI state only; the shipped plugin
  uses the iced 0.14 port in `plugin/src/gui14/` and the nih-plug engine.
