// SPDX-License-Identifier: GPL-3.0-or-later

//! 一份**完整电路**（一个开关组合）的实时实现。
//!
//! 拓扑来自 `generated::build`（设计器导入的 12AX7 共阴级），
//! 变体只改三个不在网表里的开关量：C1、VHT、三极管模型。

use crate::generated::{self, node};
use crate::variant::Variant;
use rustomp_dsp::{Element, Netlist, GND};

/// 未知量个数（与生成物一致）。
pub const N: usize = generated::N;

/// 一份完整电路：Netlist + 当前 GAIN/LEVEL 位置 + 采样率。
pub struct Stage {
    net: Netlist<N>,
    gain: f64,
    level: f64,
    fs: f64,
}

impl Stage {
    /// 按变体装配、解一次直流工作点。
    pub fn new(fs: f64, variant: Variant, gain: f64, level: f64) -> Self {
        let base = generated::Params { gain, level };
        let mut net = generated::build(fs, &base);
        apply_variant(&mut net, variant);
        net.solve_dc();
        Self {
            net,
            gain,
            level,
            fs,
        }
    }

    /// 只更新两个电位器；开关量由“换一份 Stage”处理。
    pub fn set_gain_level(&mut self, gain: f64, level: f64) {
        if gain != self.gain {
            self.net.set_resistance(generated::IDX_RP1A, 2_000_000.0 * gain);
            self.net
                .set_resistance(generated::IDX_RP1B, 2_000_000.0 * (1.0 - gain));
            self.gain = gain;
        }
        if level != self.level {
            self.net.set_resistance(generated::IDX_RP2A, 10_000.0 * level);
            self.net
                .set_resistance(generated::IDX_RP2B, 10_000.0 * (1.0 - level));
            self.level = level;
        }
    }

    /// 回到直流工作点（切换预热前调用）。
    pub fn reset(&mut self) {
        self.net.reset();
        self.net.solve_dc();
    }

    /// 处理一个（内层采样率的）样本。
    #[inline(always)]
    pub fn process(&mut self, x: f64) -> f64 {
        let dt = 1.0 / self.fs;
        self.net.set_fixed(generated::FIXED_IN, x);
        let v = self.net.step_fixed(dt, generated::NEWTON_ITERS);
        v[generated::OUT]
    }

    /// 诊断/测试：当前解。
    pub fn voltages(&self) -> &[f64; N] {
        &self.net.v
    }

    /// 诊断/测试：重新解直流。
    pub fn solve_dc(&mut self) -> [f64; N] {
        self.net.solve_dc()
    }

    /// 上一次 DC 求解的归一化 KCL 残差。
    pub fn last_dc_resid(&self) -> f64 {
        self.net.last_dc_resid
    }
}

/// 把设计器生成的基础网表改成指定的开关组合。
fn apply_variant(net: &mut Netlist<N>, variant: Variant) {
    // VHT：基础网表的第一处固定节点是 N1（300 V）。
    if let Some((_, v)) = net
        .fixed
        .iter_mut()
        .find(|(n, _)| *n == node::N1)
    {
        *v = variant.ht();
    }

    for e in net.elems.iter_mut() {
        match e {
            // C1 = 阴极旁路电容，接在 N5（阴极）与地之间。
            Element::Capacitor { a, b, c, .. } if *a == node::N5 && *b == GND => {
                *c = variant.c1();
            }
            // 唯一的三极管。
            Element::Triode { model, .. } => {
                *model = variant.tube();
            }
            _ => {}
        }
    }
}
