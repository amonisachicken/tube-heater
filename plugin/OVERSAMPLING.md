# Adaptive oversampling

Tube Heater no longer uses a fixed 2× or 4× setting. The plugin selects the
factor from the host sample rate at `initialize`:

| Host base rate | Internal factor | Why |
|---|---:|---|
| 44.1 / 48 kHz (any rate < 88.2 kHz) | **4×** | Keep the most aliasing headroom where the base Nyquist is lowest |
| 88.2 / 96 / 176.4 / 192 kHz | **2×** | The base rate already moves Nyquist up; avoid doubling CPU at high rates |

Both factors report **15 baseband samples** of latency, so the host's delay
compensation is unchanged.

## Measured trade-off

Test signal: 12AX7 / 300 V / gain 0.5 / level 0.5, 48 kHz, exact-bin DFT,
in-band (20 Hz–20 kHz) non-harmonic energy relative to the fundamental.

Hot input, 0.5 amplitude (about −6 dBFS):

| f0 | 2× | 4× |
|---:|---:|---:|
| 1 kHz | −108.5 dB | −108.5 dB |
| 5 kHz | −51.6 dB | **−111.1 dB** |
| 7 kHz | −44.7 dB | −55.0 dB |
| 10 kHz | −43.4 dB | −48.0 dB |

At a normal 0.1 input (about −20 dBFS), both factors measured below −119 dB;
the extra 4× only matters for hot high-frequency content. That is exactly why
the policy keeps 4× at 44.1/48 and drops to 2× at 88.2+.

CPU (one core, measured engine, 48 kHz):

| Configuration | 2× | 4× |
|---|---:|---:|
| Mono | 7.98% | 16.43% |
| Stereo | ~16.0% | ~32.9% |
| Stereo 96 kHz | ~31.9% | ~65.7% |

With the adaptive policy, 48 kHz stereo pays ~33% for 4×; 96 kHz stereo pays
~32% (2×), instead of ~66%; 192 kHz stereo stays at ~64% instead of ~131%.

## Implementation

`plugin/src/adaptive.rs`:

```rust
pub enum AdaptiveEngine<C: Circuit> {
    Two(Engine<C, Oversampler2x>),
    Four(Engine<C, Oversampler4x>),
}
```

Only one variant is alive. `AdaptiveEngine::new(fs)` chooses by
`fs < 88_200.0`; `set_sample_rate(fs)` either updates the current engine or
replaces it when the rate class changes. This happens from the host's
`initialize`, never on the audio process path.

The generated plugin implementation is produced by `rustomp-gen` with
`use rustomp_dsp::Engine;`. This project patches exactly that import to:

```rust
use crate::adaptive::AdaptiveEngine as Engine;
```

`plugin/src/lib.rs` contains
`generated_plugin_uses_adaptive_engine`, which fails if the generated file is
regenerated and the adaptive import is lost. Use:

```bash
./scripts/regen.sh
```

to regenerate and reapply the import automatically.

## Validation

- `adaptive::tests::chooses_factor_from_base_rate`
- `adaptive::tests::switches_at_sample_rate_boundary_and_keeps_processing`
- `tests::generated_plugin_uses_adaptive_engine`
- `cargo test -p tube-heater --lib`
- All three platform packers build the same adaptive engine.
