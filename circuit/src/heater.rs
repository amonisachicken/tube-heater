// SPDX-License-Identifier: GPL-3.0-or-later

//! 80 路完整电路的选择器：只在切换时跑两路，平时只跑当前路。
//!
//! 切换沿用 rustomp `Branch` 的时序：**预热 5 ms**（两路都跑、输出仍走旧路），
//! 再 **10 ms 线性淡化**到新路。这样切进来的电路从直流工作点开始跟信号热起来，
//! 不会把冷启动的瞬态直接送进输出。

use crate::stage::Stage;
use crate::variant::{Params, Variant, VARIANT_COUNT};
use rustomp_dsp::Circuit;

/// 淡化时长（ms）。
pub const FADE_MS: f64 = 10.0;
/// 预热时长（ms）。
pub const PRIME_MS: f64 = 5.0;

/// 80 个完整电路 + 当前选择。
pub struct Heater {
    stages: Box<[Stage]>,
    params: Params,
    fs: f64,
    /// 当前出声的变体下标。
    active: usize,
    /// 正在预热/淡化的目标下标。
    next: Option<usize>,
    /// 参数要求的变体下标（淡化结束后若仍不同，再切一次）。
    target: usize,
    /// 0 = 全 active，1 = 全 next。
    mix: f64,
    step: f64,
    prime: usize,
    prime_samples: usize,
    /// 是否已经处理过音频；首次 `set_params`（加载工程）直接落位，不从默认变体淡入。
    started: bool,
}

impl Heater {
    /// 建全部 80 份电路。只在 `new` / 换采样率时发生。
    fn build(fs: f64, params: Params) -> Self {
        let stages: Vec<Stage> = (0..VARIANT_COUNT)
            .map(|i| {
                Stage::new(
                    fs,
                    Variant::from_index(i),
                    params.gain,
                    params.level,
                )
            })
            .collect();
        let active = params.variant().index();
        Self {
            stages: stages.into_boxed_slice(),
            params,
            fs,
            active,
            next: None,
            target: active,
            mix: 0.0,
            step: 1.0 / (fs * FADE_MS / 1000.0).max(1.0),
            prime: 0,
            prime_samples: (fs * PRIME_MS / 1000.0).round() as usize,
            started: false,
        }
    }

    /// 当前是否在预热/淡化。
    pub fn is_fading(&self) -> bool {
        self.next.is_some()
    }

    /// 当前出声的变体。
    pub fn active_variant(&self) -> Variant {
        Variant::from_index(self.active)
    }

    pub fn params(&self) -> Params {
        self.params
    }

    /// 测试/诊断：第 `i` 份电路。
    pub fn stage(&self, i: usize) -> &Stage {
        &self.stages[i]
    }

    fn start_fade(&mut self) {
        let idx = self.target;
        if idx == self.active {
            return;
        }
        // 目标电路可能上次用过，先回到当前参数的直流工作点再预热。
        self.stages[idx].set_gain_level(self.params.gain, self.params.level);
        self.stages[idx].reset();
        self.next = Some(idx);
        self.mix = 0.0;
        self.prime = self.prime_samples;
    }
}


impl Heater {
    /// 冷路径：预热 + 15 ms 切换。单独成函数，避免把热路径撑大。
    #[cold]
    #[inline(never)]
    fn process_switching(&mut self, x: f64) -> f64 {
        if self.next.is_none() && self.target != self.active {
            self.start_fade();
        }

        let Some(n) = self.next else {
            return self.stages[self.active].process(x);
        };

        let ya = self.stages[self.active].process(x);
        let yb = self.stages[n].process(x);
        if self.prime > 0 {
            // 预热：输出仍全走旧路。
            self.prime -= 1;
            return ya;
        }

        self.mix = (self.mix + self.step).min(1.0);
        let y = ya * (1.0 - self.mix) + yb * self.mix;
        if self.mix >= 1.0 {
            self.active = n;
            self.next = None;
            self.mix = 0.0;
        }
        y
    }
}

impl Circuit for Heater {
    type Params = Params;

    fn new(sample_rate: f64) -> Self {
        Self::build(sample_rate, Params::default())
    }

    fn set_sample_rate(&mut self, sample_rate: f64) {
        if (sample_rate - self.fs).abs() > 1e-9 {
            *self = Self::build(sample_rate, self.params);
        }
    }

    fn set_params(&mut self, params: Params) {
        if params == self.params {
            return;
        }
        let idx = params.variant().index();

        // 还没跑过音频（刚加载工程）：直接落到保存的变体，不从默认态淡入。
        if !self.started && self.next.is_none() {
            self.active = idx;
            self.target = idx;
            self.stages[idx].set_gain_level(params.gain, params.level);
            self.stages[idx].reset();
            self.params = params;
            return;
        }

        if params.gain != self.params.gain || params.level != self.params.level {
            self.stages[self.active].set_gain_level(params.gain, params.level);
            if let Some(n) = self.next {
                self.stages[n].set_gain_level(params.gain, params.level);
            }
        }
        self.params = params;
        self.target = idx;
        if self.next.is_none() && self.target != self.active {
            self.start_fade();
        }
    }

    fn reset(&mut self) {
        self.stages[self.active].reset();
        if let Some(n) = self.next {
            self.stages[n].reset();
        }
        self.next = None;
        self.mix = 0.0;
        self.prime = 0;
        self.started = false;
    }

    #[inline(always)]
    fn process(&mut self, x: f64) -> f64 {
        self.started = true;
        // 热路径：不在切换，只跑当前这一份完整电路。
        if self.next.is_none() && self.target == self.active {
            return self.stages[self.active].process(x);
        }
        self.process_switching(x)
    }

    fn activity(&self) -> f32 {
        // 纯电子管网表里没有二极管，按 rustomp 的约定活动量为 0。
        0.0
    }
}
