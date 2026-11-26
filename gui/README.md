# TUBE HEATER — GUI

Rust/iced frontend for the Tube Heater panel. This is the completed GUI review
build and the reference for DSP integration.

## Build

```bash
cd app
cargo build --release
cargo run --release
```

The default window is 1024×640, fixed size. `--picker` starts with the tube
picker open.

## Architecture

- `app/src/main.rs` — iced application, layout, hit regions and interaction state
- `app/src/frames.rs` — embedded panel, knob, tube and picker assets
- `app/src/spot2d.rs` — circuit spotlight compositor
- `app/assets/` — all embedded WebP/RGBA source assets

The UI is a single iced `stack` of absolutely positioned image widgets. The
left 360 px tube area and the right 664 px panel are composed separately.

## Circuit spotlight

Entered only from the nameplate. The two aligned 1024×640 circuit renders are
blended by a moving radial mask:

```text
out = ambient × (1 - mask) + userlevel × mask
```

- outer radius: 130 px
- transition: 100 → 130 px (30 px)
- amber penumbra: saturation increases while luminance falls
- initial position: last pointer position inside the nameplate, or its centre
- movement: exponential smoothing at 60 Hz
- click or Esc: return to the main panel

Composition uses a static ambient copy and only recomputes the 260×260
bounding box around the cursor. Measured release cost is about **1.7 ms/frame**
versus about **10.4 ms/frame** for a full-screen pass.

## Assets

The app embeds:

- redd17-04 panel background and warped control tiles
- 101 K1 states, 101 K3 states, 10 K2 states, 2 voltage states
- 4 tube-model frame loops and picker spots
- the ambient and userlevel circuit renders

All assets are compiled into the binary; no external paths are required at
runtime.

## Limits

- The spotlight is a fixed radial approximation; it has no position-dependent
  relighting.
- The panel is a 2° perspective front view from a blockout-grade 3D assembly.
- There is no audio engine or plugin wrapper in this repository.
