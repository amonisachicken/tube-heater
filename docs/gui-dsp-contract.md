# GUI ↔ DSP contract

Status: implemented. This document is retained as the GUI ↔ DSP contract.

The shipped plugin wires these five controls through
`plugin/src/generated/params.rs` and `circuit/src/lib.rs`; the standalone
`gui/app` remains the design source and keeps local UI state only.

## Controls

| Proposed ID | GUI | Type | Range | Default | Notes |
|---|---|---|---|---|---|
| `gain` | GAIN | float | 0.0 … 1.0 | 0.5 | Visual scale is 0…100 with OFF at index 0; default index 50. DSP must define the audio gain/drive law. |
| `level` | LEVEL | float | 0.0 … 1.0 | 0.5 | Visual 0…10, default 5. |
| `hi_pass` | HI-PASS | integer enum | 0 … 9 | 0 | 0=FLAT, 1=50, 2=100, 3=250, 4=500, 5=750, 6=1k, 7=1k5, 8=2k, 9=3k. |
| `voltage_300` | VOLTAGE | bool | false / true | true | true=300V, false=120V. |
| `tube_model` | picker | integer enum | 0 … 3 | 0 | 0=12AX7, 1=12AY7, 2=12AU7, 3=12AT7. |

Suggested automation/parameter IDs are the table's left column. The GUI does
not yet emit parameter events; add the bridge only after the DSP API is stable.

## State transitions in the GUI

- GAIN/LEVEL are continuous drags (no detents).
- HI-PASS is stepped; clicking a label jumps directly, clicking the centre
  advances one step, wrapping 3k → FLAT.
- VOLTAGE is a two-state click.
- Tube selection changes the selected valve model and the tube animation/picker.

## Recommended integration seam

Define a small, testable boundary rather than calling DSP code from the widget
update directly:

```rust
pub struct HeaterParams {
    pub gain: f32,
    pub level: f32,
    pub hi_pass: u8,
    pub voltage_300: bool,
    pub tube_model: u8,
}
```

The GUI `update()` should publish this struct to the audio side; the audio side
should expose metering/state back to the GUI only if needed. No audio code is
present in this repository yet.

## Audio semantics to decide in DSP

The GUI intentionally does not define:

- gain/drive law, compensation and output trim;
- actual HI-PASS filter slopes/Q and whether `FLAT` is bypass;
- 300V/120V headroom, bias and saturation changes;
- tube-model differences and oversampling;
- latency, bypass and parameter smoothing.

These are DSP design decisions, not frontend constraints.

## Build/run references

- GUI: `../gui/README.md`
- GUI implementation: `../gui/app/`
- Build: `cd ../gui/app && cargo build --release`
