// SPDX-License-Identifier: GPL-3.0-or-later

//! Sample-rate-dependent oversampling policy for Tube Heater.
//!
//! 44.1/48 kHz (and anything below 88.2 kHz) runs the circuit at 4×; 88.2/96
//! kHz and above runs at 2×. The extra 4× aliasing headroom matters at low
//! base rates; at high base rates 2× already puts the internal Nyquist high
//! enough while avoiding the doubled real-time cost at 88.2/96/192 kHz.
//!
//! Both factors report the same 15-sample latency (see `rustomp_dsp::oversample`),
//! so switching at the host's `initialize` does not change host delay
//! compensation.

use rustomp_dsp::{Circuit, Engine, Oversampler, Oversampler2x, Oversampler4x};

/// 4× for base rates below 88.2 kHz; 2× from 88.2 kHz upwards.
pub const FOUR_X_BELOW_HZ: f64 = 88_200.0;

/// Oversampling-policy engine used by the generated plugin implementation.
///
/// One variant is alive at a time; an `initialize` that changes the host
/// sample-rate class replaces the engine (the circuit is rebuilt at the new
/// internal rate and `set_params` is applied again by the plugin's process
/// loop).
pub enum AdaptiveEngine<C: Circuit> {
    Two(Engine<C, Oversampler2x>),
    Four(Engine<C, Oversampler4x>),
}

impl<C: Circuit> AdaptiveEngine<C> {
    fn want_four(fs: f64) -> bool {
        fs < FOUR_X_BELOW_HZ
    }

    fn at(fs: f64) -> Self {
        if Self::want_four(fs) {
            Self::Four(Engine::<C, Oversampler4x>::new(fs))
        } else {
            Self::Two(Engine::<C, Oversampler2x>::new(fs))
        }
    }

    pub fn new(fs: f64) -> Self {
        Self::at(fs)
    }

    pub fn set_sample_rate(&mut self, fs: f64) {
        let want_four = Self::want_four(fs);
        match self {
            Self::Four(engine) if want_four => engine.set_sample_rate(fs),
            Self::Two(engine) if !want_four => engine.set_sample_rate(fs),
            _ => *self = Self::at(fs),
        }
    }

    pub fn set_params(&mut self, params: C::Params) {
        match self {
            Self::Two(engine) => engine.set_params(params),
            Self::Four(engine) => engine.set_params(params),
        }
    }

    pub fn process(&mut self, x: f64) -> f64 {
        match self {
            Self::Two(engine) => engine.process(x),
            Self::Four(engine) => engine.process(x),
        }
    }

    pub fn set_bypass(&mut self, bypass: bool) {
        match self {
            Self::Two(engine) => engine.set_bypass(bypass),
            Self::Four(engine) => engine.set_bypass(bypass),
        }
    }

    pub fn reset(&mut self) {
        match self {
            Self::Two(engine) => engine.reset(),
            Self::Four(engine) => engine.reset(),
        }
    }

    pub fn activity_indicator(&self) -> f32 {
        match self {
            Self::Two(engine) => engine.activity_indicator(),
            Self::Four(engine) => engine.activity_indicator(),
        }
    }

    pub fn is_bypassed(&self) -> bool {
        match self {
            Self::Two(engine) => engine.is_bypassed(),
            Self::Four(engine) => engine.is_bypassed(),
        }
    }

    /// Both oversamplers use the same host-reported latency (15 baseband
    /// samples). Read it from the 4× type so a framework filter change cannot
    /// silently desync the host's delay compensation.
    pub fn latency_samples() -> u32 {
        Oversampler4x::LATENCY
    }

    /// Diagnostics: the active factor.
    pub fn oversampling(&self) -> usize {
        match self {
            Self::Two(_) => 2,
            Self::Four(_) => 4,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tube_heater_circuit::{Heater, Params};

    fn params() -> Params {
        Params {
            gain: 0.5,
            level: 0.5,
            hi_pass: 0,
            voltage_300: true,
            tube_model: 0,
        }
    }

    #[test]
    fn chooses_factor_from_base_rate() {
        for fs in [44_100.0, 48_000.0, 64_000.0] {
            let e = AdaptiveEngine::<Heater>::new(fs);
            assert_eq!(e.oversampling(), 4, "fs={fs} 应该用 4×");
        }
        for fs in [88_200.0, 96_000.0, 176_400.0, 192_000.0] {
            let e = AdaptiveEngine::<Heater>::new(fs);
            assert_eq!(e.oversampling(), 2, "fs={fs} 应该用 2×");
        }
        assert_eq!(AdaptiveEngine::<Heater>::latency_samples(), 15);
    }

    #[test]
    fn switches_at_sample_rate_boundary_and_keeps_processing() {
        let mut e = AdaptiveEngine::<Heater>::new(48_000.0);
        e.set_params(params());
        for i in 0..4096 {
            let x = (i as f64 * 0.05).sin() * 0.2;
            assert!(e.process(x).is_finite());
        }
        assert!(e.activity_indicator() >= 0.0);

        e.set_sample_rate(96_000.0);
        assert_eq!(e.oversampling(), 2);
        e.set_params(params());
        for i in 0..4096 {
            let x = (i as f64 * 0.025).sin() * 0.2;
            assert!(e.process(x).is_finite());
        }

        e.set_sample_rate(44_100.0);
        assert_eq!(e.oversampling(), 4);
        e.set_params(params());
        for i in 0..4096 {
            let x = (i as f64 * 0.05).sin() * 0.2;
            assert!(e.process(x).is_finite());
        }
    }
}
