# TUBE HEATER

A hand-built iced GUI for a tube-saturation audio plugin, styled as a piece of
vintage test-bench equipment. This repository contains the **GUI source and its
build assets**; the DSP engine and VST3/CLAP packaging are not implemented here.

![Tube Heater main UI](gui/previews/preview.png)

## Status

- GUI: complete review build
- DSP bridge: not connected
- VST3/CLAP packaging: pending
- Platform exercised: Linux; the app uses iced 0.13 with the wgpu renderer

## Highlights

- Photographic redd17-04 panel, knobs, toggle and tube rendering
- 4 tube models with animated frame loops and a hover picker
- 101 GAIN states, 101 LEVEL states, 10 HI-PASS positions, 300V/120V toggle
- Continuous 2D circuit spotlight:
  - ambient/unlit and userlevel/lit schematic renders
  - radial mask with a 30 px falloff and amber penumbra
  - smooth mouse follow and nameplate click-point entry
  - only the spotlight bounding box is recomposed each frame

![2D circuit spotlight](gui/previews/spot2d_prototype.png)

## Build and run

```bash
cd gui/app
cargo build --release
cargo run --release
# or, after building:
./target/release/tube-heater
./target/release/tube-heater --picker
```

The app embeds all UI assets. No external image files or runtime downloads are
needed.

## Controls

| Control | Interaction |
|---|---|
| GAIN | Vertical drag; 240 px full travel |
| LEVEL | Vertical drag; 120 px full travel |
| HI-PASS | Click a band label or the centre detent |
| VOLTAGE | Click the toggle (300V / 120V) |
| Left tube | Click to open the 4-tube picker; hover and click to select; Esc cancels |
| Nameplate | Click to open the 2D circuit spotlight; move to follow, click or Esc to return |

Defaults: **GAIN 50 / LEVEL 50% / HI-PASS FLAT / 300V**.

## Layout

```text
tube-heater/
├── gui/
│   ├── app/        Rust/iced app, embedded assets, Cargo project
│   ├── previews/   reference renders
│   └── README.md   GUI architecture and asset notes
├── docs/           GUI ↔ DSP contract and parameter table
├── dsp/            starting point for the DSP developer
└── README.md
```

## 2D spotlight

The circuit screen is not a sequence of 256 prerendered frames. It blends two
aligned renders at 1024×640:

```text
out = ambient × (1 - mask) + userlevel × mask
```

The mask has a red-amber penumbra that increases saturation without adding
brightness, matching the reference renders. Composition starts from the static
ambient image and only visits the 260×260 box around the cursor, keeping the
CPU cost around 1.7 ms/frame.

See [gui/README.md](gui/README.md) for architecture and asset details.

## GUI ↔ DSP

The current five parameters are documented in
[docs/gui-dsp-contract.md](docs/gui-dsp-contract.md) and
[docs/parameters.json](docs/parameters.json):

`gain`, `level`, `hi_pass`, `voltage_300`, `tube_model`.

The DSP side should be developed under [dsp/](dsp/README.md) and connected after
its API is stable. The GUI currently has local UI state only.

## Asset provenance

- Panel and control renders: downstream redd17-04 3D material pass.
- Tube animation frames and picker spots: pre-rendered 2D assets.
- Circuit spotlight: `spot_uniform_userlevel.png` (lit) and
  `spot_ambient.png` (unlit), composited into one moving mask.
- WebP assets are embedded through `include_bytes!`.

## Known limitations

- The panel is a 2° perspective front view, not orthographic.
- The source assembly is blockout-grade; no PCB, rear hardware or chassis cut-outs.
- K1/K3 handles are body-only and some control cross-shadows are baked into the
  base state.
- The 2D spotlight is a visual approximation, not a per-region relight.
- Audio, parameter automation, state persistence and plugin packaging are not
  implemented yet.
