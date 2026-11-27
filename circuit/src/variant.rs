// SPDX-License-Identifier: GPL-3.0-or-later

//! 五个 GUI 参数 → 80 个完整电路变体的映射。
//!
//! rustomp 的约定：开关**不进网表**，每个开关状态对应一份完整电路。
//! 三个开关共 10 × 2 × 4 = 80 个组合；变体索引固定为
//! `hi_pass * 8 + (300V ? 0 : 4) + tube_model`。

use rustomp_dsp::{Triode, T12AT7, T12AU7, T12AX7, T12AY7};

/// HI-PASS 档位数。
pub const HI_PASS_COUNT: usize = 10;
/// VOLTAGE 档位数（300 V / 120 V）。
pub const VOLTAGE_COUNT: usize = 2;
/// TUBE MODEL 档位数。
pub const TUBE_COUNT: usize = 4;
/// 全部组合数。
pub const VARIANT_COUNT: usize = HI_PASS_COUNT * VOLTAGE_COUNT * TUBE_COUNT; // 80

/// HI-PASS 档位对应的 C1（阴极旁路电容），顺序与 GUI 一致：
/// FLAT, 50, 100, 250, 500, 750, 1k, 1k5, 2k, 3k。
pub const HI_PASS_C1: [f64; HI_PASS_COUNT] = [
    47e-6, 8.2e-6, 3.3e-6, 1.5e-6, 680e-9, 470e-9, 330e-9, 220e-9, 180e-9, 120e-9,
];

/// HI-PASS 面板标签（与 GUI 对齐）。
pub const HI_PASS_LABELS: [&str; HI_PASS_COUNT] = [
    "FLAT", "50", "100", "250", "500", "750", "1k", "1k5", "2k", "3k",
];

/// 四种管子的 Koren 参数，顺序与 GUI 一致：
/// 0=12AX7, 1=12AY7, 2=12AU7, 3=12AT7。
pub const TUBES: [Triode; TUBE_COUNT] = [T12AX7, T12AY7, T12AU7, T12AT7];

/// 管子面板标签。
pub const TUBE_LABELS: [&str; TUBE_COUNT] = ["12AX7", "12AY7", "12AU7", "12AT7"];

/// 一个完整电路变体（三个开关的状态）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Variant {
    pub hi_pass: u8,
    pub voltage_300: bool,
    pub tube_model: u8,
}

impl Default for Variant {
    fn default() -> Self {
        Self {
            hi_pass: 0,
            voltage_300: true,
            tube_model: 0,
        }
    }
}

impl Variant {
    pub const fn new(hi_pass: u8, voltage_300: bool, tube_model: u8) -> Self {
        Self {
            hi_pass,
            voltage_300,
            tube_model,
        }
    }

    /// 变体在 `0..80` 里的下标。
    pub fn index(self) -> usize {
        let hi = (self.hi_pass as usize).min(HI_PASS_COUNT - 1);
        let tube = (self.tube_model as usize).min(TUBE_COUNT - 1);
        let v = if self.voltage_300 { 0 } else { TUBE_COUNT };
        hi * (VOLTAGE_COUNT * TUBE_COUNT) + v + tube
    }

    /// 从 `0..80` 下标还原变体（越界按最后一个算）。
    pub fn from_index(index: usize) -> Self {
        let index = index.min(VARIANT_COUNT - 1);
        let hi = index / (VOLTAGE_COUNT * TUBE_COUNT);
        let rem = index % (VOLTAGE_COUNT * TUBE_COUNT);
        Self {
            hi_pass: hi as u8,
            voltage_300: rem < TUBE_COUNT,
            tube_model: (rem % TUBE_COUNT) as u8,
        }
    }

    pub fn c1(self) -> f64 {
        HI_PASS_C1[(self.hi_pass as usize).min(HI_PASS_COUNT - 1)]
    }

    pub fn ht(self) -> f64 {
        if self.voltage_300 {
            300.0
        } else {
            120.0
        }
    }

    pub fn tube(self) -> Triode {
        TUBES[(self.tube_model as usize).min(TUBE_COUNT - 1)]
    }

    pub fn label(self) -> String {
        format!(
            "{} / {} / {}",
            HI_PASS_LABELS[(self.hi_pass as usize).min(HI_PASS_COUNT - 1)],
            if self.voltage_300 { "300V" } else { "120V" },
            TUBE_LABELS[(self.tube_model as usize).min(TUBE_COUNT - 1)]
        )
    }
}

/// 电路参数（与 GUI 契约的五个控件一一对应）。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Params {
    pub gain: f64,
    pub level: f64,
    pub hi_pass: u8,
    pub voltage_300: bool,
    pub tube_model: u8,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            gain: 0.5,
            level: 0.5,
            hi_pass: 0,
            voltage_300: true,
            tube_model: 0,
        }
    }
}

impl Params {
    pub fn variant(self) -> Variant {
        Variant::new(self.hi_pass, self.voltage_300, self.tube_model)
    }
}

/// rustomp-gen 的 `params_builder` 入口（按 `[[params]]` 声明顺序接收）。
pub fn make_params(
    gain: f64,
    level: f64,
    hi_pass: f64,
    voltage_300: bool,
    tube_model: f64,
) -> Params {
    Params {
        gain: gain.clamp(0.0, 1.0),
        level: level.clamp(0.0, 1.0),
        hi_pass: hi_pass.round().clamp(0.0, 9.0) as u8,
        voltage_300,
        tube_model: tube_model.round().clamp(0.0, 3.0) as u8,
    }
}
