# DSP implementation

The production DSP lives in the sibling crates:

- [`circuit/`](../circuit) — the imported MNA netlist, the 80-variant
  `Heater`, and the per-stage Newton solve.
- [`plugin/`](../plugin) — nih-plug wrapper, parameter bridge, adaptive
  oversampling (`src/adaptive.rs`) and the editor.

This directory remains as the original design bridge; the completed
implementation is in the crates above.
