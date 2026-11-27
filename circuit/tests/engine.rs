// SPDX-License-Identifier: GPL-3.0-or-later

//! 引擎级测试：确认 2× 过采样链路可用（CPU 预算选择，见 docs/tube-design.md §4）。

use rustomp_dsp::{Engine, Oversampler, Oversampler2x, Oversampler4x};
use std::f64::consts::TAU;
use std::time::Instant;
use tube_heater_circuit::{Heater, Params};

const FS: f64 = 48_000.0;
const F0: f64 = 1_000.0;

fn params() -> Params {
    Params {
        gain: 0.5,
        level: 0.5,
        hi_pass: 0,
        voltage_300: true,
        tube_model: 0,
    }
}

/// 跑 `seconds` 秒 1 kHz 正弦，返回“占单核百分比”（含启动开销，量级参考）。
fn cpu_percent<O: Oversampler>(seconds: f64) -> f64 {
    let mut e = Engine::<Heater, O>::new(FS);
    e.set_params(params());
    let n = (seconds * FS) as usize;
    let dph = TAU * F0 / FS;
    let mut ph: f64 = 0.0;
    let t0 = Instant::now();
    for _ in 0..n {
        e.process(0.5 * ph.sin());
        ph += dph;
    }
    t0.elapsed().as_secs_f64() / seconds * 100.0
}

#[test]
fn two_x_engine_is_configured_and_stable() {
    let mut e = Engine::<Heater, Oversampler2x>::new(FS);
    e.set_params(params());

    assert_eq!(Engine::<Heater, Oversampler2x>::oversampling(), 2);
    assert_eq!(Engine::<Heater, Oversampler2x>::latency_samples(), 15);

    let mut ph: f64 = 0.0;
    // 0.2 s 建立（含 15 样本延迟与直流工作点迁移）
    for _ in 0..(0.2 * FS) as usize {
        e.process(0.5 * ph.sin());
        ph += TAU * F0 / FS;
    }
    let n = (FS / F0) as usize * 20;
    let (mut acc, mut peak, mut bad) = (0.0f64, 0.0f64, 0usize);
    for _ in 0..n {
        let y = e.process(0.5 * ph.sin());
        ph += TAU * F0 / FS;
        if !y.is_finite() {
            bad += 1;
        }
        acc += y * y;
        peak = peak.max(y.abs());
    }
    let rms = (acc / n as f64).sqrt();
    println!("2× Engine: RMS={rms:.4} V, peak={peak:.4} V, bad={bad}");
    assert_eq!(bad, 0, "2× 链路出现非有限值");
    assert!(rms > 0.05, "输出太小，链路可能没通: {rms}");
    assert!(peak < 20.0, "输出异常: {peak}");
}

#[test]
fn two_x_cpu_is_lower_than_four_x() {
    let cpu2 = cpu_percent::<Oversampler2x>(2.0);
    let cpu4 = cpu_percent::<Oversampler4x>(1.0);
    println!("CPU（48 kHz 单核）：2× = {cpu2:.2}%   4× = {cpu4:.2}%");
    assert!(cpu2.is_finite() && cpu4.is_finite());
    assert!(cpu2 < cpu4, "2× 应该比 4× 省 CPU（{cpu2:.2}% vs {cpu4:.2}%）");
}

#[test]
fn engine_ckt_vs_heater_cpu() {
    use std::f64::consts::TAU;
    use std::time::Instant;
    use tube_heater_circuit::generated::{Ckt, Params as BaseParams};
    use tube_heater_circuit::{Heater, Params};

    const FS: f64 = 48_000.0;
    let n = (2.0 * FS) as usize;
    let dph = TAU * F0 / FS;

    let mut e_ckt = Engine::<Ckt, Oversampler2x>::new(FS);
    e_ckt.set_params(BaseParams { gain: 0.5, level: 0.5 });
    let mut ph: f64 = 0.0;
    let t0 = Instant::now();
    for _ in 0..n { e_ckt.process(0.5 * ph.sin()); ph += dph; }
    let ckt_pct = t0.elapsed().as_secs_f64() / 2.0 * 100.0;

    let mut e_heat = Engine::<Heater, Oversampler2x>::new(FS);
    e_heat.set_params(Params { gain: 0.5, level: 0.5, hi_pass: 0, voltage_300: true, tube_model: 0 });
    ph = 0.0;
    let t0 = Instant::now();
    for _ in 0..n { e_heat.process(0.5 * ph.sin()); ph += dph; }
    let heat_pct = t0.elapsed().as_secs_f64() / 2.0 * 100.0;

    println!("48k Engine 2x: Ckt={ckt_pct:.2}%  Heater={heat_pct:.2}%");
    // 选择器热路径必须和单份电路同量级；超过 25% 就是热路径被撑大了。
    assert!(
        heat_pct < ckt_pct * 1.25 + 1.0,
        "Heater 选择器开销过大：{heat_pct:.2}% vs {ckt_pct:.2}%"
    );
}
